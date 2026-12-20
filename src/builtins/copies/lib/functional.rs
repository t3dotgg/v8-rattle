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

use crate::gen_::torque_generated::torque_border::{RunLazy_Lambda, RunLazy_Lazy_JSAny_Lambda};
use crate::lib::functional;
use crate::lib::functional::{
    CREATE_POLICY, __is_null_fn_3, __is_null_member, __policy, __policy_func, __policy_func_10, __policy_func_106,
    __policy_func_107, __policy_func_108, __policy_func_109, __policy_func_110, __policy_func_111, __policy_func_112,
    __policy_func_113, __policy_func_114, __policy_func_115, __policy_func_116, __policy_func_84, __policy_func_86,
    __policy_func_87, __policy_func_88, __policy_func_90, __policy_func_91, __policy_func_95, __policy_func_96,
    __policy_func_98, __policy_storage, __throw_bad_function_call_2, function, function_2, function_26, function_27,
    function_37, function_5, function_7,
};
use crate::lib::type_traits::{
    __invoke_r, __invoke_r_3, __invoke_r_js_any_not_smi_has_property_closure, __invoke_r_ref_heap_object,
    __invoke_r_ref_js_any, __invoke_r_ref_number, __invoke_r_ref_t_node, __invoke_r_ref_void_2, __invoke_r_void,
    __invoke_r_void_5, false_type,
};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::pair;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_array_gen::{
    ArrayBuiltinsAssembler, CloneElementsOfFixedArrayClosure, GenerateArrayPrototypePushImplClosure,
    GenerateCreateObjectFromSlowBoilerplateHelperImplClosure, VisitAllTypedArrayElementsClosure,
};
use crate::src::builtins::builtins_async_gen::{AwaitClosure, AwaitWithReusableClosuresClosure};
use crate::src::builtins::builtins_async_generator_gen::GenerateAsyncGeneratorReturnImplClosure;
use crate::src::builtins::builtins_async_iterator_gen::{
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure,
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2,
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3,
    GenerateAsyncFromSyncIteratorPrototypeNextImplClosure, GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure,
    GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure,
};
use crate::src::builtins::builtins_call_gen::{
    CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure,
    CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2, CallReceiverClosure,
    GenerateCallReceiverIsAnyWithFeedbackImplClosure, GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure,
    GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure, GenerateCallWithArrayLikeWithFeedbackImplClosure,
    GenerateCallWithSpreadBaselineImplClosure, GenerateCallWithSpreadWithFeedbackImplClosure,
};
use crate::src::builtins::builtins_collections_gen::{
    AddConstructorEntriesFromSetClosure, AddNewToOrderedHashSetClosure,
    BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure,
    BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2,
    BaseCollectionsAssemblerAllocateJSCollectionClosure, BaseCollectionsAssemblerAllocateJSCollectionClosure_2,
    BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure,
    BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2,
    CollectionsBuiltinsAssemblerAddToSetTableClosure, CollectionsBuiltinsAssemblerAddToSetTableClosure_2,
    CollectionsBuiltinsAssemblerAddToSetTableClosure_3, CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure,
    CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2,
    CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3, CollectionsBuiltinsAssemblerTableSetClosure,
    CollectionsBuiltinsAssemblerTableSetClosure_2, CollectionsBuiltinsAssemblerTableSetClosure_3,
    FindKeyIndexForInsertionClosure, FindKeyIndexForKeyClosure, FindOrderedHashTableEntryForBigIntKeyClosure,
    FindOrderedHashTableEntryForHeapNumberKeyClosure, FindOrderedHashTableEntryForOtherKeyClosure,
    FindOrderedHashTableEntryForSmiKeyClosure, FindOrderedHashTableEntryForStringKeyClosure,
    GenerateMapPrototypeForEachImplClosure, GenerateSetPrototypeDeleteImplClosure,
    GenerateSetPrototypeForEachImplClosure, GenerateWeakCollectionSetImplClosure,
    GenerateWeakMapPrototypeDeleteImplClosure, GenerateWeakMapPrototypeGetOrInsertImplClosure,
    GenerateWeakSetPrototypeDeleteImplClosure,
    MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure,
    MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2,
    MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3,
    SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure,
    SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2,
    SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_3, TransitionAndUpdateClosure,
    TransitionOrderedHashSetNoUpdateClosure,
};
use crate::src::builtins::builtins_constructor_gen::{
    ConstructBaselineAssemblerGenerateConstructBaselineImplClosure,
    ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2,
    ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure,
    ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2,
    ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure,
    ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2,
    ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure,
    ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2,
    ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure,
    ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2,
    ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure,
    ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2,
    ConstructorBuiltinsAssemblerFastNewFunctionContextClosure,
    ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2, CopyMutableHeapNumbersInObjectClosure,
    CreateShallowObjectLiteralClosure,
};
use crate::src::builtins::builtins_conversion_gen::{
    GenerateToNumberBaselineImplClosure, GenerateToNumericBaselineImplClosure,
};
use crate::src::builtins::builtins_generator_gen::{
    GenerateResumeGeneratorBaselineImplClosure,
    SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure,
    SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2,
};
use crate::src::builtins::builtins_handler_gen::{
    GenerateElementsTransitionAndStoreClosure, GenerateStoreFastElementICClosure,
};
use crate::src::builtins::builtins_internal_gen::{
    DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure,
    DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2,
    GetPropertyAssemblerGenerateGetPropertyImplClosure, GetPropertyAssemblerGenerateGetPropertyImplClosure_2,
    GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure,
    GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2,
    SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure,
    SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2,
    SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3,
};
use crate::src::builtins::builtins_intl_gen::{
    GenerateStringPrototypeToLocaleLowerCaseImplClosure, GenerateStringToLowerCaseIntlImplClosure,
    GenerateWasmStringToLowerCaseIntlImplClosure, ToLowerCaseImplClosure,
};
use crate::src::builtins::builtins_iterator_gen::{
    FillFixedArrayFromIterableClosure, IteratorBuiltinsAssemblerIterateClosure, StringListFromIterableClosure,
};
use crate::src::builtins::builtins_microtask_queue_gen::{
    MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure, MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2,
};
use crate::src::builtins::builtins_number_gen::{
    AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure,
    AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2,
    AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure,
    AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2,
    AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure,
    AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2,
    AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure,
    AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2,
    GenerateAddGenericBaselineImplClosure, GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure,
    GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2,
    GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure,
    GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
    GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure,
    GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2,
    GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure,
    GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2, GenerateAddSmiGenericBaselineImplClosure,
    GenerateAddWithFeedbackImplClosure, GenerateBitwiseAndGenericBaselineImplClosure,
    GenerateBitwiseAndSmiGenericBaselineImplClosure, GenerateBitwiseAndWithFeedbackImplClosure,
    GenerateBitwiseOrGenericBaselineImplClosure, GenerateBitwiseOrSmiGenericBaselineImplClosure,
    GenerateBitwiseOrWithFeedbackImplClosure, GenerateBitwiseXorGenericBaselineImplClosure,
    GenerateBitwiseXorSmiGenericBaselineImplClosure, GenerateBitwiseXorWithFeedbackImplClosure,
    GenerateDivideGenericBaselineImplClosure, GenerateDivideSmiGenericBaselineImplClosure,
    GenerateDivideWithFeedbackImplClosure, GenerateEqualAnyBaselineImplClosure,
    GenerateEqualGenericBaselineImplClosure, GenerateEqualInternalizedStringBaselineImplClosure,
    GenerateEqualReceiverBaselineImplClosure, GenerateEqualWithEmbeddedFeedbackImplClosure,
    GenerateExponentiateGenericBaselineImplClosure, GenerateExponentiateSmiGenericBaselineImplClosure,
    GenerateExponentiateWithFeedbackImplClosure, GenerateGreaterThanGenericBaselineImplClosure,
    GenerateGreaterThanOrEqualGenericBaselineImplClosure, GenerateLessThanGenericBaselineImplClosure,
    GenerateLessThanOrEqualGenericBaselineImplClosure, GenerateModulusGenericBaselineImplClosure,
    GenerateModulusSmiGenericBaselineImplClosure, GenerateModulusWithFeedbackImplClosure,
    GenerateMultiplyGenericBaselineImplClosure, GenerateMultiplySmiGenericBaselineImplClosure,
    GenerateMultiplyWithFeedbackImplClosure, GenerateShiftLeftGenericBaselineImplClosure,
    GenerateShiftLeftSmiGenericBaselineImplClosure, GenerateShiftLeftWithFeedbackImplClosure,
    GenerateShiftRightGenericBaselineImplClosure, GenerateShiftRightLogicalGenericBaselineImplClosure,
    GenerateShiftRightLogicalSmiGenericBaselineImplClosure, GenerateShiftRightLogicalWithFeedbackImplClosure,
    GenerateShiftRightSmiGenericBaselineImplClosure, GenerateShiftRightWithFeedbackImplClosure,
    GenerateStrictEqualInternalizedStringBaselineImplClosure, GenerateStrictEqualReceiverBaselineImplClosure,
    GenerateStrictEqualSymbolBaselineImplClosure, GenerateSubtractGenericBaselineImplClosure,
    GenerateSubtractSmiGenericBaselineImplClosure, GenerateSubtractWithFeedbackImplClosure,
};
use crate::src::builtins::builtins_object_gen::{
    GenerateObjectAssignImplClosure, ObjectToStringAssemblerGenerateObjectToStringImplClosure,
    ObjectToStringAssemblerGenerateObjectToStringImplClosure_2,
    ObjectToStringAssemblerGenerateObjectToStringImplClosure_3,
    ObjectToStringAssemblerGenerateObjectToStringImplClosure_4,
};
use crate::src::builtins::builtins_proxy_gen::{
    ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure,
    ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2,
};
use crate::src::builtins::builtins_regexp_gen::{
    InitializeMatchInfoFromRegistersClosure, RegExpBuiltinsAssemblerAllocateRegExpResultClosure,
    RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2, RegExpBuiltinsAssemblerLoadCaptureCountClosure,
    RegExpBuiltinsAssemblerLoadCaptureCountClosure_2, RegExpBuiltinsAssemblerRegExpInitializeClosure,
    RegExpBuiltinsAssemblerRegExpInitializeClosure_2, RegExpBuiltinsAssemblerRegExpInitializeClosure_3,
    RegExpBuiltinsAssemblerRegExpInitializeClosure_4, RegExpBuiltinsAssemblerRegExpMatchGlobalClosure,
    RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2, RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure,
    RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure_2, RegExpExecInternalBatchedClosure,
};
use crate::src::builtins::builtins_shadow_realm_gen::GenerateCallWrappedFunctionImplClosure;
use crate::src::builtins::builtins_string_gen::{
    AllocAndCopyStringCharactersClosure, AllocateConsStringClosure, AllocateConsStringClosure_2,
    CopyStringCharactersClosure, StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure,
    StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2, StringBuiltinsAssemblerStringEqualFastLoopClosure,
    StringBuiltinsAssemblerStringEqualFastLoopClosure_2, StringBuiltinsAssemblerStringToArrayClosure,
    StringBuiltinsAssemblerStringToArrayClosure_2, StringBuiltinsAssemblerStringToArrayClosure_3,
    StringEqualLoopClosure, StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure,
    StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2,
    StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure,
    StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2,
    StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure,
    StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2,
    StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure,
    StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2,
    StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3,
    StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4,
};
use crate::src::builtins::builtins_typed_array_gen::{
    GetDefaultConstructorClosure, GetTypedArrayElementSizeClosure, GetTypedArrayElementsInfoClosure,
};
use crate::src::builtins::copies::lib::type_traits;
use crate::src::builtins::copies::lib::type_traits::{__invoke_r_js_any, __invoke_r_name, __invoke_r_smi};
use crate::src::builtins::copies::src::codegen::code_stub_assembler::{CopyRangeClosureObject, CopyRangeClosureSmi};
use crate::src::builtins::setup_builtins_internal::{CompileBytecodeHandlerClosure, SetupBuiltinsInternalClosure};
use crate::src::codegen::code_stub_assembler::{
    AllocateArrayListClosure, BuildAppendJSArrayClosure, BuildFastArrayForEachClosure, CallIteratorNextClosure,
    CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure,
    CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure_2,
    CodeStubAssemblerBranchIfNumberRelationalComparisonClosure,
    CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2,
    CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3,
    CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4,
    CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5,
    CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6, CodeStubAssemblerBranchIfSameValueClosure,
    CodeStubAssemblerBranchIfSameValueClosure_2, CodeStubAssemblerBranchIfSameValueClosure_3,
    CodeStubAssemblerChangeTaggedNonSmiToInt32Closure, CodeStubAssemblerChangeTaggedNonSmiToInt32Closure_2,
    CodeStubAssemblerChangeTaggedToFloat64Closure, CodeStubAssemblerChangeTaggedToFloat64Closure_2,
    CodeStubAssemblerCheckClosure, CodeStubAssemblerCheckClosure_2, CodeStubAssemblerCopySwissNameDictionaryClosure,
    CodeStubAssemblerCopySwissNameDictionaryClosure_2, CodeStubAssemblerEmitElementStoreClosure,
    CodeStubAssemblerEmitElementStoreClosure_2, CodeStubAssemblerFillFixedArrayWithValueClosure,
    CodeStubAssemblerFillFixedArrayWithValueClosure_2, CodeStubAssemblerFillFixedArrayWithValueClosure_3,
    CodeStubAssemblerForEachEnumerableOwnPropertyClosure, CodeStubAssemblerForEachEnumerableOwnPropertyClosure_2,
    CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure, CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure_2,
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure,
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2,
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_3,
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_4, CodeStubAssemblerGetResultValueForHoleClosure,
    CodeStubAssemblerGetResultValueForHoleClosure_2, CodeStubAssemblerHasPropertyClosure,
    CodeStubAssemblerHasPropertyClosure_2, CodeStubAssemblerIsHeapNumberUint32Closure,
    CodeStubAssemblerIsHeapNumberUint32Closure_2, CodeStubAssemblerIsIntegerClosure,
    CodeStubAssemblerIsIntegerClosure_2, CodeStubAssemblerIsIntegerClosure_3, CodeStubAssemblerIsIntegerClosure_4,
    CodeStubAssemblerIsNotAnyHoleClosure, CodeStubAssemblerIsNotAnyHoleClosure_2,
    CodeStubAssemblerIsNumberArrayIndexClosure, CodeStubAssemblerIsNumberArrayIndexClosure_2,
    CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure, CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_2,
    CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_3, CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_4,
    CodeStubAssemblerIsNumberPositiveClosure, CodeStubAssemblerIsNumberPositiveClosure_2,
    CodeStubAssemblerIsNumericClosure, CodeStubAssemblerIsNumericClosure_2,
    CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure, CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2,
    CodeStubAssemblerIsSafeIntegerClosure, CodeStubAssemblerIsSafeIntegerClosure_2,
    CodeStubAssemblerIsSafeIntegerClosure_3, CodeStubAssemblerIsSafeIntegerClosure_4,
    CodeStubAssemblerIsSafeIntegerClosure_5, CodeStubAssemblerIsSafeIntegerClosure_6,
    CodeStubAssemblerIsUniqueNameClosure, CodeStubAssemblerIsUniqueNameClosure_2,
    CodeStubAssemblerIsUniqueNameNoCachedIndexClosure, CodeStubAssemblerIsUniqueNameNoCachedIndexClosure_2,
    CodeStubAssemblerIsUniqueNameNoIndexClosure, CodeStubAssemblerIsUniqueNameNoIndexClosure_2,
    CodeStubAssemblerIsZeroOrContextClosure, CodeStubAssemblerIsZeroOrContextClosure_2,
    CodeStubAssemblerLoadFastPropertiesClosure, CodeStubAssemblerLoadFastPropertiesClosure_2,
    CodeStubAssemblerLoadMapBackPointerClosure, CodeStubAssemblerLoadMapBackPointerClosure_2,
    CodeStubAssemblerLoadSlowPropertiesClosure, CodeStubAssemblerLoadSlowPropertiesClosure_2,
    CodeStubAssemblerMapUsedInstanceSizeInWordsClosure, CodeStubAssemblerMapUsedInstanceSizeInWordsClosure_2,
    CodeStubAssemblerNumberOfEntriesClosure, CodeStubAssemblerNumberOfEntriesClosure_2,
    CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure, CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2,
    CodeStubAssemblerTaggedIsCallableClosure, CodeStubAssemblerTaggedIsCallableClosure_2,
    CodeStubAssemblerTaggedIsCodeClosure, CodeStubAssemblerTaggedIsCodeClosure_2,
    CodeStubAssemblerToLengthInlineClosure, CodeStubAssemblerToLengthInlineClosure_2,
    CodeStubAssemblerToNumberInlineClosure, CodeStubAssemblerToNumberInlineClosure_2,
    CodeStubAssemblerTransitionElementsKindClosure, CodeStubAssemblerTransitionElementsKindClosure_2,
    CodeStubAssemblerTruncateFloat64ToFloat16Closure, CodeStubAssemblerTruncateFloat64ToFloat16Closure_2,
    CodeStubAssemblerTruncateFloat64ToFloat16Closure_3, CodeStubAssemblerTruncateFloat64ToFloat16Closure_4,
    CodeStubAssemblerTryTaggedToFloat64Closure, CodeStubAssemblerTryTaggedToFloat64Closure_2,
    CodeStubAssemblerWordIsPowerOfTwoClosure, CodeStubAssemblerWordIsPowerOfTwoClosure_2, CopyElementsClosure,
    CopyPropertyArrayValuesClosure, EqualClosure, ExtractToFixedArrayClosure, FastCloneJSObjectClosure,
    FillPropertyArrayWithUndefinedClosure, ForEachClosure, ForOfNextHelperClosure, GenerateEqualAndTryPatchCodeClosure,
    GenerateGreaterThanAndTryPatchCodeClosure, GenerateGreaterThanOrEqualAndTryPatchCodeClosure,
    GenerateLessThanAndTryPatchCodeClosure, GenerateLessThanOrEqualAndTryPatchCodeClosure,
    GenerateUnaryOpAndTryPatchCodeClosure, InitializeFieldsWithRootClosure,
    LoadSwissNameDictionaryNumberOfDeletedElementsClosure, LoadSwissNameDictionaryNumberOfElementsClosure,
    LookupLinearClosure, MetaTableAccessor, MoveElementsClosure, RelationalComparisonClosure,
    ScopeInfoContextLocalNamesOffsetClosure, ScopeInfoContextLocalNamesOffsetClosure_2, SelectConstantClosure,
    SelectConstantClosure_2, StoreFieldsNoWriteBarrierClosure, StoreSwissNameDictionaryEnumToEntryMappingClosure,
    SwissNameDictionaryIncreaseElementCountOrBailoutClosure, SwissNameDictionaryUpdateCountsForDeletionClosure,
    ToNumberClosure,
};
use crate::src::codegen::interface_descriptors::{
    CallTrampolineBaselineCompactDescriptor, CallTrampolineBaselineDescriptor,
};
use crate::src::codegen::tnode::{BoolT, Float64T, Int32T, IntPtrT, RawPtrT, TNode, Uint16T, Uint32T, UintPtrT};
use crate::src::codegen::turboshaft_builtins_assembler::TaggedToWord32OrBigIntImplClosure;
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{CodeAssemblerLabel, CodeAssemblerState, TypedCodeAssemblerVariable};
use crate::src::compiler::turboshaft::index::{V, Word32};
use crate::src::handles::handles::Handle;
use crate::src::ic::accessor_assembler::{
    AccessorAssemblerGenerateLoadGlobalICClosure, AccessorAssemblerGenerateLoadGlobalICClosure_2,
    AccessorAssemblerGenerateLoadGlobalICClosure_3, AccessorAssemblerGenerateLoadICFieldBaselineClosure,
    AccessorAssemblerGenerateLoadICFieldBaselineClosure_2, AccessorAssemblerGenerateLoadICFieldBaselineClosure_3,
    AccessorAssemblerGenerateLookupContextBaselineClosure, AccessorAssemblerGenerateLookupContextBaselineClosure_2,
    AccessorAssemblerGenerateLookupContextTrampolineClosure, AccessorAssemblerGenerateLookupContextTrampolineClosure_2,
    AccessorAssemblerGenerateLookupGlobalICBaselineClosure, AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2,
    AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3, AccessorAssemblerGenerateLookupGlobalICClosure,
    AccessorAssemblerGenerateLookupGlobalICClosure_2, AccessorAssemblerGenerateLookupGlobalICClosure_3,
    AccessorAssemblerGenerateLookupGlobalICTrampolineClosure,
    AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2,
    AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3, AccessorAssemblerHandleLoadFieldClosure,
    AccessorAssemblerHandleLoadFieldClosure_2, AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure,
    AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2, AccessorAssemblerHandleStoreFieldAndReturnClosure,
    AccessorAssemblerHandleStoreFieldAndReturnClosure_2, AccessorAssemblerHandleStoreICProtoHandlerClosure,
    AccessorAssemblerHandleStoreICProtoHandlerClosure_2, AccessorAssemblerLazyLoadICParametersClosure,
    AccessorAssemblerLazyLoadICParametersClosure_2, AccessorAssemblerLazyLoadICParametersClosure_3,
    AccessorAssemblerLoadGlobalICTryHandlerCaseClosure, AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2,
    AccessorAssemblerLoadICFieldClosure, AccessorAssemblerLoadICFieldClosure_2, ExitPointClosure,
    GenerateCloneObjectICSlowClosure, HandleLoadICProtoHandlerClosure,
};
use crate::src::ic::binary_op_assembler::{
    BinaryOpAssemblerGenerateAddWithFeedbackClosure, BinaryOpAssemblerGenerateAddWithFeedbackClosure_2,
    BinaryOpAssemblerGenerateDivideWithFeedbackClosure, BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2,
    BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure,
    BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2, BinaryOpAssemblerGenerateModulusWithFeedbackClosure,
    BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2, BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure,
    BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2, BinaryOpAssemblerGenerateSubtractWithFeedbackClosure,
    BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2, BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure,
    GenerateBitwiseBinaryOpClosure, MakeVectorSlotFeedbackUpdaterClosure,
};
use crate::src::ic::keyed_store_generic::StorePropertyClosure;
use crate::src::ic::unary_op_assembler::{
    ADD_VALUE_DECREMENT, ADD_VALUE_INCREMENT, UnaryOpAssemblerImplIncrementOrDecrementClosure,
    UnaryOpAssemblerImplIncrementOrDecrementClosure_2, UnaryOpAssemblerImplIncrementOrDecrementClosure_3,
    UnaryOpAssemblerImplNegateClosure, UnaryOpAssemblerImplNegateClosure_2, UnaryOpAssemblerImplNegateClosure_3,
    UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure,
};
use crate::src::interpreter::interpreter_assembler::{
    CallJSWithSpreadAndDispatchClosure, InterpreterAssemblerClosure, InterpreterAssemblerClosure_2,
};
use crate::src::interpreter::interpreter_generator::{
    BinaryOpSmiWithEmbeddedFeedbackClosure, BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure,
    BitwiseBinaryOpWithEmbeddedFeedbackClosure, BitwiseBinarySmiOpWithEmbeddedFeedbackClosure,
    GetNamedPropertyAssemblerGenerateImplClosure, GetNamedPropertyAssemblerGenerateImplClosure_2,
    GetNamedPropertyAssemblerGenerateImplClosure_3,
    InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure,
    InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2,
    InterpreterLoadGlobalAssemblerLdaGlobalClosure, InterpreterLoadGlobalAssemblerLdaGlobalClosure_2,
    InterpreterLoadGlobalAssemblerLdaGlobalClosure_3, InterpreterLoadGlobalAssemblerLdaGlobalClosure_4, JSCallClosure,
    JSCallNClosure,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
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
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, JSPrototype, Number, Union};

pub unsafe fn __is_null(__f: *const function_2<TNode<Name>>) -> bool { !function_2::<TNode<Name>>::to_bool(__f) }

impl __policy {
    /// Returns a pointer to a static policy object suitable for the functor
    /// type.
    #[inline]
    pub unsafe fn __create_fast_clone_js_object_closure() -> *const Self {
        CREATE_POLICY_FAST_CLONE_JS_OBJECT_CLOSURE_2.p()
    }

    #[inline]
    pub unsafe fn __create_member() -> *const Self { CREATE_POLICY.p() }
}

pub static CREATE_POLICY_BRANCH_IF_SAME_VALUE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_branch_if_same_value_closure_3),
    __destroy: Some(__policy::__large_destroy_c_branch_if_same_value_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_FOR_EACH_ENUMERABLE_OWN_PROPERTY_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_for_each_enumerable_own_property_closure_2),
    __destroy: Some(__policy::__large_destroy_c_for_each_enumerable_own_property_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_MAP_PROTOTYPE_GET_OR_INSERT_IMPL_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_map_prototype_get_or_insert_impl_closure_2),
        __destroy: Some(__policy::__large_destroy_c_generate_map_prototype_get_or_insert_impl_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON_CLOSURE_6: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_branch_if_number_relational_comparison_closure_3),
        __destroy: Some(__policy::__large_destroy_c_branch_if_number_relational_comparison_closure_3),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_FN: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fn),
    __destroy: Some(__policy::__large_destroy_c_fn),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_MAKE_EMBEDDED_FEEDBACK_UPDATER_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_make_embedded_feedback_updater_closure),
    __destroy: Some(__policy::__large_destroy_c_make_embedded_feedback_updater_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_HANDLE_LOAD_IC_PROTO_HANDLER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_handle_load_ic_proto_handler_closure),
    __destroy: Some(__policy::__large_destroy_c_handle_load_ic_proto_handler_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_STRING_LIST_FROM_ITERABLE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_string_list_from_iterable_closure),
    __destroy: Some(__policy::__large_destroy_c_string_list_from_iterable_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_branch_if_number_relational_comparison_closure_4),
        __destroy: Some(__policy::__large_destroy_c_branch_if_number_relational_comparison_closure_4),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_STRING_EQUAL_LOOP_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_string_equal_loop_closure),
    __destroy: Some(__policy::__large_destroy_c_string_equal_loop_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_AWAIT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_await_closure),
    __destroy: Some(__policy::__large_destroy_c_await_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CLONE_ELEMENTS_OF_FIXED_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_clone_elements_of_fixed_array_closure),
    __destroy: Some(__policy::__large_destroy_c_clone_elements_of_fixed_array_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON_CLOSURE_3: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_branch_if_number_relational_comparison_closure_5),
        __destroy: Some(__policy::__large_destroy_c_branch_if_number_relational_comparison_closure_5),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_STRING_TO_ARRAY_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_string_to_array_closure),
    __destroy: Some(__policy::__large_destroy_c_string_to_array_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_SUSPEND_GENERATOR_BASELINE_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_suspend_generator_baseline_impl_closure_2),
        __destroy: Some(__policy::__large_destroy_c_generate_suspend_generator_baseline_impl_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_STRING_EQUAL_FAST_LOOP_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_string_equal_fast_loop_closure_2),
    __destroy: Some(__policy::__large_destroy_c_string_equal_fast_loop_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ADD_VALUE_TO_KEYED_GROUP_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_add_value_to_keyed_group_closure),
    __destroy: Some(__policy::__large_destroy_c_add_value_to_keyed_group_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_STRING_FROM_CHAR_CODE_IMPL_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_string_from_char_code_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_string_from_char_code_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_FAST_CLONE_JS_OBJECT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fast_clone_js_object_closure),
    __destroy: Some(__policy::__large_destroy_c_fast_clone_js_object_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REGEXP_MATCH_GLOBAL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_regexp_match_global_closure),
    __destroy: Some(__policy::__large_destroy_c_regexp_match_global_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_STRING_PROTOTYPE_REPLACE_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_string_prototype_replace_impl_closure_2),
        __destroy: Some(__policy::__large_destroy_c_generate_string_prototype_replace_impl_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_GENERATE_MAP_PROTOTYPE_GET_OR_INSERT_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_map_prototype_get_or_insert_impl_closure_3),
        __destroy: Some(__policy::__large_destroy_c_generate_map_prototype_get_or_insert_impl_closure_3),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_GENERATE_OBJECT_ASSIGN_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_object_assign_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_object_assign_impl_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_SET_PROTOTYPE_ADD_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_set_prototype_add_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_set_prototype_add_impl_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ADD_VALUE_TO_KEYED_GROUP_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_add_value_to_keyed_group_closure_3),
    __destroy: Some(__policy::__large_destroy_c_add_value_to_keyed_group_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SET_OR_COPY_DATA_PROPERTIES_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_set_or_copy_data_properties_closure_2),
    __destroy: Some(__policy::__large_destroy_c_set_or_copy_data_properties_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_LOOKUP_LINEAR_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_lookup_linear_closure),
    __destroy: Some(__policy::__large_destroy_c_lookup_linear_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_COPY_STRING_CHARACTERS_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_string_characters_closure),
    __destroy: Some(__policy::__large_destroy_c_copy_string_characters_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ALLOCATE_JS_COLLECTION_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_allocate_js_collection_closure),
    __destroy: Some(__policy::__large_destroy_c_allocate_js_collection_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TO_LENGTH_INLINE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_to_length_inline_closure_2),
    __destroy: Some(__policy::__large_destroy_c_to_length_inline_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ALLOCATE_ARRAY_LIST_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_allocate_array_list_closure),
    __destroy: Some(__policy::__large_destroy_c_allocate_array_list_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_CREATE_OBJECT_FROM_SLOW_BOILERPLATE_HELPER_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_create_object_from_slow_boilerplate_helper_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_create_object_from_slow_boilerplate_helper_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_PROTOTYPE_RETURN_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_async_from_sync_iterator_prototype_return_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_async_from_sync_iterator_prototype_return_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_TABLE_SET_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_table_set_closure_2),
    __destroy: Some(__policy::__large_destroy_c_table_set_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_METHOD_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_async_from_sync_iterator_method_closure_2),
        __destroy: Some(__policy::__large_destroy_c_generate_async_from_sync_iterator_method_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON_CLOSURE_5: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_branch_if_number_relational_comparison_closure_6),
        __destroy: Some(__policy::__large_destroy_c_branch_if_number_relational_comparison_closure_6),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_FIND_KEY_INDEX_FOR_KEY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_find_key_index_for_key_closure),
    __destroy: Some(__policy::__large_destroy_c_find_key_index_for_key_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TABLE_SET_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_table_set_closure),
    __destroy: Some(__policy::__large_destroy_c_table_set_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_STRING_PROTOTYPE_SPLIT_IMPL_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_string_prototype_split_impl_closure_2),
        __destroy: Some(__policy::__large_destroy_c_generate_string_prototype_split_impl_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_BRANCH_IF_SAME_VALUE_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_branch_if_same_value_closure),
    __destroy: Some(__policy::__large_destroy_c_branch_if_same_value_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_INITIALIZE_FIELDS_WITH_ROOT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_initialize_fields_with_root_closure),
    __destroy: Some(__policy::__large_destroy_c_initialize_fields_with_root_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SWISS_NAME_DICTIONARY_INCREASE_ELEMENT_COUNT_OR_BAILOUT_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_swiss_name_dictionary_increase_element_count_or_bailout_closure),
        __destroy: Some(__policy::__large_destroy_c_swiss_name_dictionary_increase_element_count_or_bailout_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_COPY_SWISS_NAME_DICTIONARY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_swiss_name_dictionary_closure_2),
    __destroy: Some(__policy::__large_destroy_c_copy_swiss_name_dictionary_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_COPY_ELEMENTS_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_elements_closure),
    __destroy: Some(__policy::__large_destroy_c_copy_elements_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_STRING_PROTOTYPE_MATCH_ALL_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_string_prototype_match_all_impl_closure_2),
        __destroy: Some(__policy::__large_destroy_c_generate_string_prototype_match_all_impl_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_METHOD_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_async_from_sync_iterator_method_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_async_from_sync_iterator_method_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_BRANCH_IF_SAME_VALUE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_branch_if_same_value_closure_2),
    __destroy: Some(__policy::__large_destroy_c_branch_if_same_value_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_FAST_NEW_FUNCTION_CONTEXT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fast_new_function_context_closure_2),
    __destroy: Some(__policy::__large_destroy_c_fast_new_function_context_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TO_NUMBER_INLINE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_to_number_inline_closure),
    __destroy: Some(__policy::__large_destroy_c_to_number_inline_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_COPY_RANGE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_range_closure),
    __destroy: Some(__policy::__large_destroy_c_copy_range_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SWISS_NAME_DICTIONARY_UPDATE_COUNTS_FOR_DELETION_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_swiss_name_dictionary_update_counts_for_deletion_closure),
        __destroy: Some(__policy::__large_destroy_c_swiss_name_dictionary_update_counts_for_deletion_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_GENERATE_MAP_PROTOTYPE_GET_OR_INSERT_IMPL_CLOSURE_3: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_map_prototype_get_or_insert_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_map_prototype_get_or_insert_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_INITIALIZE_MATCH_INFO_FROM_REGISTERS_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_initialize_match_info_from_registers_closure),
    __destroy: Some(__policy::__large_destroy_c_initialize_match_info_from_registers_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SET_OR_COPY_DATA_PROPERTIES_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_set_or_copy_data_properties_closure_3),
    __destroy: Some(__policy::__large_destroy_c_set_or_copy_data_properties_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_EXTRACT_TO_FIXED_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_extract_to_fixed_array_closure),
    __destroy: Some(__policy::__large_destroy_c_extract_to_fixed_array_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_CALL_WRAPPED_FUNCTION_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_call_wrapped_function_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_call_wrapped_function_impl_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ADD_TO_SET_TABLE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_add_to_set_table_closure),
    __destroy: Some(__policy::__large_destroy_c_add_to_set_table_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_COPY_STRING_CHARACTERS_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_string_characters_closure_2),
    __destroy: Some(__policy::__large_destroy_c_copy_string_characters_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CHANGE_TAGGED_TO_FLOAT64_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_change_tagged_to_float64_closure),
    __destroy: Some(__policy::__large_destroy_c_change_tagged_to_float64_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_HANDLE_STORE_IC_PROTO_HANDLER_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_handle_store_ic_proto_handler_closure),
    __destroy: Some(__policy::__large_destroy_c_handle_store_ic_proto_handler_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SEARCH_ONE_BYTE_IN_ONE_BYTE_STRING_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_search_one_byte_in_one_byte_string_closure),
    __destroy: Some(__policy::__large_destroy_c_search_one_byte_in_one_byte_string_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_ELEMENTS_TRANSITION_AND_STORE_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_elements_transition_and_store_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_elements_transition_and_store_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_FAST_NEW_FUNCTION_CONTEXT_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fast_new_function_context_closure),
    __destroy: Some(__policy::__large_destroy_c_fast_new_function_context_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CALL_FUNCTION_TEMPLATE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_function_template_closure),
    __destroy: Some(__policy::__large_destroy_c_call_function_template_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_DEBUG_BREAK_TRAMPOLINE_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_debug_break_trampoline_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_debug_break_trampoline_impl_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REGEXP_INITIALIZE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_regexp_initialize_closure),
    __destroy: Some(__policy::__large_destroy_c_regexp_initialize_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_VISIT_ALL_TYPED_ARRAY_ELEMENTS_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_visit_all_typed_array_elements_closure),
    __destroy: Some(__policy::__large_destroy_c_visit_all_typed_array_elements_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CHECK_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_check_closure),
    __destroy: Some(__policy::__large_destroy_c_check_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_STORE_SWISS_NAME_DICTIONARY_ENUM_TO_ENTRY_MAPPING_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_store_swiss_name_dictionary_enum_to_entry_mapping_closure),
        __destroy: Some(__policy::__large_destroy_c_store_swiss_name_dictionary_enum_to_entry_mapping_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON_CLOSURE_4: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_branch_if_number_relational_comparison_closure_2),
        __destroy: Some(__policy::__large_destroy_c_branch_if_number_relational_comparison_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_FAST_JS_ARRAY_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_add_constructor_entries_from_fast_js_array_closure),
        __destroy: Some(__policy::__large_destroy_c_add_constructor_entries_from_fast_js_array_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_COPY_RANGE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_range_closure_2),
    __destroy: Some(__policy::__large_destroy_c_copy_range_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_LOOKUP_LINEAR_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_lookup_linear_closure_2),
    __destroy: Some(__policy::__large_destroy_c_lookup_linear_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_ASYNC_GENERATOR_RETURN_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_async_generator_return_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_async_generator_return_impl_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_MAKE_EMBEDDED_FEEDBACK_UPDATER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_make_embedded_feedback_updater_closure_2),
    __destroy: Some(__policy::__large_destroy_c_make_embedded_feedback_updater_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_EXIT_POINT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_exit_point_closure),
    __destroy: Some(__policy::__large_destroy_c_exit_point_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TO_LOWER_CASE_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_to_lower_case_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_to_lower_case_impl_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_branch_if_number_relational_comparison_closure),
        __destroy: Some(__policy::__large_destroy_c_branch_if_number_relational_comparison_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_EXTRACT_TO_FIXED_ARRAY_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_extract_to_fixed_array_closure_2),
    __destroy: Some(__policy::__large_destroy_c_extract_to_fixed_array_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REGEXP_INITIALIZE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_regexp_initialize_closure_2),
    __destroy: Some(__policy::__large_destroy_c_regexp_initialize_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_COPY_PROPERTY_ARRAY_VALUES_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_property_array_values_closure),
    __destroy: Some(__policy::__large_destroy_c_copy_property_array_values_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CALL_RECEIVER_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_receiver_closure),
    __destroy: Some(__policy::__large_destroy_c_call_receiver_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REGEXP_EXEC_INTERNAL_BATCHED_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_regexp_exec_internal_batched_closure),
    __destroy: Some(__policy::__large_destroy_c_regexp_exec_internal_batched_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_FAST_JS_ARRAY_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_add_constructor_entries_from_fast_js_array_closure_2),
        __destroy: Some(__policy::__large_destroy_c_add_constructor_entries_from_fast_js_array_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_ADD_VALUE_TO_KEYED_GROUP_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_add_value_to_keyed_group_closure_2),
    __destroy: Some(__policy::__large_destroy_c_add_value_to_keyed_group_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REGEXP_REPLACE_GLOBAL_SIMPLE_STRING_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_regexp_replace_global_simple_string_closure),
    __destroy: Some(__policy::__large_destroy_c_regexp_replace_global_simple_string_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_COPY_SWISS_NAME_DICTIONARY_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_swiss_name_dictionary_closure),
    __destroy: Some(__policy::__large_destroy_c_copy_swiss_name_dictionary_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_STRING_TO_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_string_to_array_closure_2),
    __destroy: Some(__policy::__large_destroy_c_string_to_array_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_CLONE_OBJECT_IC_SLOW_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_clone_object_ic_slow_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_clone_object_ic_slow_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_SET_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_add_constructor_entries_from_set_closure),
    __destroy: Some(__policy::__large_destroy_c_add_constructor_entries_from_set_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_HAS_PROPERTY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_has_property_closure),
    __destroy: Some(__policy::__large_destroy_c_has_property_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_CALL_WITH_SPREAD_BASELINE_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_call_with_spread_baseline_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_call_with_spread_baseline_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_GENERATE_STORE_FAST_ELEMENT_IC_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_store_fast_element_ic_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_store_fast_element_ic_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TO_LENGTH_INLINE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_to_length_inline_closure),
    __destroy: Some(__policy::__large_destroy_c_to_length_inline_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_ARRAY_PROTOTYPE_PUSH_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_array_prototype_push_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_array_prototype_push_impl_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_STRING_PROTOTYPE_SPLIT_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_string_prototype_split_impl_closure_3),
    __destroy: Some(__policy::__large_destroy_c_generate_string_prototype_split_impl_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CALL_RECEIVER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_receiver_closure_2),
    __destroy: Some(__policy::__large_destroy_c_call_receiver_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_HANDLE_STORE_IC_PROTO_HANDLER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_handle_store_ic_proto_handler_closure_2),
    __destroy: Some(__policy::__large_destroy_c_handle_store_ic_proto_handler_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_FOR_EACH_ENUMERABLE_OWN_PROPERTY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_for_each_enumerable_own_property_closure),
    __destroy: Some(__policy::__large_destroy_c_for_each_enumerable_own_property_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_APPEND_JS_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_append_js_array_closure),
    __destroy: Some(__policy::__large_destroy_c_build_append_js_array_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TRY_TAGGED_TO_FLOAT64_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_try_tagged_to_float64_closure),
    __destroy: Some(__policy::__large_destroy_c_try_tagged_to_float64_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SET_OR_COPY_DATA_PROPERTIES_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_set_or_copy_data_properties_closure),
    __destroy: Some(__policy::__large_destroy_c_set_or_copy_data_properties_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_MAKE_VECTOR_SLOT_FEEDBACK_UPDATER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_make_vector_slot_feedback_updater_closure),
    __destroy: Some(__policy::__large_destroy_c_make_vector_slot_feedback_updater_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_STRING_PROTOTYPE_MATCH_ALL_IMPL_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_string_prototype_match_all_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_string_prototype_match_all_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_GENERATE_RESUME_GENERATOR_BASELINE_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_resume_generator_baseline_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_resume_generator_baseline_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_GENERATE_STRING_PROTOTYPE_SPLIT_IMPL_CLOSURE_3: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_string_prototype_split_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_string_prototype_split_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_GENERATE_STRING_PROTOTYPE_REPLACE_IMPL_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_string_prototype_replace_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_string_prototype_replace_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_GENERATE_STRING_FROM_CHAR_CODE_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_string_from_char_code_impl_closure_2),
    __destroy: Some(__policy::__large_destroy_c_generate_string_from_char_code_impl_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_SUSPEND_GENERATOR_BASELINE_IMPL_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_suspend_generator_baseline_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_suspend_generator_baseline_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_STRING_EQUAL_FAST_LOOP_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_string_equal_fast_loop_closure),
    __destroy: Some(__policy::__large_destroy_c_string_equal_fast_loop_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CREATE_SHALLOW_OBJECT_LITERAL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_shallow_object_literal_closure),
    __destroy: Some(__policy::__large_destroy_c_create_shallow_object_literal_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_FAST_CLONE_JS_OBJECT_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fast_clone_js_object_closure_2),
    __destroy: Some(__policy::__large_destroy_c_fast_clone_js_object_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ALLOC_AND_COPY_STRING_CHARACTERS_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_alloc_and_copy_string_characters_closure),
    __destroy: Some(__policy::__large_destroy_c_alloc_and_copy_string_characters_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_PROTOTYPE_THROW_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_async_from_sync_iterator_prototype_throw_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_async_from_sync_iterator_prototype_throw_impl_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_CHANGE_TAGGED_NON_SMI_TO_INT32_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_change_tagged_non_smi_to_int32_closure),
    __destroy: Some(__policy::__large_destroy_c_change_tagged_non_smi_to_int32_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ALLOC_AND_COPY_STRING_CHARACTERS_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_alloc_and_copy_string_characters_closure_2),
    __destroy: Some(__policy::__large_destroy_c_alloc_and_copy_string_characters_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TAGGED_DOESNT_HAVE_INSTANCE_TYPE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_tagged_doesnt_have_instance_type_closure),
    __destroy: Some(__policy::__large_destroy_c_tagged_doesnt_have_instance_type_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_clone_elements_of_fixed_array_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CloneElementsOfFixedArrayClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_create_object_from_slow_boilerplate_helper_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_visit_all_typed_array_elements_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<VisitAllTypedArrayElementsClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_array_prototype_push_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateArrayPrototypePushImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_await_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<AwaitClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_async_generator_return_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateAsyncGeneratorReturnImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_async_from_sync_iterator_method_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_async_from_sync_iterator_prototype_return_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_async_from_sync_iterator_prototype_throw_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_async_from_sync_iterator_method_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_call_receiver_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_call_receiver_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_call_with_spread_baseline_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateCallWithSpreadBaselineImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_call_function_template_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_table_set_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CollectionsBuiltinsAssemblerTableSetClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_table_set_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CollectionsBuiltinsAssemblerTableSetClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_map_prototype_get_or_insert_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_map_prototype_get_or_insert_impl_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_map_prototype_get_or_insert_impl_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_set_prototype_add_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_add_to_set_table_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CollectionsBuiltinsAssemblerAddToSetTableClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_add_constructor_entries_from_fast_js_array_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_add_constructor_entries_from_fast_js_array_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_add_value_to_keyed_group_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_add_value_to_keyed_group_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_add_value_to_keyed_group_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_find_key_index_for_key_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<FindKeyIndexForKeyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_allocate_js_collection_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<BaseCollectionsAssemblerAllocateJSCollectionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_add_constructor_entries_from_set_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AddConstructorEntriesFromSetClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_fast_new_function_context_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ConstructorBuiltinsAssemblerFastNewFunctionContextClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_fast_new_function_context_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_create_shallow_object_literal_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CreateShallowObjectLiteralClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_suspend_generator_baseline_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_suspend_generator_baseline_impl_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_resume_generator_baseline_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateResumeGeneratorBaselineImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_elements_transition_and_store_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateElementsTransitionAndStoreClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_store_fast_element_ic_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateStoreFastElementICClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_set_or_copy_data_properties_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_set_or_copy_data_properties_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_debug_break_trampoline_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_set_or_copy_data_properties_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_to_lower_case_impl_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ToLowerCaseImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_string_list_from_iterable_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringListFromIterableClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_object_assign_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateObjectAssignImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_regexp_initialize_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RegExpBuiltinsAssemblerRegExpInitializeClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_regexp_initialize_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_regexp_exec_internal_batched_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<RegExpExecInternalBatchedClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_regexp_match_global_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RegExpBuiltinsAssemblerRegExpMatchGlobalClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_regexp_replace_global_simple_string_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_initialize_match_info_from_registers_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<InitializeMatchInfoFromRegistersClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_call_wrapped_function_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateCallWrappedFunctionImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_from_char_code_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_from_char_code_impl_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_search_one_byte_in_one_byte_string_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_prototype_replace_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_prototype_replace_impl_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_prototype_match_all_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_prototype_match_all_impl_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_string_to_array_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<StringBuiltinsAssemblerStringToArrayClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_string_to_array_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<StringBuiltinsAssemblerStringToArrayClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_prototype_split_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_prototype_split_impl_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_prototype_split_impl_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_copy_string_characters_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CopyStringCharactersClosure<String>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_copy_string_characters_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CopyStringCharactersClosure<RawPtrT>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_alloc_and_copy_string_characters_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AllocAndCopyStringCharactersClosure<RawPtrT>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_alloc_and_copy_string_characters_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AllocAndCopyStringCharactersClosure<String>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_string_equal_fast_loop_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<StringBuiltinsAssemblerStringEqualFastLoopClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_string_equal_fast_loop_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringBuiltinsAssemblerStringEqualFastLoopClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_string_equal_loop_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<StringEqualLoopClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_fast_clone_js_object_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<FastCloneJSObjectClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_fast_clone_js_object_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<FastCloneJSObjectClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_to_number_inline_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerToNumberInlineClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_to_length_inline_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerToLengthInlineClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_to_length_inline_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerToLengthInlineClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_lookup_linear_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LookupLinearClosure<DescriptorArray>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_lookup_linear_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LookupLinearClosure<TransitionArray>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_for_each_enumerable_own_property_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerForEachEnumerableOwnPropertyClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_for_each_enumerable_own_property_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerForEachEnumerableOwnPropertyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_initialize_fields_with_root_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<InitializeFieldsWithRootClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_branch_if_number_relational_comparison_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_branch_if_number_relational_comparison_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_branch_if_number_relational_comparison_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_branch_if_number_relational_comparison_closure_4(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_branch_if_number_relational_comparison_closure_5(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_branch_if_number_relational_comparison_closure_6(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_branch_if_same_value_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerBranchIfSameValueClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_branch_if_same_value_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerBranchIfSameValueClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_branch_if_same_value_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerBranchIfSameValueClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_check_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<CodeStubAssemblerCheckClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_has_property_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerHasPropertyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_store_swiss_name_dictionary_enum_to_entry_mapping_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StoreSwissNameDictionaryEnumToEntryMappingClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_swiss_name_dictionary_increase_element_count_or_bailout_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<SwissNameDictionaryIncreaseElementCountOrBailoutClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_swiss_name_dictionary_update_counts_for_deletion_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<SwissNameDictionaryUpdateCountsForDeletionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_copy_swiss_name_dictionary_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerCopySwissNameDictionaryClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_copy_swiss_name_dictionary_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerCopySwissNameDictionaryClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_allocate_array_list_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<AllocateArrayListClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_tagged_doesnt_have_instance_type_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_append_js_array_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<BuildAppendJSArrayClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_extract_to_fixed_array_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ExtractToFixedArrayClosure<Smi>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_extract_to_fixed_array_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ExtractToFixedArrayClosure<IntPtrT>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_copy_elements_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CopyElementsClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_copy_range_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CopyRangeClosureSmi>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_copy_range_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CopyRangeClosureObject>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_copy_property_array_values_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CopyPropertyArrayValuesClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_try_tagged_to_float64_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerTryTaggedToFloat64Closure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_change_tagged_non_smi_to_int32_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerChangeTaggedNonSmiToInt32Closure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_change_tagged_to_float64_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerChangeTaggedToFloat64Closure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_handle_load_ic_proto_handler_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<HandleLoadICProtoHandlerClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_handle_store_ic_proto_handler_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AccessorAssemblerHandleStoreICProtoHandlerClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_handle_store_ic_proto_handler_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AccessorAssemblerHandleStoreICProtoHandlerClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_clone_object_ic_slow_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateCloneObjectICSlowClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_exit_point_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ExitPointClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_make_vector_slot_feedback_updater_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_3::<MakeVectorSlotFeedbackUpdaterClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_make_embedded_feedback_updater_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_make_embedded_feedback_updater_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_fn(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<function_2<TNode<Name>>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_clone_elements_of_fixed_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CloneElementsOfFixedArrayClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_create_object_from_slow_boilerplate_helper_impl_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_visit_all_typed_array_elements_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<VisitAllTypedArrayElementsClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_array_prototype_push_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateArrayPrototypePushImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_await_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<AwaitClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_async_generator_return_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateAsyncGeneratorReturnImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_async_from_sync_iterator_method_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_async_from_sync_iterator_prototype_return_impl_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_async_from_sync_iterator_prototype_throw_impl_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_async_from_sync_iterator_method_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_call_receiver_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_call_receiver_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_call_with_spread_baseline_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateCallWithSpreadBaselineImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_call_function_template_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_table_set_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CollectionsBuiltinsAssemblerTableSetClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_table_set_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CollectionsBuiltinsAssemblerTableSetClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_map_prototype_get_or_insert_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_map_prototype_get_or_insert_impl_closure_2(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_map_prototype_get_or_insert_impl_closure_3(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_set_prototype_add_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_add_to_set_table_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CollectionsBuiltinsAssemblerAddToSetTableClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_add_constructor_entries_from_fast_js_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_add_constructor_entries_from_fast_js_array_closure_2(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_add_value_to_keyed_group_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_add_value_to_keyed_group_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_add_value_to_keyed_group_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_find_key_index_for_key_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<FindKeyIndexForKeyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_allocate_js_collection_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<BaseCollectionsAssemblerAllocateJSCollectionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_add_constructor_entries_from_set_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<AddConstructorEntriesFromSetClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_fast_new_function_context_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ConstructorBuiltinsAssemblerFastNewFunctionContextClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_fast_new_function_context_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_create_shallow_object_literal_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CreateShallowObjectLiteralClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_suspend_generator_baseline_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_suspend_generator_baseline_impl_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_resume_generator_baseline_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateResumeGeneratorBaselineImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_elements_transition_and_store_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateElementsTransitionAndStoreClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_store_fast_element_ic_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateStoreFastElementICClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_set_or_copy_data_properties_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_set_or_copy_data_properties_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_debug_break_trampoline_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_set_or_copy_data_properties_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_to_lower_case_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ToLowerCaseImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_string_list_from_iterable_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringListFromIterableClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_object_assign_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateObjectAssignImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_regexp_initialize_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<RegExpBuiltinsAssemblerRegExpInitializeClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_regexp_initialize_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_regexp_exec_internal_batched_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<RegExpExecInternalBatchedClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_regexp_match_global_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<RegExpBuiltinsAssemblerRegExpMatchGlobalClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_regexp_replace_global_simple_string_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_initialize_match_info_from_registers_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<InitializeMatchInfoFromRegistersClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_call_wrapped_function_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateCallWrappedFunctionImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_from_char_code_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_from_char_code_impl_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_search_one_byte_in_one_byte_string_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_prototype_replace_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_prototype_replace_impl_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_prototype_match_all_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_prototype_match_all_impl_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_string_to_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringBuiltinsAssemblerStringToArrayClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_string_to_array_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringBuiltinsAssemblerStringToArrayClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_prototype_split_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_prototype_split_impl_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_prototype_split_impl_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_string_characters_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CopyStringCharactersClosure<RawPtrT>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_string_characters_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CopyStringCharactersClosure<String>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_alloc_and_copy_string_characters_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<AllocAndCopyStringCharactersClosure<RawPtrT>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_alloc_and_copy_string_characters_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<AllocAndCopyStringCharactersClosure<String>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_string_equal_fast_loop_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringBuiltinsAssemblerStringEqualFastLoopClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_string_equal_fast_loop_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringBuiltinsAssemblerStringEqualFastLoopClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_string_equal_loop_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringEqualLoopClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_fast_clone_js_object_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<FastCloneJSObjectClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_fast_clone_js_object_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<FastCloneJSObjectClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_to_number_inline_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerToNumberInlineClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_to_length_inline_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerToLengthInlineClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_to_length_inline_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerToLengthInlineClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_lookup_linear_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<LookupLinearClosure<TransitionArray>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_lookup_linear_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<LookupLinearClosure<DescriptorArray>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_for_each_enumerable_own_property_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerForEachEnumerableOwnPropertyClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_for_each_enumerable_own_property_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerForEachEnumerableOwnPropertyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_initialize_fields_with_root_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<InitializeFieldsWithRootClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_branch_if_number_relational_comparison_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_branch_if_number_relational_comparison_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_branch_if_number_relational_comparison_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_branch_if_number_relational_comparison_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_branch_if_number_relational_comparison_closure_5(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_branch_if_number_relational_comparison_closure_6(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_branch_if_same_value_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerBranchIfSameValueClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_branch_if_same_value_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerBranchIfSameValueClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_branch_if_same_value_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerBranchIfSameValueClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_check_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<CodeStubAssemblerCheckClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_has_property_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerHasPropertyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_store_swiss_name_dictionary_enum_to_entry_mapping_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<StoreSwissNameDictionaryEnumToEntryMappingClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_swiss_name_dictionary_increase_element_count_or_bailout_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<SwissNameDictionaryIncreaseElementCountOrBailoutClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_swiss_name_dictionary_update_counts_for_deletion_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<SwissNameDictionaryUpdateCountsForDeletionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_swiss_name_dictionary_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerCopySwissNameDictionaryClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_swiss_name_dictionary_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerCopySwissNameDictionaryClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_allocate_array_list_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<AllocateArrayListClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_tagged_doesnt_have_instance_type_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_append_js_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<BuildAppendJSArrayClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_extract_to_fixed_array_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<ExtractToFixedArrayClosure<IntPtrT>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_extract_to_fixed_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ExtractToFixedArrayClosure<Smi>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_elements_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CopyElementsClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_range_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CopyRangeClosureObject>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_range_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CopyRangeClosureSmi>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_property_array_values_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CopyPropertyArrayValuesClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_try_tagged_to_float64_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerTryTaggedToFloat64Closure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_change_tagged_non_smi_to_int32_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerChangeTaggedNonSmiToInt32Closure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_change_tagged_to_float64_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerChangeTaggedToFloat64Closure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_handle_load_ic_proto_handler_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<HandleLoadICProtoHandlerClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_handle_store_ic_proto_handler_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<AccessorAssemblerHandleStoreICProtoHandlerClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_handle_store_ic_proto_handler_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<AccessorAssemblerHandleStoreICProtoHandlerClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_clone_object_ic_slow_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateCloneObjectICSlowClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_exit_point_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ExitPointClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_make_vector_slot_feedback_updater_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<MakeVectorSlotFeedbackUpdaterClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_make_embedded_feedback_updater_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_make_embedded_feedback_updater_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_fn(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<function_2<TNode<Name>>>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Context>> {
    #[inline]
    pub unsafe fn __empty_func_91(p1: *const __policy_storage) -> TNode<Context> { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_generate_construct_with_spread_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure;
        __invoke_r::<
            *mut ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure,
            TNode<Context>,
            ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_construct_with_spread_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure;
        __invoke_r::<
            *mut ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure,
            TNode<Context>,
            ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_construct_forward_all_args_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure;
        __invoke_r::<
            *mut ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure,
            TNode<Context>,
            ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_construct_forward_all_args_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure;
        __invoke_r::<
            *mut ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure,
            TNode<Context>,
            ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_construct_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructBaselineAssemblerGenerateConstructBaselineImplClosure;
        __invoke_r::<
            *mut ConstructBaselineAssemblerGenerateConstructBaselineImplClosure,
            TNode<Context>,
            ConstructBaselineAssemblerGenerateConstructBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_construct_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure;
        __invoke_r::<
            *mut ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure,
            TNode<Context>,
            ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_to_number_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateToNumberBaselineImplClosure;
        __invoke_r::<
            *mut GenerateToNumberBaselineImplClosure,
            TNode<Context>,
            GenerateToNumberBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_to_numeric_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateToNumericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateToNumericBaselineImplClosure,
            TNode<Context>,
            GenerateToNumericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateAddGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateAddGenericBaselineImplClosure,
            TNode<Context>,
            GenerateAddGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_subtract_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateSubtractGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateSubtractGenericBaselineImplClosure,
            TNode<Context>,
            GenerateSubtractGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_multiply_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateMultiplyGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateMultiplyGenericBaselineImplClosure,
            TNode<Context>,
            GenerateMultiplyGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_divide_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateDivideGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateDivideGenericBaselineImplClosure,
            TNode<Context>,
            GenerateDivideGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_modulus_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateModulusGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateModulusGenericBaselineImplClosure,
            TNode<Context>,
            GenerateModulusGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_exponentiate_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateExponentiateGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateExponentiateGenericBaselineImplClosure,
            TNode<Context>,
            GenerateExponentiateGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_bitwise_or_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateBitwiseOrGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateBitwiseOrGenericBaselineImplClosure,
            TNode<Context>,
            GenerateBitwiseOrGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_bitwise_xor_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateBitwiseXorGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateBitwiseXorGenericBaselineImplClosure,
            TNode<Context>,
            GenerateBitwiseXorGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_bitwise_and_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateBitwiseAndGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateBitwiseAndGenericBaselineImplClosure,
            TNode<Context>,
            GenerateBitwiseAndGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_shift_left_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateShiftLeftGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateShiftLeftGenericBaselineImplClosure,
            TNode<Context>,
            GenerateShiftLeftGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_shift_right_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateShiftRightGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateShiftRightGenericBaselineImplClosure,
            TNode<Context>,
            GenerateShiftRightGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_shift_right_logical_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateShiftRightLogicalGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateShiftRightLogicalGenericBaselineImplClosure,
            TNode<Context>,
            GenerateShiftRightLogicalGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateAddSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateAddSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateAddSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_subtract_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateSubtractSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateSubtractSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateSubtractSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_multiply_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateMultiplySmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateMultiplySmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateMultiplySmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_divide_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateDivideSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateDivideSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateDivideSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_modulus_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateModulusSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateModulusSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateModulusSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_exponentiate_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateExponentiateSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateExponentiateSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateExponentiateSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_bitwise_or_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateBitwiseOrSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateBitwiseOrSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateBitwiseOrSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_bitwise_xor_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateBitwiseXorSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateBitwiseXorSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateBitwiseXorSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_bitwise_and_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateBitwiseAndSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateBitwiseAndSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateBitwiseAndSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_shift_left_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateShiftLeftSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateShiftLeftSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateShiftLeftSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_shift_right_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateShiftRightSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateShiftRightSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateShiftRightSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_shift_right_logical_smi_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateShiftRightLogicalSmiGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateShiftRightLogicalSmiGenericBaselineImplClosure,
            TNode<Context>,
            GenerateShiftRightLogicalSmiGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_less_than_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateLessThanGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateLessThanGenericBaselineImplClosure,
            TNode<Context>,
            GenerateLessThanGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_less_than_or_equal_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateLessThanOrEqualGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateLessThanOrEqualGenericBaselineImplClosure,
            TNode<Context>,
            GenerateLessThanOrEqualGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_greater_than_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateGreaterThanGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateGreaterThanGenericBaselineImplClosure,
            TNode<Context>,
            GenerateGreaterThanGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_greater_than_or_equal_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateGreaterThanOrEqualGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateGreaterThanOrEqualGenericBaselineImplClosure,
            TNode<Context>,
            GenerateGreaterThanOrEqualGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_lhs_is_string_constant_internalize_with_vector_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure;
        __invoke_r::<*mut AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure, TNode<Context>, AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure;
        __invoke_r::<*mut AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure, TNode<Context>, AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_rhs_is_string_constant_internalize_with_vector_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure;
        __invoke_r::<*mut AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure, TNode<Context>, AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure;
        __invoke_r::<*mut AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure, TNode<Context>, AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_equal_with_embedded_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateEqualWithEmbeddedFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateEqualWithEmbeddedFeedbackImplClosure,
            TNode<Context>,
            GenerateEqualWithEmbeddedFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure,
            TNode<Context>,
            GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_equal_generic_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateEqualGenericBaselineImplClosure;
        __invoke_r::<
            *mut GenerateEqualGenericBaselineImplClosure,
            TNode<Context>,
            GenerateEqualGenericBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure,
            TNode<Context>,
            GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_equal_any_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateEqualAnyBaselineImplClosure;
        __invoke_r::<
            *mut GenerateEqualAnyBaselineImplClosure,
            TNode<Context>,
            GenerateEqualAnyBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure;
        __invoke_r::<
            *mut GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure,
            TNode<Context>,
            GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure;
        __invoke_r::<
            *mut GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure,
            TNode<Context>,
            GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateAddWithFeedbackImplClosure;
        __invoke_r::<*mut GenerateAddWithFeedbackImplClosure, TNode<Context>, GenerateAddWithFeedbackImplClosure, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_generate_subtract_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateSubtractWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateSubtractWithFeedbackImplClosure,
            TNode<Context>,
            GenerateSubtractWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_multiply_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateMultiplyWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateMultiplyWithFeedbackImplClosure,
            TNode<Context>,
            GenerateMultiplyWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_divide_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateDivideWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateDivideWithFeedbackImplClosure,
            TNode<Context>,
            GenerateDivideWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_modulus_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateModulusWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateModulusWithFeedbackImplClosure,
            TNode<Context>,
            GenerateModulusWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_exponentiate_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateExponentiateWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateExponentiateWithFeedbackImplClosure,
            TNode<Context>,
            GenerateExponentiateWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_bitwise_or_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateBitwiseOrWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateBitwiseOrWithFeedbackImplClosure,
            TNode<Context>,
            GenerateBitwiseOrWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_bitwise_xor_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateBitwiseXorWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateBitwiseXorWithFeedbackImplClosure,
            TNode<Context>,
            GenerateBitwiseXorWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_bitwise_and_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateBitwiseAndWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateBitwiseAndWithFeedbackImplClosure,
            TNode<Context>,
            GenerateBitwiseAndWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_shift_left_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateShiftLeftWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateShiftLeftWithFeedbackImplClosure,
            TNode<Context>,
            GenerateShiftLeftWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_shift_right_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateShiftRightWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateShiftRightWithFeedbackImplClosure,
            TNode<Context>,
            GenerateShiftRightWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_shift_right_logical_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateShiftRightLogicalWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateShiftRightLogicalWithFeedbackImplClosure,
            TNode<Context>,
            GenerateShiftRightLogicalWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_to_number_closure(__buf: *const __policy_storage) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToNumberClosure;
        __invoke_r::<*mut ToNumberClosure, TNode<Context>, ToNumberClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_equal_and_try_patch_code_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateEqualAndTryPatchCodeClosure;
        __invoke_r::<
            *mut GenerateEqualAndTryPatchCodeClosure,
            TNode<Context>,
            GenerateEqualAndTryPatchCodeClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_less_than_and_try_patch_code_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateLessThanAndTryPatchCodeClosure;
        __invoke_r::<
            *mut GenerateLessThanAndTryPatchCodeClosure,
            TNode<Context>,
            GenerateLessThanAndTryPatchCodeClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_less_than_or_equal_and_try_patch_code_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateLessThanOrEqualAndTryPatchCodeClosure;
        __invoke_r::<
            *mut GenerateLessThanOrEqualAndTryPatchCodeClosure,
            TNode<Context>,
            GenerateLessThanOrEqualAndTryPatchCodeClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_greater_than_and_try_patch_code_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateGreaterThanAndTryPatchCodeClosure;
        __invoke_r::<
            *mut GenerateGreaterThanAndTryPatchCodeClosure,
            TNode<Context>,
            GenerateGreaterThanAndTryPatchCodeClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_greater_than_or_equal_and_try_patch_code_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateGreaterThanOrEqualAndTryPatchCodeClosure;
        __invoke_r::<
            *mut GenerateGreaterThanOrEqualAndTryPatchCodeClosure,
            TNode<Context>,
            GenerateGreaterThanOrEqualAndTryPatchCodeClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_binary_op_and_try_patch_code_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure;
        __invoke_r::<
            *mut CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure,
            TNode<Context>,
            CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_relational_comparison_closure(__buf: *const __policy_storage) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RelationalComparisonClosure;
        __invoke_r::<*mut RelationalComparisonClosure, TNode<Context>, RelationalComparisonClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_equal_closure(__buf: *const __policy_storage) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut EqualClosure;
        __invoke_r::<*mut EqualClosure, TNode<Context>, EqualClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_global_ic_try_handler_case_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerLoadGlobalICTryHandlerCaseClosure;
        __invoke_r::<
            *mut AccessorAssemblerLoadGlobalICTryHandlerCaseClosure,
            TNode<Context>,
            AccessorAssemblerLoadGlobalICTryHandlerCaseClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_load_ic_field_baseline_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure,
            TNode<Context>,
            AccessorAssemblerGenerateLoadICFieldBaselineClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_load_global_ic_closure(__buf: *const __policy_storage) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerGenerateLoadGlobalICClosure_2;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLoadGlobalICClosure_2,
            TNode<Context>,
            AccessorAssemblerGenerateLoadGlobalICClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_lazy_load_ic_parameters_closure(__buf: *const __policy_storage) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerLazyLoadICParametersClosure_2;
        __invoke_r::<
            *mut AccessorAssemblerLazyLoadICParametersClosure_2,
            TNode<Context>,
            AccessorAssemblerLazyLoadICParametersClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_bitwise_binary_op_closure(__buf: *const __policy_storage) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateBitwiseBinaryOpClosure;
        __invoke_r::<*mut GenerateBitwiseBinaryOpClosure, TNode<Context>, GenerateBitwiseBinaryOpClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_binary_op_with_embedded_feedback_without_dispatch_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure;
        __invoke_r::<
            *mut BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure,
            TNode<Context>,
            BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_binary_op_with_feedback_without_dispatch_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure;
        __invoke_r::<
            *mut InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure,
            TNode<Context>,
            InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_binary_op_smi_with_embedded_feedback_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut BinaryOpSmiWithEmbeddedFeedbackClosure;
        __invoke_r::<
            *mut BinaryOpSmiWithEmbeddedFeedbackClosure,
            TNode<Context>,
            BinaryOpSmiWithEmbeddedFeedbackClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_bitwise_binary_op_with_embedded_feedback_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut BitwiseBinaryOpWithEmbeddedFeedbackClosure;
        __invoke_r::<
            *mut BitwiseBinaryOpWithEmbeddedFeedbackClosure,
            TNode<Context>,
            BitwiseBinaryOpWithEmbeddedFeedbackClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_bitwise_binary_smi_op_with_embedded_feedback_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut BitwiseBinarySmiOpWithEmbeddedFeedbackClosure;
        __invoke_r::<
            *mut BitwiseBinarySmiOpWithEmbeddedFeedbackClosure,
            TNode<Context>,
            BitwiseBinarySmiOpWithEmbeddedFeedbackClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_lda_global_closure(__buf: *const __policy_storage) -> TNode<Context> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_2;
        __invoke_r::<
            *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_2,
            TNode<Context>,
            InterpreterLoadGlobalAssemblerLdaGlobalClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_impl_closure(__buf: *const __policy_storage) -> TNode<Context> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetNamedPropertyAssemblerGenerateImplClosure_3;
        __invoke_r::<
            *mut GetNamedPropertyAssemblerGenerateImplClosure_3,
            TNode<Context>,
            GetNamedPropertyAssemblerGenerateImplClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn new_108() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_91),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_with_spread_baseline_impl_closure(
        this: *mut Self,
        __f: *mut ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_with_spread_baseline_impl_closure);
        (*this).__policy =
            __policy::__create::<ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure,
                >())
                    as *mut ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_with_spread_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_with_spread_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<
            ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure,
                >())
                    as *mut ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_forward_all_args_baseline_impl_closure(
        this: *mut Self,
        __f: *mut ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_forward_all_args_baseline_impl_closure);
        (*this).__policy = __policy::__create::<
            ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure,
                >())
                    as *mut ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_forward_all_args_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_forward_all_args_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<
            ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure>()) as *mut ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_baseline_impl_closure(
        this: *mut Self,
        __f: *mut ConstructBaselineAssemblerGenerateConstructBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ConstructBaselineAssemblerGenerateConstructBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_baseline_impl_closure);
        (*this).__policy = __policy::__create::<ConstructBaselineAssemblerGenerateConstructBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ConstructBaselineAssemblerGenerateConstructBaselineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ConstructBaselineAssemblerGenerateConstructBaselineImplClosure>())
                    as *mut ConstructBaselineAssemblerGenerateConstructBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_with_feedback_impl_closure);
        (*this).__policy =
            __policy::__create::<ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure>())
                    as *mut ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_to_number_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateToNumberBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateToNumberBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_to_number_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateToNumberBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateToNumberBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateToNumberBaselineImplClosure>())
                    as *mut GenerateToNumberBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_to_numeric_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateToNumericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateToNumericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_to_numeric_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateToNumericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateToNumericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateToNumericBaselineImplClosure>())
                    as *mut GenerateToNumericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAddGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_add_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAddGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateAddGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddGenericBaselineImplClosure>())
                    as *mut GenerateAddGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_subtract_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateSubtractGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateSubtractGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_subtract_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateSubtractGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateSubtractGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateSubtractGenericBaselineImplClosure>())
                    as *mut GenerateSubtractGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_multiply_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateMultiplyGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateMultiplyGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_multiply_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateMultiplyGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateMultiplyGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateMultiplyGenericBaselineImplClosure>())
                    as *mut GenerateMultiplyGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_divide_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateDivideGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateDivideGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_divide_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateDivideGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateDivideGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateDivideGenericBaselineImplClosure>())
                    as *mut GenerateDivideGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_modulus_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateModulusGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateModulusGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_modulus_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateModulusGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateModulusGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateModulusGenericBaselineImplClosure>())
                    as *mut GenerateModulusGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exponentiate_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateExponentiateGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateExponentiateGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_exponentiate_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateExponentiateGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateExponentiateGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateExponentiateGenericBaselineImplClosure>())
                    as *mut GenerateExponentiateGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_bitwise_or_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateBitwiseOrGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateBitwiseOrGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_bitwise_or_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateBitwiseOrGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateBitwiseOrGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateBitwiseOrGenericBaselineImplClosure>())
                    as *mut GenerateBitwiseOrGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_bitwise_xor_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateBitwiseXorGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateBitwiseXorGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_bitwise_xor_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateBitwiseXorGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateBitwiseXorGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateBitwiseXorGenericBaselineImplClosure>())
                    as *mut GenerateBitwiseXorGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_bitwise_and_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateBitwiseAndGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateBitwiseAndGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_bitwise_and_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateBitwiseAndGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateBitwiseAndGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateBitwiseAndGenericBaselineImplClosure>())
                    as *mut GenerateBitwiseAndGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_shift_left_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateShiftLeftGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateShiftLeftGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_shift_left_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateShiftLeftGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateShiftLeftGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateShiftLeftGenericBaselineImplClosure>())
                    as *mut GenerateShiftLeftGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_shift_right_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateShiftRightGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateShiftRightGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_shift_right_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateShiftRightGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateShiftRightGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateShiftRightGenericBaselineImplClosure>())
                    as *mut GenerateShiftRightGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_shift_right_logical_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateShiftRightLogicalGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateShiftRightLogicalGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_shift_right_logical_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateShiftRightLogicalGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateShiftRightLogicalGenericBaselineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateShiftRightLogicalGenericBaselineImplClosure>())
                    as *mut GenerateShiftRightLogicalGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAddSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_add_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAddSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateAddSmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddSmiGenericBaselineImplClosure>())
                    as *mut GenerateAddSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_subtract_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateSubtractSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateSubtractSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_subtract_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateSubtractSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateSubtractSmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateSubtractSmiGenericBaselineImplClosure>())
                    as *mut GenerateSubtractSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_multiply_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateMultiplySmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateMultiplySmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_multiply_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateMultiplySmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateMultiplySmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateMultiplySmiGenericBaselineImplClosure>())
                    as *mut GenerateMultiplySmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_divide_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateDivideSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateDivideSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_divide_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateDivideSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateDivideSmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateDivideSmiGenericBaselineImplClosure>())
                    as *mut GenerateDivideSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_modulus_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateModulusSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateModulusSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_modulus_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateModulusSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateModulusSmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateModulusSmiGenericBaselineImplClosure>())
                    as *mut GenerateModulusSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exponentiate_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateExponentiateSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateExponentiateSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_exponentiate_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateExponentiateSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateExponentiateSmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateExponentiateSmiGenericBaselineImplClosure>())
                    as *mut GenerateExponentiateSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_bitwise_or_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateBitwiseOrSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateBitwiseOrSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_bitwise_or_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateBitwiseOrSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateBitwiseOrSmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateBitwiseOrSmiGenericBaselineImplClosure>())
                    as *mut GenerateBitwiseOrSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_bitwise_xor_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateBitwiseXorSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateBitwiseXorSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_bitwise_xor_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateBitwiseXorSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateBitwiseXorSmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateBitwiseXorSmiGenericBaselineImplClosure>())
                    as *mut GenerateBitwiseXorSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_bitwise_and_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateBitwiseAndSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateBitwiseAndSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_bitwise_and_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateBitwiseAndSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateBitwiseAndSmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateBitwiseAndSmiGenericBaselineImplClosure>())
                    as *mut GenerateBitwiseAndSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_shift_left_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateShiftLeftSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateShiftLeftSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_shift_left_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateShiftLeftSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateShiftLeftSmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateShiftLeftSmiGenericBaselineImplClosure>())
                    as *mut GenerateShiftLeftSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_shift_right_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateShiftRightSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateShiftRightSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_shift_right_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateShiftRightSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateShiftRightSmiGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateShiftRightSmiGenericBaselineImplClosure>())
                    as *mut GenerateShiftRightSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_shift_right_logical_smi_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateShiftRightLogicalSmiGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateShiftRightLogicalSmiGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_shift_right_logical_smi_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateShiftRightLogicalSmiGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateShiftRightLogicalSmiGenericBaselineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateShiftRightLogicalSmiGenericBaselineImplClosure>())
                    as *mut GenerateShiftRightLogicalSmiGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_less_than_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateLessThanGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateLessThanGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_less_than_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateLessThanGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateLessThanGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateLessThanGenericBaselineImplClosure>())
                    as *mut GenerateLessThanGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_less_than_or_equal_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateLessThanOrEqualGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateLessThanOrEqualGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_less_than_or_equal_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateLessThanOrEqualGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateLessThanOrEqualGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateLessThanOrEqualGenericBaselineImplClosure>())
                    as *mut GenerateLessThanOrEqualGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_greater_than_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateGreaterThanGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateGreaterThanGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_greater_than_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateGreaterThanGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateGreaterThanGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateGreaterThanGenericBaselineImplClosure>())
                    as *mut GenerateGreaterThanGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_greater_than_or_equal_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateGreaterThanOrEqualGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateGreaterThanOrEqualGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_greater_than_or_equal_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateGreaterThanOrEqualGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateGreaterThanOrEqualGenericBaselineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateGreaterThanOrEqualGenericBaselineImplClosure>())
                    as *mut GenerateGreaterThanOrEqualGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_with_vector_impl_closure(
        this: *mut Self,
        __f: *mut AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_lhs_is_string_constant_internalize_with_vector_impl_closure);
        (*this).__policy = __policy::__create::<AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure>()) as *mut AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure(
        this: *mut Self,
        __f: *mut AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure);
        (*this).__policy = __policy::__create::<AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>()) as *mut AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_with_vector_impl_closure(
        this: *mut Self,
        __f: *mut AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_rhs_is_string_constant_internalize_with_vector_impl_closure);
        (*this).__policy = __policy::__create::<AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure>()) as *mut AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure(
        this: *mut Self,
        __f: *mut AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure);
        (*this).__policy = __policy::__create::<AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>()) as *mut AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_equal_with_embedded_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateEqualWithEmbeddedFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateEqualWithEmbeddedFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_equal_with_embedded_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateEqualWithEmbeddedFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateEqualWithEmbeddedFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateEqualWithEmbeddedFeedbackImplClosure>())
                    as *mut GenerateEqualWithEmbeddedFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>())
                    as *mut GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_equal_generic_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateEqualGenericBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateEqualGenericBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_equal_generic_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateEqualGenericBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateEqualGenericBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateEqualGenericBaselineImplClosure>())
                    as *mut GenerateEqualGenericBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>())
                    as *mut GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_equal_any_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateEqualAnyBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateEqualAnyBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_equal_any_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateEqualAnyBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateEqualAnyBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateEqualAnyBaselineImplClosure>())
                    as *mut GenerateEqualAnyBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>())
                    as *mut GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>())
                    as *mut GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAddWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_add_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAddWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateAddWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddWithFeedbackImplClosure>())
                    as *mut GenerateAddWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_subtract_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateSubtractWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateSubtractWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_subtract_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateSubtractWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateSubtractWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateSubtractWithFeedbackImplClosure>())
                    as *mut GenerateSubtractWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_multiply_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateMultiplyWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateMultiplyWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_multiply_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateMultiplyWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateMultiplyWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateMultiplyWithFeedbackImplClosure>())
                    as *mut GenerateMultiplyWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_divide_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateDivideWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateDivideWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_divide_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateDivideWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateDivideWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateDivideWithFeedbackImplClosure>())
                    as *mut GenerateDivideWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_modulus_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateModulusWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateModulusWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_modulus_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateModulusWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateModulusWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateModulusWithFeedbackImplClosure>())
                    as *mut GenerateModulusWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exponentiate_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateExponentiateWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateExponentiateWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_exponentiate_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateExponentiateWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateExponentiateWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateExponentiateWithFeedbackImplClosure>())
                    as *mut GenerateExponentiateWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_bitwise_or_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateBitwiseOrWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateBitwiseOrWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_bitwise_or_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateBitwiseOrWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateBitwiseOrWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateBitwiseOrWithFeedbackImplClosure>())
                    as *mut GenerateBitwiseOrWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_bitwise_xor_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateBitwiseXorWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateBitwiseXorWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_bitwise_xor_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateBitwiseXorWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateBitwiseXorWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateBitwiseXorWithFeedbackImplClosure>())
                    as *mut GenerateBitwiseXorWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_bitwise_and_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateBitwiseAndWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateBitwiseAndWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_bitwise_and_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateBitwiseAndWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateBitwiseAndWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateBitwiseAndWithFeedbackImplClosure>())
                    as *mut GenerateBitwiseAndWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_shift_left_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateShiftLeftWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateShiftLeftWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_shift_left_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateShiftLeftWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateShiftLeftWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateShiftLeftWithFeedbackImplClosure>())
                    as *mut GenerateShiftLeftWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_shift_right_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateShiftRightWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateShiftRightWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_shift_right_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateShiftRightWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateShiftRightWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateShiftRightWithFeedbackImplClosure>())
                    as *mut GenerateShiftRightWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_shift_right_logical_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateShiftRightLogicalWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateShiftRightLogicalWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_shift_right_logical_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateShiftRightLogicalWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateShiftRightLogicalWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateShiftRightLogicalWithFeedbackImplClosure>())
                    as *mut GenerateShiftRightLogicalWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_number_closure(this: *mut Self, __f: *mut ToNumberClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToNumberClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_to_number_closure);
        (*this).__policy = __policy::__create::<ToNumberClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ToNumberClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ToNumberClosure>()) as *mut ToNumberClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_equal_and_try_patch_code_closure(
        this: *mut Self,
        __f: *mut GenerateEqualAndTryPatchCodeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateEqualAndTryPatchCodeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_equal_and_try_patch_code_closure);
        (*this).__policy = __policy::__create::<GenerateEqualAndTryPatchCodeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateEqualAndTryPatchCodeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateEqualAndTryPatchCodeClosure>())
                    as *mut GenerateEqualAndTryPatchCodeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_less_than_and_try_patch_code_closure(
        this: *mut Self,
        __f: *mut GenerateLessThanAndTryPatchCodeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateLessThanAndTryPatchCodeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_less_than_and_try_patch_code_closure);
        (*this).__policy = __policy::__create::<GenerateLessThanAndTryPatchCodeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateLessThanAndTryPatchCodeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateLessThanAndTryPatchCodeClosure>())
                    as *mut GenerateLessThanAndTryPatchCodeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_less_than_or_equal_and_try_patch_code_closure(
        this: *mut Self,
        __f: *mut GenerateLessThanOrEqualAndTryPatchCodeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateLessThanOrEqualAndTryPatchCodeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_less_than_or_equal_and_try_patch_code_closure);
        (*this).__policy = __policy::__create::<GenerateLessThanOrEqualAndTryPatchCodeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateLessThanOrEqualAndTryPatchCodeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateLessThanOrEqualAndTryPatchCodeClosure>())
                    as *mut GenerateLessThanOrEqualAndTryPatchCodeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_greater_than_and_try_patch_code_closure(
        this: *mut Self,
        __f: *mut GenerateGreaterThanAndTryPatchCodeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateGreaterThanAndTryPatchCodeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_greater_than_and_try_patch_code_closure);
        (*this).__policy = __policy::__create::<GenerateGreaterThanAndTryPatchCodeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateGreaterThanAndTryPatchCodeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateGreaterThanAndTryPatchCodeClosure>())
                    as *mut GenerateGreaterThanAndTryPatchCodeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_greater_than_or_equal_and_try_patch_code_closure(
        this: *mut Self,
        __f: *mut GenerateGreaterThanOrEqualAndTryPatchCodeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateGreaterThanOrEqualAndTryPatchCodeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_greater_than_or_equal_and_try_patch_code_closure);
        (*this).__policy = __policy::__create::<GenerateGreaterThanOrEqualAndTryPatchCodeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateGreaterThanOrEqualAndTryPatchCodeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateGreaterThanOrEqualAndTryPatchCodeClosure>())
                    as *mut GenerateGreaterThanOrEqualAndTryPatchCodeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_binary_op_and_try_patch_code_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_binary_op_and_try_patch_code_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure>())
                    as *mut CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_relational_comparison_closure(this: *mut Self, __f: *mut RelationalComparisonClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RelationalComparisonClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_relational_comparison_closure);
        (*this).__policy = __policy::__create::<RelationalComparisonClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RelationalComparisonClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RelationalComparisonClosure>()) as *mut RelationalComparisonClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_equal_closure(this: *mut Self, __f: *mut EqualClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const EqualClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_equal_closure);
        (*this).__policy = __policy::__create::<EqualClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut EqualClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<EqualClosure>()) as *mut EqualClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_global_ic_try_handler_case_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerLoadGlobalICTryHandlerCaseClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerLoadGlobalICTryHandlerCaseClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_global_ic_try_handler_case_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerLoadGlobalICTryHandlerCaseClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerLoadGlobalICTryHandlerCaseClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerLoadGlobalICTryHandlerCaseClosure>())
                    as *mut AccessorAssemblerLoadGlobalICTryHandlerCaseClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_load_ic_field_baseline_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLoadICFieldBaselineClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_load_ic_field_baseline_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLoadICFieldBaselineClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLoadICFieldBaselineClosure>())
                    as *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_load_global_ic_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLoadGlobalICClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLoadGlobalICClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_load_global_ic_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLoadGlobalICClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLoadGlobalICClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLoadGlobalICClosure_2>())
                    as *mut AccessorAssemblerGenerateLoadGlobalICClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_lazy_load_ic_parameters_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerLazyLoadICParametersClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerLazyLoadICParametersClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_lazy_load_ic_parameters_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerLazyLoadICParametersClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerLazyLoadICParametersClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerLazyLoadICParametersClosure_2>())
                    as *mut AccessorAssemblerLazyLoadICParametersClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_bitwise_binary_op_closure(
        this: *mut Self,
        __f: *mut GenerateBitwiseBinaryOpClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateBitwiseBinaryOpClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_bitwise_binary_op_closure);
        (*this).__policy = __policy::__create::<GenerateBitwiseBinaryOpClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateBitwiseBinaryOpClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateBitwiseBinaryOpClosure>()) as *mut GenerateBitwiseBinaryOpClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_binary_op_with_embedded_feedback_without_dispatch_closure(
        this: *mut Self,
        __f: *mut BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_binary_op_with_embedded_feedback_without_dispatch_closure);
        (*this).__policy = __policy::__create::<BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure>())
                    as *mut BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_binary_op_with_feedback_without_dispatch_closure(
        this: *mut Self,
        __f: *mut InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_binary_op_with_feedback_without_dispatch_closure);
        (*this).__policy =
            __policy::__create::<InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure>())
                    as *mut InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_binary_op_smi_with_embedded_feedback_closure(
        this: *mut Self,
        __f: *mut BinaryOpSmiWithEmbeddedFeedbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpSmiWithEmbeddedFeedbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_binary_op_smi_with_embedded_feedback_closure);
        (*this).__policy = __policy::__create::<BinaryOpSmiWithEmbeddedFeedbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BinaryOpSmiWithEmbeddedFeedbackClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpSmiWithEmbeddedFeedbackClosure>())
                    as *mut BinaryOpSmiWithEmbeddedFeedbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_bitwise_binary_op_with_embedded_feedback_closure(
        this: *mut Self,
        __f: *mut BitwiseBinaryOpWithEmbeddedFeedbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BitwiseBinaryOpWithEmbeddedFeedbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_bitwise_binary_op_with_embedded_feedback_closure);
        (*this).__policy = __policy::__create::<BitwiseBinaryOpWithEmbeddedFeedbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BitwiseBinaryOpWithEmbeddedFeedbackClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BitwiseBinaryOpWithEmbeddedFeedbackClosure>())
                    as *mut BitwiseBinaryOpWithEmbeddedFeedbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_bitwise_binary_smi_op_with_embedded_feedback_closure(
        this: *mut Self,
        __f: *mut BitwiseBinarySmiOpWithEmbeddedFeedbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BitwiseBinarySmiOpWithEmbeddedFeedbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_bitwise_binary_smi_op_with_embedded_feedback_closure);
        (*this).__policy = __policy::__create::<BitwiseBinarySmiOpWithEmbeddedFeedbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BitwiseBinarySmiOpWithEmbeddedFeedbackClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BitwiseBinarySmiOpWithEmbeddedFeedbackClosure>())
                    as *mut BitwiseBinarySmiOpWithEmbeddedFeedbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_lda_global_closure(
        this: *mut Self,
        __f: *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InterpreterLoadGlobalAssemblerLdaGlobalClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_lda_global_closure);
        (*this).__policy = __policy::__create::<InterpreterLoadGlobalAssemblerLdaGlobalClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InterpreterLoadGlobalAssemblerLdaGlobalClosure_2>())
                    as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_impl_closure(
        this: *mut Self,
        __f: *mut GetNamedPropertyAssemblerGenerateImplClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetNamedPropertyAssemblerGenerateImplClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_impl_closure);
        (*this).__policy = __policy::__create::<GetNamedPropertyAssemblerGenerateImplClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetNamedPropertyAssemblerGenerateImplClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetNamedPropertyAssemblerGenerateImplClosure_3>())
                    as *mut GetNamedPropertyAssemblerGenerateImplClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_118(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_174(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<TaggedIndex>> {
    #[inline]
    pub unsafe fn __empty_func_94(p1: *const __policy_storage) -> TNode<TaggedIndex> { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_load_global_ic_try_handler_case_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<TaggedIndex> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2;
        __invoke_r::<
            *mut AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2,
            TNode<TaggedIndex>,
            AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_load_ic_field_baseline_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<TaggedIndex> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure_3;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure_3,
            TNode<TaggedIndex>,
            AccessorAssemblerGenerateLoadICFieldBaselineClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_load_global_ic_closure_3(__buf: *const __policy_storage) -> TNode<TaggedIndex> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerGenerateLoadGlobalICClosure;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLoadGlobalICClosure,
            TNode<TaggedIndex>,
            AccessorAssemblerGenerateLoadGlobalICClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_context_trampoline_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<TaggedIndex> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupContextTrampolineClosure_2;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupContextTrampolineClosure_2,
            TNode<TaggedIndex>,
            AccessorAssemblerGenerateLookupContextTrampolineClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_context_baseline_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<TaggedIndex> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupContextBaselineClosure_2;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupContextBaselineClosure_2,
            TNode<TaggedIndex>,
            AccessorAssemblerGenerateLookupContextBaselineClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_global_ic_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<TaggedIndex> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupGlobalICClosure_2;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupGlobalICClosure_2,
            TNode<TaggedIndex>,
            AccessorAssemblerGenerateLookupGlobalICClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_global_ic_trampoline_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<TaggedIndex> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2,
            TNode<TaggedIndex>,
            AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_global_ic_baseline_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<TaggedIndex> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2,
            TNode<TaggedIndex>,
            AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_lazy_load_ic_parameters_closure_3(__buf: *const __policy_storage) -> TNode<TaggedIndex> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerLazyLoadICParametersClosure;
        __invoke_r::<
            *mut AccessorAssemblerLazyLoadICParametersClosure,
            TNode<TaggedIndex>,
            AccessorAssemblerLazyLoadICParametersClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_lda_global_closure_3(__buf: *const __policy_storage) -> TNode<TaggedIndex> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure;
        __invoke_r::<
            *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure,
            TNode<TaggedIndex>,
            InterpreterLoadGlobalAssemblerLdaGlobalClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_impl_closure_3(__buf: *const __policy_storage) -> TNode<TaggedIndex> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetNamedPropertyAssemblerGenerateImplClosure_2;
        __invoke_r::<
            *mut GetNamedPropertyAssemblerGenerateImplClosure_2,
            TNode<TaggedIndex>,
            GetNamedPropertyAssemblerGenerateImplClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn new_111() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_94),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_global_ic_try_handler_case_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_global_ic_try_handler_case_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2>())
                    as *mut AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_load_ic_field_baseline_closure_3(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLoadICFieldBaselineClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_load_ic_field_baseline_closure_3);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLoadICFieldBaselineClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLoadICFieldBaselineClosure_3>())
                    as *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_load_global_ic_closure_3(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLoadGlobalICClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLoadGlobalICClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_load_global_ic_closure_3);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLoadGlobalICClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLoadGlobalICClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLoadGlobalICClosure>())
                    as *mut AccessorAssemblerGenerateLoadGlobalICClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_context_trampoline_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupContextTrampolineClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupContextTrampolineClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_context_trampoline_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupContextTrampolineClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupContextTrampolineClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupContextTrampolineClosure_2>())
                    as *mut AccessorAssemblerGenerateLookupContextTrampolineClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_context_baseline_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupContextBaselineClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupContextBaselineClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_context_baseline_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupContextBaselineClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupContextBaselineClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupContextBaselineClosure_2>())
                    as *mut AccessorAssemblerGenerateLookupContextBaselineClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_global_ic_closure_3(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupGlobalICClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupGlobalICClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_global_ic_closure_3);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupGlobalICClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupGlobalICClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupGlobalICClosure_2>())
                    as *mut AccessorAssemblerGenerateLookupGlobalICClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_global_ic_trampoline_closure_3(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_global_ic_trampoline_closure_3);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2>())
                    as *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_global_ic_baseline_closure_3(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_global_ic_baseline_closure_3);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2>())
                    as *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_lazy_load_ic_parameters_closure_3(
        this: *mut Self,
        __f: *mut AccessorAssemblerLazyLoadICParametersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerLazyLoadICParametersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_lazy_load_ic_parameters_closure_3);
        (*this).__policy = __policy::__create::<AccessorAssemblerLazyLoadICParametersClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerLazyLoadICParametersClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerLazyLoadICParametersClosure>())
                    as *mut AccessorAssemblerLazyLoadICParametersClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_lda_global_closure_3(
        this: *mut Self,
        __f: *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InterpreterLoadGlobalAssemblerLdaGlobalClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_lda_global_closure_3);
        (*this).__policy = __policy::__create::<InterpreterLoadGlobalAssemblerLdaGlobalClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InterpreterLoadGlobalAssemblerLdaGlobalClosure>())
                    as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_impl_closure_3(
        this: *mut Self,
        __f: *mut GetNamedPropertyAssemblerGenerateImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetNamedPropertyAssemblerGenerateImplClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_impl_closure_3);
        (*this).__policy = __policy::__create::<GetNamedPropertyAssemblerGenerateImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetNamedPropertyAssemblerGenerateImplClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetNamedPropertyAssemblerGenerateImplClosure_2>())
                    as *mut GetNamedPropertyAssemblerGenerateImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_124(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_195(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Code>)> {
    #[inline]
    pub unsafe fn __empty_func_code(p1: *const __policy_storage, p2: *mut TNode<Code>) { __throw_bad_function_call_2() }

    pub unsafe fn __call_func_plain_handle_store_ic_proto_handler_closure_code(
        p0: *const __policy_storage,
        p1: *mut TNode<Code>,
    ) {
        Self::__call_func_3::<TNode<Code>, AccessorAssemblerHandleStoreICProtoHandlerClosure, TNode<Code>, ()>(p0, *p1)
    }

    #[inline]
    pub unsafe fn new_129() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_code),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_store_ic_proto_handler_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerHandleStoreICProtoHandlerClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerHandleStoreICProtoHandlerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_handle_store_ic_proto_handler_closure_code);
        (*this).__policy = __policy::__create::<AccessorAssemblerHandleStoreICProtoHandlerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerHandleStoreICProtoHandlerClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerHandleStoreICProtoHandlerClosure>())
                    as *mut AccessorAssemblerHandleStoreICProtoHandlerClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_258(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_110 {
    #[inline]
    pub unsafe fn __empty_func_native_context(
        p1: *const __policy_storage,
        p2: *mut TNode<NativeContext>,
        p3: *mut TNode<JSPromise>,
        p4: *mut TNode<JSReceiver>,
        p5: *mut CodeAssemblerLabel,
    ) {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __call_func_plain_generate_async_from_sync_iterator_prototype_return_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<NativeContext>,
        p2: *mut TNode<JSPromise>,
        p3: *mut TNode<JSReceiver>,
        p4: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_native_context_js_promise::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(
            p0, *p1, *p2, *p3, p4,
        )
    }

    pub unsafe fn __call_func_plain_generate_async_from_sync_iterator_prototype_throw_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<NativeContext>,
        p2: *mut TNode<JSPromise>,
        p3: *mut TNode<JSReceiver>,
        p4: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_native_context_js_promise::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(
            p0, *p1, *p2, *p3, p4,
        )
    }

    #[inline]
    pub unsafe fn new_130() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_native_context),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_prototype_return_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_async_from_sync_iterator_prototype_return_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>())
                    as *mut GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_prototype_throw_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_async_from_sync_iterator_prototype_throw_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>())
                    as *mut GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_264(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> {
    #[inline]
    pub unsafe fn __empty_func_object(p1: *const __policy_storage, p2: *mut TNode<Object>) {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_from_iterable_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
    ) {
        Self::__call_func_move::<FillFixedArrayFromIterableClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_string_list_from_iterable_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
    ) {
        Self::__call_func_3::<TNode<Object>, StringListFromIterableClosure, TNode<Object>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_string_prototype_replace_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
    ) {
        Self::__call_func_3::<
            TNode<Object>,
            StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2,
            TNode<Object>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_string_prototype_match_all_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
    ) {
        Self::__call_func_3::<
            TNode<Object>,
            StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2,
            TNode<Object>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_string_prototype_split_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
    ) {
        Self::__call_func_3::<
            TNode<Object>,
            StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3,
            TNode<Object>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_exit_point_closure(p0: *const __policy_storage, p1: *mut TNode<Object>) {
        Self::__call_func_3::<TNode<Object>, ExitPointClosure, TNode<Object>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_store_property_closure(p0: *const __policy_storage, p1: *mut TNode<Object>) {
        Self::__call_func_move::<StorePropertyClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_lda_global_closure(p0: *const __policy_storage, p1: *mut TNode<Object>) {
        Self::__call_func_move::<InterpreterLoadGlobalAssemblerLdaGlobalClosure_4>(p0, *p1)
    }

    #[inline]
    pub unsafe fn new_131() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_object),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_from_iterable_closure(
        this: *mut Self,
        __f: *mut FillFixedArrayFromIterableClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FillFixedArrayFromIterableClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fill_fixed_array_from_iterable_closure);
        (*this).__policy = __policy::__create::<FillFixedArrayFromIterableClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FillFixedArrayFromIterableClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FillFixedArrayFromIterableClosure>())
                    as *mut FillFixedArrayFromIterableClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_string_list_from_iterable_closure(
        this: *mut Self,
        __f: *mut StringListFromIterableClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringListFromIterableClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_string_list_from_iterable_closure);
        (*this).__policy = __policy::__create::<StringListFromIterableClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StringListFromIterableClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringListFromIterableClosure>()) as *mut StringListFromIterableClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_replace_impl_closure_2(
        this: *mut Self,
        __f: *mut StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_string_prototype_replace_impl_closure);
        (*this).__policy =
            __policy::__create::<StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2>())
                    as *mut StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_match_all_impl_closure_2(
        this: *mut Self,
        __f: *mut StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_string_prototype_match_all_impl_closure);
        (*this).__policy =
            __policy::__create::<StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2>(),
                ) as *mut StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_split_impl_closure_4(
        this: *mut Self,
        __f: *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_string_prototype_split_impl_closure);
        (*this).__policy =
            __policy::__create::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3>())
                    as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_exit_point_closure(this: *mut Self, __f: *mut ExitPointClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ExitPointClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_exit_point_closure);
        (*this).__policy = __policy::__create::<ExitPointClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ExitPointClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ExitPointClosure>()) as *mut ExitPointClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_store_property_closure(this: *mut Self, __f: *mut StorePropertyClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StorePropertyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_store_property_closure);
        (*this).__policy = __policy::__create::<StorePropertyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StorePropertyClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<StorePropertyClosure>()) as *mut StorePropertyClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_lda_global_closure_4(
        this: *mut Self,
        __f: *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InterpreterLoadGlobalAssemblerLdaGlobalClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_lda_global_closure);
        (*this).__policy = __policy::__create::<InterpreterLoadGlobalAssemblerLdaGlobalClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_4, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InterpreterLoadGlobalAssemblerLdaGlobalClosure_4>())
                    as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_157(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<OrderedHashMap>> {
    #[inline]
    pub unsafe fn __call_func_table_set_closure(__buf: *const __policy_storage) -> TNode<OrderedHashMap> {
        let func = *(*__buf).__large() as *mut CollectionsBuiltinsAssemblerTableSetClosure;
        __invoke_r::<
            *mut CollectionsBuiltinsAssemblerTableSetClosure,
            TNode<OrderedHashMap>,
            CollectionsBuiltinsAssemblerTableSetClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_map_prototype_get_or_insert_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<OrderedHashMap> {
        let func =
            *(*__buf).__large() as *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure;
        __invoke_r::<
            *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure,
            TNode<OrderedHashMap>,
            MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_add_value_to_keyed_group_closure(
        __buf: *const __policy_storage,
    ) -> TNode<OrderedHashMap> {
        let func = *(*__buf).__large() as *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure;
        __invoke_r::<
            *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure,
            TNode<OrderedHashMap>,
            CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_table_set_closure(
        this: *mut Self,
        __f: *mut CollectionsBuiltinsAssemblerTableSetClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CollectionsBuiltinsAssemblerTableSetClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_table_set_closure);
        (*this).__policy = __policy::__create::<CollectionsBuiltinsAssemblerTableSetClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CollectionsBuiltinsAssemblerTableSetClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CollectionsBuiltinsAssemblerTableSetClosure>())
                    as *mut CollectionsBuiltinsAssemblerTableSetClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_map_prototype_get_or_insert_impl_closure(
        this: *mut Self,
        __f: *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_map_prototype_get_or_insert_impl_closure);
        (*this).__policy =
            __policy::__create::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure>())
                    as *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_value_to_keyed_group_closure(
        this: *mut Self,
        __f: *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_add_value_to_keyed_group_closure);
        (*this).__policy = __policy::__create::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure>())
                    as *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_25(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<OrderedHashSet>> {
    #[inline]
    pub unsafe fn __call_func_generate_set_prototype_add_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<OrderedHashSet> {
        let func = *(*__buf).__large() as *mut SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure;
        __invoke_r::<
            *mut SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure,
            TNode<OrderedHashSet>,
            SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_add_to_set_table_closure(__buf: *const __policy_storage) -> TNode<OrderedHashSet> {
        let func = *(*__buf).__large() as *mut CollectionsBuiltinsAssemblerAddToSetTableClosure;
        __invoke_r::<
            *mut CollectionsBuiltinsAssemblerAddToSetTableClosure,
            TNode<OrderedHashSet>,
            CollectionsBuiltinsAssemblerAddToSetTableClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_generate_set_prototype_add_impl_closure(
        this: *mut Self,
        __f: *mut SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_set_prototype_add_impl_closure);
        (*this).__policy = __policy::__create::<SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure>())
                    as *mut SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_to_set_table_closure(
        this: *mut Self,
        __f: *mut CollectionsBuiltinsAssemblerAddToSetTableClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CollectionsBuiltinsAssemblerAddToSetTableClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_add_to_set_table_closure);
        (*this).__policy = __policy::__create::<CollectionsBuiltinsAssemblerAddToSetTableClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CollectionsBuiltinsAssemblerAddToSetTableClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CollectionsBuiltinsAssemblerAddToSetTableClosure>())
                    as *mut CollectionsBuiltinsAssemblerAddToSetTableClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_26(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_10 {
    pub unsafe fn __call_func_plain_await_with_reusable_closures_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<NativeContext>,
    ) -> pair<TNode<JSFunction>, TNode<JSFunction>> {
        Self::__call_func::<TNode<NativeContext>, AwaitWithReusableClosuresClosure, TNode<NativeContext>, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_await_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<NativeContext>,
    ) -> pair<TNode<JSFunction>, TNode<JSFunction>> {
        Self::__call_func_native_context::<AwaitClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_async_generator_return_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<NativeContext>,
    ) -> pair<TNode<JSFunction>, TNode<JSFunction>> {
        Self::__call_func_native_context::<GenerateAsyncGeneratorReturnImplClosure>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_await_with_reusable_closures_closure(
        this: *mut Self,
        __f: *mut AwaitWithReusableClosuresClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AwaitWithReusableClosuresClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_await_with_reusable_closures_closure);
        (*this).__policy = __policy::__create::<AwaitWithReusableClosuresClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AwaitWithReusableClosuresClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AwaitWithReusableClosuresClosure>())
                    as *mut AwaitWithReusableClosuresClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_await_closure(this: *mut Self, __f: *mut AwaitClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AwaitClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_await_closure);
        (*this).__policy = __policy::__create::<AwaitClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AwaitClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<AwaitClosure>()) as *mut AwaitClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_generator_return_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAsyncGeneratorReturnImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAsyncGeneratorReturnImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_async_generator_return_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAsyncGeneratorReturnImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateAsyncGeneratorReturnImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAsyncGeneratorReturnImplClosure>())
                    as *mut GenerateAsyncGeneratorReturnImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_45(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>> {
    #[inline]
    pub unsafe fn __call_func_generate_set_prototype_delete_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateSetPrototypeDeleteImplClosure;
        __invoke_r::<
            *mut GenerateSetPrototypeDeleteImplClosure,
            TNode<BoolT>,
            GenerateSetPrototypeDeleteImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_weak_map_prototype_delete_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateWeakMapPrototypeDeleteImplClosure;
        __invoke_r::<
            *mut GenerateWeakMapPrototypeDeleteImplClosure,
            TNode<BoolT>,
            GenerateWeakMapPrototypeDeleteImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_weak_set_prototype_delete_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateWeakSetPrototypeDeleteImplClosure;
        __invoke_r::<
            *mut GenerateWeakSetPrototypeDeleteImplClosure,
            TNode<BoolT>,
            GenerateWeakSetPrototypeDeleteImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_iterate_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut IteratorBuiltinsAssemblerIterateClosure;
        __invoke_r::<
            *mut IteratorBuiltinsAssemblerIterateClosure,
            TNode<BoolT>,
            IteratorBuiltinsAssemblerIterateClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_tagged_doesnt_have_instance_type_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_tagged_doesnt_have_instance_type_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<BoolT> {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure;
        __invoke_r::<
            *mut CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure,
            TNode<BoolT>,
            CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_zero_or_context_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsZeroOrContextClosure;
        __invoke_r::<
            *mut CodeStubAssemblerIsZeroOrContextClosure,
            TNode<BoolT>,
            CodeStubAssemblerIsZeroOrContextClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_zero_or_context_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsZeroOrContextClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerIsZeroOrContextClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerIsZeroOrContextClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_tagged_is_callable_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerTaggedIsCallableClosure;
        __invoke_r::<
            *mut CodeStubAssemblerTaggedIsCallableClosure,
            TNode<BoolT>,
            CodeStubAssemblerTaggedIsCallableClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_tagged_is_callable_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerTaggedIsCallableClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerTaggedIsCallableClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerTaggedIsCallableClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_tagged_is_code_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerTaggedIsCodeClosure;
        __invoke_r::<
            *mut CodeStubAssemblerTaggedIsCodeClosure,
            TNode<BoolT>,
            CodeStubAssemblerTaggedIsCodeClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_tagged_is_code_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerTaggedIsCodeClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerTaggedIsCodeClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerTaggedIsCodeClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_not_any_hole_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsNotAnyHoleClosure;
        __invoke_r::<
            *mut CodeStubAssemblerIsNotAnyHoleClosure,
            TNode<BoolT>,
            CodeStubAssemblerIsNotAnyHoleClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_not_any_hole_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsNotAnyHoleClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerIsNotAnyHoleClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerIsNotAnyHoleClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_unique_name_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsUniqueNameClosure;
        __invoke_r::<
            *mut CodeStubAssemblerIsUniqueNameClosure,
            TNode<BoolT>,
            CodeStubAssemblerIsUniqueNameClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_unique_name_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsUniqueNameClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerIsUniqueNameClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerIsUniqueNameClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_unique_name_no_index_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsUniqueNameNoIndexClosure;
        __invoke_r::<
            *mut CodeStubAssemblerIsUniqueNameNoIndexClosure,
            TNode<BoolT>,
            CodeStubAssemblerIsUniqueNameNoIndexClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_unique_name_no_index_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsUniqueNameNoIndexClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerIsUniqueNameNoIndexClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerIsUniqueNameNoIndexClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_unique_name_no_cached_index_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerIsUniqueNameNoCachedIndexClosure;
        __invoke_r::<
            *mut CodeStubAssemblerIsUniqueNameNoCachedIndexClosure,
            TNode<BoolT>,
            CodeStubAssemblerIsUniqueNameNoCachedIndexClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_unique_name_no_cached_index_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerIsUniqueNameNoCachedIndexClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerIsUniqueNameNoCachedIndexClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerIsUniqueNameNoCachedIndexClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_numeric_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsNumericClosure;
        __invoke_r::<*mut CodeStubAssemblerIsNumericClosure, TNode<BoolT>, CodeStubAssemblerIsNumericClosure, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_is_numeric_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsNumericClosure_2;
        __invoke_r::<*mut CodeStubAssemblerIsNumericClosure_2, TNode<BoolT>, CodeStubAssemblerIsNumericClosure_2, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_is_number_positive_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsNumberPositiveClosure;
        __invoke_r::<
            *mut CodeStubAssemblerIsNumberPositiveClosure,
            TNode<BoolT>,
            CodeStubAssemblerIsNumberPositiveClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_number_positive_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsNumberPositiveClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerIsNumberPositiveClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerIsNumberPositiveClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_number_non_negative_safe_integer_closure(
        __buf: *const __policy_storage,
    ) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure;
        __invoke_r::<
            *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure,
            TNode<BoolT>,
            CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_number_non_negative_safe_integer_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_number_non_negative_safe_integer_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_3;
        __invoke_r::<
            *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_3,
            TNode<BoolT>,
            CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_number_non_negative_safe_integer_closure_4(
        __buf: *const __policy_storage,
    ) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_4;
        __invoke_r::<
            *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_4,
            TNode<BoolT>,
            CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_safe_integer_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsSafeIntegerClosure;
        __invoke_r::<
            *mut CodeStubAssemblerIsSafeIntegerClosure,
            TNode<BoolT>,
            CodeStubAssemblerIsSafeIntegerClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_safe_integer_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsSafeIntegerClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerIsSafeIntegerClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerIsSafeIntegerClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_safe_integer_closure_3(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsSafeIntegerClosure_3;
        __invoke_r::<
            *mut CodeStubAssemblerIsSafeIntegerClosure_3,
            TNode<BoolT>,
            CodeStubAssemblerIsSafeIntegerClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_safe_integer_closure_4(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsSafeIntegerClosure_4;
        __invoke_r::<
            *mut CodeStubAssemblerIsSafeIntegerClosure_4,
            TNode<BoolT>,
            CodeStubAssemblerIsSafeIntegerClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_safe_integer_closure_5(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsSafeIntegerClosure_5;
        __invoke_r::<
            *mut CodeStubAssemblerIsSafeIntegerClosure_5,
            TNode<BoolT>,
            CodeStubAssemblerIsSafeIntegerClosure_5,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_safe_integer_closure_6(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsSafeIntegerClosure_6;
        __invoke_r::<
            *mut CodeStubAssemblerIsSafeIntegerClosure_6,
            TNode<BoolT>,
            CodeStubAssemblerIsSafeIntegerClosure_6,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_integer_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsIntegerClosure;
        __invoke_r::<*mut CodeStubAssemblerIsIntegerClosure, TNode<BoolT>, CodeStubAssemblerIsIntegerClosure, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_is_integer_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsIntegerClosure_2;
        __invoke_r::<*mut CodeStubAssemblerIsIntegerClosure_2, TNode<BoolT>, CodeStubAssemblerIsIntegerClosure_2, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_is_integer_closure_3(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsIntegerClosure_3;
        __invoke_r::<*mut CodeStubAssemblerIsIntegerClosure_3, TNode<BoolT>, CodeStubAssemblerIsIntegerClosure_3, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_is_integer_closure_4(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsIntegerClosure_4;
        __invoke_r::<*mut CodeStubAssemblerIsIntegerClosure_4, TNode<BoolT>, CodeStubAssemblerIsIntegerClosure_4, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_is_heap_number_uint32_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsHeapNumberUint32Closure;
        __invoke_r::<
            *mut CodeStubAssemblerIsHeapNumberUint32Closure,
            TNode<BoolT>,
            CodeStubAssemblerIsHeapNumberUint32Closure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_heap_number_uint32_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsHeapNumberUint32Closure_2;
        __invoke_r::<
            *mut CodeStubAssemblerIsHeapNumberUint32Closure_2,
            TNode<BoolT>,
            CodeStubAssemblerIsHeapNumberUint32Closure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_number_array_index_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsNumberArrayIndexClosure;
        __invoke_r::<
            *mut CodeStubAssemblerIsNumberArrayIndexClosure,
            TNode<BoolT>,
            CodeStubAssemblerIsNumberArrayIndexClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_number_array_index_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerIsNumberArrayIndexClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerIsNumberArrayIndexClosure_2,
            TNode<BoolT>,
            CodeStubAssemblerIsNumberArrayIndexClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_with_feedback_closure(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BinaryOpAssemblerGenerateAddWithFeedbackClosure;
        __invoke_r::<
            *mut BinaryOpAssemblerGenerateAddWithFeedbackClosure,
            TNode<BoolT>,
            BinaryOpAssemblerGenerateAddWithFeedbackClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_with_feedback_closure_2(__buf: *const __policy_storage) -> TNode<BoolT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BinaryOpAssemblerGenerateAddWithFeedbackClosure_2;
        __invoke_r::<
            *mut BinaryOpAssemblerGenerateAddWithFeedbackClosure_2,
            TNode<BoolT>,
            BinaryOpAssemblerGenerateAddWithFeedbackClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_generate_set_prototype_delete_impl_closure(
        this: *mut Self,
        __f: *mut GenerateSetPrototypeDeleteImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateSetPrototypeDeleteImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_set_prototype_delete_impl_closure);
        (*this).__policy = __policy::__create::<GenerateSetPrototypeDeleteImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateSetPrototypeDeleteImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateSetPrototypeDeleteImplClosure>())
                    as *mut GenerateSetPrototypeDeleteImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_weak_map_prototype_delete_impl_closure(
        this: *mut Self,
        __f: *mut GenerateWeakMapPrototypeDeleteImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateWeakMapPrototypeDeleteImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_weak_map_prototype_delete_impl_closure);
        (*this).__policy = __policy::__create::<GenerateWeakMapPrototypeDeleteImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateWeakMapPrototypeDeleteImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateWeakMapPrototypeDeleteImplClosure>())
                    as *mut GenerateWeakMapPrototypeDeleteImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_weak_set_prototype_delete_impl_closure(
        this: *mut Self,
        __f: *mut GenerateWeakSetPrototypeDeleteImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateWeakSetPrototypeDeleteImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_weak_set_prototype_delete_impl_closure);
        (*this).__policy = __policy::__create::<GenerateWeakSetPrototypeDeleteImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateWeakSetPrototypeDeleteImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateWeakSetPrototypeDeleteImplClosure>())
                    as *mut GenerateWeakSetPrototypeDeleteImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_iterate_closure(this: *mut Self, __f: *mut IteratorBuiltinsAssemblerIterateClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratorBuiltinsAssemblerIterateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_iterate_closure);
        (*this).__policy = __policy::__create::<IteratorBuiltinsAssemblerIterateClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut IteratorBuiltinsAssemblerIterateClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratorBuiltinsAssemblerIterateClosure>())
                    as *mut IteratorBuiltinsAssemblerIterateClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_tagged_doesnt_have_instance_type_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_tagged_doesnt_have_instance_type_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2>())
                    as *mut CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_tagged_doesnt_have_instance_type_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_tagged_doesnt_have_instance_type_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure>())
                    as *mut CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_zero_or_context_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsZeroOrContextClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsZeroOrContextClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_zero_or_context_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsZeroOrContextClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsZeroOrContextClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsZeroOrContextClosure>())
                    as *mut CodeStubAssemblerIsZeroOrContextClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_zero_or_context_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsZeroOrContextClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsZeroOrContextClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_zero_or_context_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsZeroOrContextClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsZeroOrContextClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsZeroOrContextClosure_2>())
                    as *mut CodeStubAssemblerIsZeroOrContextClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_tagged_is_callable_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTaggedIsCallableClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTaggedIsCallableClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_tagged_is_callable_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTaggedIsCallableClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTaggedIsCallableClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTaggedIsCallableClosure>())
                    as *mut CodeStubAssemblerTaggedIsCallableClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_tagged_is_callable_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTaggedIsCallableClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTaggedIsCallableClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_tagged_is_callable_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTaggedIsCallableClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTaggedIsCallableClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTaggedIsCallableClosure_2>())
                    as *mut CodeStubAssemblerTaggedIsCallableClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_tagged_is_code_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTaggedIsCodeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTaggedIsCodeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_tagged_is_code_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTaggedIsCodeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTaggedIsCodeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTaggedIsCodeClosure>())
                    as *mut CodeStubAssemblerTaggedIsCodeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_tagged_is_code_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTaggedIsCodeClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTaggedIsCodeClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_tagged_is_code_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTaggedIsCodeClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTaggedIsCodeClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTaggedIsCodeClosure_2>())
                    as *mut CodeStubAssemblerTaggedIsCodeClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_not_any_hole_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsNotAnyHoleClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNotAnyHoleClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_not_any_hole_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNotAnyHoleClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNotAnyHoleClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNotAnyHoleClosure>())
                    as *mut CodeStubAssemblerIsNotAnyHoleClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_not_any_hole_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsNotAnyHoleClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNotAnyHoleClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_not_any_hole_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNotAnyHoleClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNotAnyHoleClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNotAnyHoleClosure_2>())
                    as *mut CodeStubAssemblerIsNotAnyHoleClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_unique_name_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsUniqueNameClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsUniqueNameClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_unique_name_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsUniqueNameClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsUniqueNameClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsUniqueNameClosure>())
                    as *mut CodeStubAssemblerIsUniqueNameClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_unique_name_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsUniqueNameClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsUniqueNameClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_unique_name_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsUniqueNameClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsUniqueNameClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsUniqueNameClosure_2>())
                    as *mut CodeStubAssemblerIsUniqueNameClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_unique_name_no_index_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsUniqueNameNoIndexClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsUniqueNameNoIndexClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_unique_name_no_index_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsUniqueNameNoIndexClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsUniqueNameNoIndexClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsUniqueNameNoIndexClosure>())
                    as *mut CodeStubAssemblerIsUniqueNameNoIndexClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_unique_name_no_index_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsUniqueNameNoIndexClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsUniqueNameNoIndexClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_unique_name_no_index_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsUniqueNameNoIndexClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsUniqueNameNoIndexClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsUniqueNameNoIndexClosure_2>())
                    as *mut CodeStubAssemblerIsUniqueNameNoIndexClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_unique_name_no_cached_index_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsUniqueNameNoCachedIndexClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsUniqueNameNoCachedIndexClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_unique_name_no_cached_index_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsUniqueNameNoCachedIndexClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsUniqueNameNoCachedIndexClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsUniqueNameNoCachedIndexClosure>())
                    as *mut CodeStubAssemblerIsUniqueNameNoCachedIndexClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_unique_name_no_cached_index_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsUniqueNameNoCachedIndexClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsUniqueNameNoCachedIndexClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_unique_name_no_cached_index_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsUniqueNameNoCachedIndexClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsUniqueNameNoCachedIndexClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsUniqueNameNoCachedIndexClosure_2>())
                    as *mut CodeStubAssemblerIsUniqueNameNoCachedIndexClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_numeric_closure(this: *mut Self, __f: *mut CodeStubAssemblerIsNumericClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNumericClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_numeric_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNumericClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNumericClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNumericClosure>())
                    as *mut CodeStubAssemblerIsNumericClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_numeric_closure_2(this: *mut Self, __f: *mut CodeStubAssemblerIsNumericClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNumericClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_numeric_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNumericClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNumericClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNumericClosure_2>())
                    as *mut CodeStubAssemblerIsNumericClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_number_positive_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsNumberPositiveClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNumberPositiveClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_number_positive_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNumberPositiveClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNumberPositiveClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNumberPositiveClosure>())
                    as *mut CodeStubAssemblerIsNumberPositiveClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_number_positive_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsNumberPositiveClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNumberPositiveClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_number_positive_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNumberPositiveClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNumberPositiveClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNumberPositiveClosure_2>())
                    as *mut CodeStubAssemblerIsNumberPositiveClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_number_non_negative_safe_integer_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_number_non_negative_safe_integer_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure>())
                    as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_number_non_negative_safe_integer_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_number_non_negative_safe_integer_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_2>())
                    as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_number_non_negative_safe_integer_closure_3(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_number_non_negative_safe_integer_closure_3);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_3>())
                    as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_number_non_negative_safe_integer_closure_4(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_number_non_negative_safe_integer_closure_4);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_4>())
                    as *mut CodeStubAssemblerIsNumberNonNegativeSafeIntegerClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_safe_integer_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsSafeIntegerClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsSafeIntegerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_safe_integer_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsSafeIntegerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsSafeIntegerClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsSafeIntegerClosure>())
                    as *mut CodeStubAssemblerIsSafeIntegerClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_safe_integer_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsSafeIntegerClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsSafeIntegerClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_safe_integer_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsSafeIntegerClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsSafeIntegerClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsSafeIntegerClosure_2>())
                    as *mut CodeStubAssemblerIsSafeIntegerClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_safe_integer_closure_3(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsSafeIntegerClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsSafeIntegerClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_safe_integer_closure_3);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsSafeIntegerClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsSafeIntegerClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsSafeIntegerClosure_3>())
                    as *mut CodeStubAssemblerIsSafeIntegerClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_safe_integer_closure_4(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsSafeIntegerClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsSafeIntegerClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_safe_integer_closure_4);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsSafeIntegerClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsSafeIntegerClosure_4, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsSafeIntegerClosure_4>())
                    as *mut CodeStubAssemblerIsSafeIntegerClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_safe_integer_closure_5(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsSafeIntegerClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsSafeIntegerClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_safe_integer_closure_5);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsSafeIntegerClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsSafeIntegerClosure_5, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsSafeIntegerClosure_5>())
                    as *mut CodeStubAssemblerIsSafeIntegerClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_safe_integer_closure_6(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsSafeIntegerClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsSafeIntegerClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_safe_integer_closure_6);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsSafeIntegerClosure_6>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsSafeIntegerClosure_6, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsSafeIntegerClosure_6>())
                    as *mut CodeStubAssemblerIsSafeIntegerClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_integer_closure(this: *mut Self, __f: *mut CodeStubAssemblerIsIntegerClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsIntegerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_integer_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsIntegerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsIntegerClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsIntegerClosure>())
                    as *mut CodeStubAssemblerIsIntegerClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_integer_closure_2(this: *mut Self, __f: *mut CodeStubAssemblerIsIntegerClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsIntegerClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_integer_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsIntegerClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsIntegerClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsIntegerClosure_2>())
                    as *mut CodeStubAssemblerIsIntegerClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_integer_closure_3(this: *mut Self, __f: *mut CodeStubAssemblerIsIntegerClosure_3) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsIntegerClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_integer_closure_3);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsIntegerClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsIntegerClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsIntegerClosure_3>())
                    as *mut CodeStubAssemblerIsIntegerClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_integer_closure_4(this: *mut Self, __f: *mut CodeStubAssemblerIsIntegerClosure_4) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsIntegerClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_integer_closure_4);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsIntegerClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsIntegerClosure_4, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsIntegerClosure_4>())
                    as *mut CodeStubAssemblerIsIntegerClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_heap_number_uint32_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsHeapNumberUint32Closure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsHeapNumberUint32Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_heap_number_uint32_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsHeapNumberUint32Closure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsHeapNumberUint32Closure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsHeapNumberUint32Closure>())
                    as *mut CodeStubAssemblerIsHeapNumberUint32Closure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_heap_number_uint32_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsHeapNumberUint32Closure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsHeapNumberUint32Closure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_heap_number_uint32_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsHeapNumberUint32Closure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsHeapNumberUint32Closure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsHeapNumberUint32Closure_2>())
                    as *mut CodeStubAssemblerIsHeapNumberUint32Closure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_number_array_index_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsNumberArrayIndexClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNumberArrayIndexClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_number_array_index_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNumberArrayIndexClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNumberArrayIndexClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNumberArrayIndexClosure>())
                    as *mut CodeStubAssemblerIsNumberArrayIndexClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_number_array_index_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsNumberArrayIndexClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsNumberArrayIndexClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_number_array_index_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsNumberArrayIndexClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsNumberArrayIndexClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsNumberArrayIndexClosure_2>())
                    as *mut CodeStubAssemblerIsNumberArrayIndexClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_with_feedback_closure(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateAddWithFeedbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateAddWithFeedbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_add_with_feedback_closure);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateAddWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateAddWithFeedbackClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateAddWithFeedbackClosure>())
                    as *mut BinaryOpAssemblerGenerateAddWithFeedbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_with_feedback_closure_2(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateAddWithFeedbackClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateAddWithFeedbackClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_add_with_feedback_closure_2);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateAddWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateAddWithFeedbackClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateAddWithFeedbackClosure_2>())
                    as *mut BinaryOpAssemblerGenerateAddWithFeedbackClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_115(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_170(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_84 {
    pub unsafe fn __call_func_plain_generate_strict_equal_symbol_baseline_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
    ) -> TNode<BoolT> {
        Self::__call_func::<TNode<HeapObject>, GenerateStrictEqualSymbolBaselineImplClosure, TNode<HeapObject>, 0>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_generate_strict_equal_receiver_baseline_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
    ) -> TNode<BoolT> {
        Self::__call_func::<TNode<HeapObject>, GenerateStrictEqualReceiverBaselineImplClosure, TNode<HeapObject>, 0>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_generate_strict_equal_internalized_string_baseline_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
    ) -> TNode<BoolT> {
        Self::__call_func::<
            TNode<HeapObject>,
            GenerateStrictEqualInternalizedStringBaselineImplClosure,
            TNode<HeapObject>,
            0,
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_equal_receiver_baseline_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
    ) -> TNode<BoolT> {
        Self::__call_func::<TNode<HeapObject>, GenerateEqualReceiverBaselineImplClosure, TNode<HeapObject>, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_equal_internalized_string_baseline_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
    ) -> TNode<BoolT> {
        Self::__call_func::<TNode<HeapObject>, GenerateEqualInternalizedStringBaselineImplClosure, TNode<HeapObject>, 0>(
            p0, *p1,
        )
    }

    #[inline]
    pub unsafe fn construct_from_generate_strict_equal_symbol_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateStrictEqualSymbolBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateStrictEqualSymbolBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_strict_equal_symbol_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateStrictEqualSymbolBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateStrictEqualSymbolBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateStrictEqualSymbolBaselineImplClosure>())
                    as *mut GenerateStrictEqualSymbolBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_strict_equal_receiver_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateStrictEqualReceiverBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateStrictEqualReceiverBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_strict_equal_receiver_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateStrictEqualReceiverBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateStrictEqualReceiverBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateStrictEqualReceiverBaselineImplClosure>())
                    as *mut GenerateStrictEqualReceiverBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_strict_equal_internalized_string_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateStrictEqualInternalizedStringBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateStrictEqualInternalizedStringBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_strict_equal_internalized_string_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateStrictEqualInternalizedStringBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateStrictEqualInternalizedStringBaselineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateStrictEqualInternalizedStringBaselineImplClosure>())
                    as *mut GenerateStrictEqualInternalizedStringBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_equal_receiver_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateEqualReceiverBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateEqualReceiverBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_equal_receiver_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateEqualReceiverBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateEqualReceiverBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateEqualReceiverBaselineImplClosure>())
                    as *mut GenerateEqualReceiverBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_equal_internalized_string_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateEqualInternalizedStringBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateEqualInternalizedStringBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_equal_internalized_string_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateEqualInternalizedStringBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateEqualInternalizedStringBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateEqualInternalizedStringBaselineImplClosure>())
                    as *mut GenerateEqualInternalizedStringBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_171(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> {
    #[inline]
    pub unsafe fn __call_func_select_constant_closure(__buf: *const __policy_storage) -> TNode<Boolean> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure<Boolean>;
        __invoke_r::<*mut SelectConstantClosure<Boolean>, TNode<Boolean>, SelectConstantClosure<Boolean>, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_2(__buf: *const __policy_storage) -> TNode<Boolean> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure_2<Boolean>;
        __invoke_r::<*mut SelectConstantClosure_2<Boolean>, TNode<Boolean>, SelectConstantClosure_2<Boolean>, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure(this: *mut Self, __f: *mut SelectConstantClosure<Boolean>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure<Boolean>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure);
        (*this).__policy = __policy::__create::<SelectConstantClosure<Boolean>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure<Boolean>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<Boolean>>()) as *mut SelectConstantClosure<Boolean>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_2(
        this: *mut Self,
        __f: *mut SelectConstantClosure_2<Boolean>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure_2<Boolean>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_2);
        (*this).__policy = __policy::__create::<SelectConstantClosure_2<Boolean>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure_2<Boolean>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<Boolean>>())
                    as *mut SelectConstantClosure_2<Boolean>,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<FeedbackVector>> {
    #[inline]
    pub unsafe fn __call_func_generate_lookup_global_ic_closure(
        __buf: *const __policy_storage,
    ) -> TNode<FeedbackVector> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupGlobalICClosure_3;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupGlobalICClosure_3,
            TNode<FeedbackVector>,
            AccessorAssemblerGenerateLookupGlobalICClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_global_ic_trampoline_closure(
        __buf: *const __policy_storage,
    ) -> TNode<FeedbackVector> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3,
            TNode<FeedbackVector>,
            AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_global_ic_baseline_closure(
        __buf: *const __policy_storage,
    ) -> TNode<FeedbackVector> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3,
            TNode<FeedbackVector>,
            AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_global_ic_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupGlobalICClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupGlobalICClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_global_ic_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupGlobalICClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupGlobalICClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupGlobalICClosure_3>())
                    as *mut AccessorAssemblerGenerateLookupGlobalICClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_global_ic_trampoline_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_global_ic_trampoline_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3>())
                    as *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_global_ic_baseline_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_global_ic_baseline_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3>())
                    as *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_175(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Float64T>> {
    #[inline]
    pub unsafe fn __call_func_try_tagged_to_float64_closure(__buf: *const __policy_storage) -> TNode<Float64T> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerTryTaggedToFloat64Closure_2;
        __invoke_r::<
            *mut CodeStubAssemblerTryTaggedToFloat64Closure_2,
            TNode<Float64T>,
            CodeStubAssemblerTryTaggedToFloat64Closure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_try_tagged_to_float64_closure_2(__buf: *const __policy_storage) -> TNode<Float64T> {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerTryTaggedToFloat64Closure;
        __invoke_r::<
            *mut CodeStubAssemblerTryTaggedToFloat64Closure,
            TNode<Float64T>,
            CodeStubAssemblerTryTaggedToFloat64Closure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_change_tagged_to_float64_closure(__buf: *const __policy_storage) -> TNode<Float64T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerChangeTaggedToFloat64Closure_2;
        __invoke_r::<
            *mut CodeStubAssemblerChangeTaggedToFloat64Closure_2,
            TNode<Float64T>,
            CodeStubAssemblerChangeTaggedToFloat64Closure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_change_tagged_to_float64_closure_2(__buf: *const __policy_storage) -> TNode<Float64T> {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerChangeTaggedToFloat64Closure;
        __invoke_r::<
            *mut CodeStubAssemblerChangeTaggedToFloat64Closure,
            TNode<Float64T>,
            CodeStubAssemblerChangeTaggedToFloat64Closure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_try_tagged_to_float64_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTryTaggedToFloat64Closure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTryTaggedToFloat64Closure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_try_tagged_to_float64_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTryTaggedToFloat64Closure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTryTaggedToFloat64Closure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTryTaggedToFloat64Closure_2>())
                    as *mut CodeStubAssemblerTryTaggedToFloat64Closure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_tagged_to_float64_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTryTaggedToFloat64Closure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTryTaggedToFloat64Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_try_tagged_to_float64_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTryTaggedToFloat64Closure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTryTaggedToFloat64Closure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTryTaggedToFloat64Closure>())
                    as *mut CodeStubAssemblerTryTaggedToFloat64Closure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_change_tagged_to_float64_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerChangeTaggedToFloat64Closure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerChangeTaggedToFloat64Closure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_change_tagged_to_float64_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerChangeTaggedToFloat64Closure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerChangeTaggedToFloat64Closure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerChangeTaggedToFloat64Closure_2>())
                    as *mut CodeStubAssemblerChangeTaggedToFloat64Closure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_change_tagged_to_float64_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerChangeTaggedToFloat64Closure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerChangeTaggedToFloat64Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_change_tagged_to_float64_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerChangeTaggedToFloat64Closure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerChangeTaggedToFloat64Closure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerChangeTaggedToFloat64Closure>())
                    as *mut CodeStubAssemblerChangeTaggedToFloat64Closure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_176(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_86 {
    pub unsafe fn __call_func_plain_negate_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func::<TNode<Float64T>, UnaryOpAssemblerImplNegateClosure_2, TNode<Float64T>, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_increment_or_decrement_closure_float64_t_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func::<
            TNode<Float64T>,
            UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>,
            TNode<Float64T>,
            { ADD_VALUE_INCREMENT },
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_increment_or_decrement_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func::<
            TNode<Float64T>,
            UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>,
            TNode<Float64T>,
            { ADD_VALUE_DECREMENT },
        >(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_negate_closure(this: *mut Self, __f: *mut UnaryOpAssemblerImplNegateClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const UnaryOpAssemblerImplNegateClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_negate_closure_float64_t);
        (*this).__policy = __policy::__create::<UnaryOpAssemblerImplNegateClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UnaryOpAssemblerImplNegateClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UnaryOpAssemblerImplNegateClosure_2>())
                    as *mut UnaryOpAssemblerImplNegateClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure(
        this: *mut Self,
        __f: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_increment_or_decrement_closure_float64_t_2);
        (*this).__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>,
                >())
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure_2(
        this: *mut Self,
        __f: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_increment_or_decrement_closure_float64_t);
        (*this).__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>,
                >())
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_177(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_87 {
    pub unsafe fn __call_func_plain_generate_subtract_with_feedback_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
        p2: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_4::<
            TNode<Float64T>,
            TNode<Float64T>,
            TNode<Float64T>,
            BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_generate_multiply_with_feedback_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
        p2: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_4::<
            TNode<Float64T>,
            TNode<Float64T>,
            TNode<Float64T>,
            BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_generate_divide_with_feedback_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
        p2: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_4::<
            TNode<Float64T>,
            TNode<Float64T>,
            TNode<Float64T>,
            BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_generate_modulus_with_feedback_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
        p2: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_4::<
            TNode<Float64T>,
            TNode<Float64T>,
            TNode<Float64T>,
            BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_generate_exponentiate_with_feedback_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
        p2: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_4::<
            TNode<Float64T>,
            TNode<Float64T>,
            TNode<Float64T>,
            BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2,
        >(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_generate_subtract_with_feedback_closure(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_subtract_with_feedback_closure_float64_t);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>())
                    as *mut BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_multiply_with_feedback_closure(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_multiply_with_feedback_closure_float64_t);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>())
                    as *mut BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_divide_with_feedback_closure(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_divide_with_feedback_closure_float64_t);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>())
                    as *mut BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_modulus_with_feedback_closure(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_modulus_with_feedback_closure_float64_t);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>())
                    as *mut BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exponentiate_with_feedback_closure(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_exponentiate_with_feedback_closure_float64_t);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>())
                    as *mut BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_178(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> {
    #[inline]
    pub unsafe fn __call_func_run_promise_hook_closure(__buf: *const __policy_storage) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2;
        __invoke_r_ref_heap_object::<MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2>(func)
    }

    #[inline]
    pub unsafe fn __call_func_run_promise_hook_closure_2(__buf: *const __policy_storage) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure;
        __invoke_r::<
            *mut MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure,
            TNode<HeapObject>,
            MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_lhs_is_string_constant_internalize_with_vector_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2;
        __invoke_r::<*mut AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2, TNode<HeapObject>, AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2;
        __invoke_r_ref_t_node::<AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2, HeapObject, FeedbackVector>(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_rhs_is_string_constant_internalize_with_vector_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2;
        __invoke_r::<*mut AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2, TNode<HeapObject>, AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2;
        __invoke_r_ref_t_node::<AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2, HeapObject, FeedbackVector>(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2;
        __invoke_r_ref_t_node::<
            GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
            HeapObject,
            FeedbackVector,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2;
        __invoke_r_ref_t_node::<
            GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
            HeapObject,
            FeedbackVector,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2;
        __invoke_r_ref_t_node::<
            GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2,
            HeapObject,
            FeedbackVector,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2;
        __invoke_r_ref_t_node::<
            GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2,
            HeapObject,
            FeedbackVector,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_proxy_get_property_fast_path_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure;
        __invoke_r::<
            *mut ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure,
            TNode<HeapObject>,
            ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_proxy_get_property_fast_path_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2;
        __invoke_r::<
            *mut ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2,
            TNode<HeapObject>,
            ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_fast_properties_closure(__buf: *const __policy_storage) -> TNode<HeapObject> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerLoadFastPropertiesClosure;
        __invoke_r_ref_t_node::<CodeStubAssemblerLoadFastPropertiesClosure, HeapObject, ReadOnly<FixedArray>>(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_fast_properties_closure_2(__buf: *const __policy_storage) -> TNode<HeapObject> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerLoadFastPropertiesClosure_2;
        __invoke_r_ref_heap_object::<CodeStubAssemblerLoadFastPropertiesClosure_2>(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_slow_properties_closure(__buf: *const __policy_storage) -> TNode<HeapObject> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerLoadSlowPropertiesClosure;
        __invoke_r::<
            *mut CodeStubAssemblerLoadSlowPropertiesClosure,
            TNode<HeapObject>,
            CodeStubAssemblerLoadSlowPropertiesClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_slow_properties_closure_2(__buf: *const __policy_storage) -> TNode<HeapObject> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerLoadSlowPropertiesClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerLoadSlowPropertiesClosure_2,
            TNode<HeapObject>,
            CodeStubAssemblerLoadSlowPropertiesClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_prototype_typed_array_prototype_closure(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure;
        __invoke_r_ref_t_node::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure, HeapObject, JSPrototype>(func)
    }

    #[inline]
    pub unsafe fn __call_func_is_prototype_typed_array_prototype_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2;
        __invoke_r_ref_t_node::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2, HeapObject, ReadOnly<Null>>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_handle_store_field_and_return_closure(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerHandleStoreFieldAndReturnClosure_2;
        __invoke_r_ref_t_node::<AccessorAssemblerHandleStoreFieldAndReturnClosure_2, HeapObject, JSObject>(func)
    }

    #[inline]
    pub unsafe fn __call_func_handle_store_field_and_return_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerHandleStoreFieldAndReturnClosure;
        __invoke_r::<
            *mut AccessorAssemblerHandleStoreFieldAndReturnClosure,
            TNode<HeapObject>,
            AccessorAssemblerHandleStoreFieldAndReturnClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_ic_field_closure(__buf: *const __policy_storage) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerLoadICFieldClosure_2;
        __invoke_r_ref_heap_object::<AccessorAssemblerLoadICFieldClosure_2>(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_ic_field_closure_2(__buf: *const __policy_storage) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerLoadICFieldClosure;
        __invoke_r::<
            *mut AccessorAssemblerLoadICFieldClosure,
            TNode<HeapObject>,
            AccessorAssemblerLoadICFieldClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_handle_load_field_closure(__buf: *const __policy_storage) -> TNode<HeapObject> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerHandleLoadFieldClosure_2;
        __invoke_r_ref_t_node::<AccessorAssemblerHandleLoadFieldClosure_2, HeapObject, JSObject>(func)
    }

    #[inline]
    pub unsafe fn __call_func_handle_load_field_closure_2(__buf: *const __policy_storage) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerHandleLoadFieldClosure;
        __invoke_r::<
            *mut AccessorAssemblerHandleLoadFieldClosure,
            TNode<HeapObject>,
            AccessorAssemblerHandleLoadFieldClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_binary_op_with_feedback_without_dispatch_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2;
        __invoke_r_ref_t_node::<
            InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2,
            HeapObject,
            Union<FeedbackVector, Undefined>,
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_run_promise_hook_closure(
        this: *mut Self,
        __f: *mut MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_promise_hook_closure);
        (*this).__policy = __policy::__create::<MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2>())
                    as *mut MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_promise_hook_closure_2(
        this: *mut Self,
        __f: *mut MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_promise_hook_closure_2);
        (*this).__policy = __policy::__create::<MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure>())
                    as *mut MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_with_vector_impl_closure_2(
        this: *mut Self,
        __f: *mut AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_lhs_is_string_constant_internalize_with_vector_impl_closure_2);
        (*this).__policy = __policy::__create::<AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2>()) as *mut AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure_2(
        this: *mut Self,
        __f: *mut AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure_2);
        (*this).__policy = __policy::__create::<AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2>()) as *mut AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_with_vector_impl_closure_2(
        this: *mut Self,
        __f: *mut AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_rhs_is_string_constant_internalize_with_vector_impl_closure_2);
        (*this).__policy = __policy::__create::<AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2>()) as *mut AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure_2(
        this: *mut Self,
        __f: *mut AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure_2);
        (*this).__policy = __policy::__create::<AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2>()) as *mut AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure_2(
        this: *mut Self,
        __f: *mut GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure_2);
        (*this).__policy = __policy::__create::<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2>())
                    as *mut GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure_2(
        this: *mut Self,
        __f: *mut GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure_2);
        (*this).__policy = __policy::__create::<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2>())
                    as *mut GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure_2(
        this: *mut Self,
        __f: *mut GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure_2);
        (*this).__policy = __policy::__create::<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2>())
                    as *mut GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure_2(
        this: *mut Self,
        __f: *mut GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure_2);
        (*this).__policy = __policy::__create::<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2>())
                    as *mut GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_proxy_get_property_fast_path_impl_closure(
        this: *mut Self,
        __f: *mut ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_proxy_get_property_fast_path_impl_closure);
        (*this).__policy =
            __policy::__create::<ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure>(),
                ) as *mut ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_proxy_get_property_fast_path_impl_closure_2(
        this: *mut Self,
        __f: *mut ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_proxy_get_property_fast_path_impl_closure_2);
        (*this).__policy =
            __policy::__create::<ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2,
                >())
                    as *mut ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_fast_properties_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerLoadFastPropertiesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerLoadFastPropertiesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_fast_properties_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerLoadFastPropertiesClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerLoadFastPropertiesClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerLoadFastPropertiesClosure>())
                    as *mut CodeStubAssemblerLoadFastPropertiesClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_fast_properties_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerLoadFastPropertiesClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerLoadFastPropertiesClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_fast_properties_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerLoadFastPropertiesClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerLoadFastPropertiesClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerLoadFastPropertiesClosure_2>())
                    as *mut CodeStubAssemblerLoadFastPropertiesClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_slow_properties_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerLoadSlowPropertiesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerLoadSlowPropertiesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_slow_properties_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerLoadSlowPropertiesClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerLoadSlowPropertiesClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerLoadSlowPropertiesClosure>())
                    as *mut CodeStubAssemblerLoadSlowPropertiesClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_slow_properties_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerLoadSlowPropertiesClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerLoadSlowPropertiesClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_slow_properties_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerLoadSlowPropertiesClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerLoadSlowPropertiesClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerLoadSlowPropertiesClosure_2>())
                    as *mut CodeStubAssemblerLoadSlowPropertiesClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_prototype_typed_array_prototype_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_prototype_typed_array_prototype_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>())
                    as *mut CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_prototype_typed_array_prototype_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_prototype_typed_array_prototype_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>())
                    as *mut CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_store_field_and_return_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerHandleStoreFieldAndReturnClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerHandleStoreFieldAndReturnClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_handle_store_field_and_return_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerHandleStoreFieldAndReturnClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerHandleStoreFieldAndReturnClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerHandleStoreFieldAndReturnClosure_2>())
                    as *mut AccessorAssemblerHandleStoreFieldAndReturnClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_store_field_and_return_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerHandleStoreFieldAndReturnClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerHandleStoreFieldAndReturnClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_handle_store_field_and_return_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerHandleStoreFieldAndReturnClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerHandleStoreFieldAndReturnClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerHandleStoreFieldAndReturnClosure>())
                    as *mut AccessorAssemblerHandleStoreFieldAndReturnClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_ic_field_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerLoadICFieldClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerLoadICFieldClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_ic_field_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerLoadICFieldClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerLoadICFieldClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerLoadICFieldClosure_2>())
                    as *mut AccessorAssemblerLoadICFieldClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_ic_field_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerLoadICFieldClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerLoadICFieldClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_ic_field_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerLoadICFieldClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerLoadICFieldClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerLoadICFieldClosure>())
                    as *mut AccessorAssemblerLoadICFieldClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_load_field_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerHandleLoadFieldClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerHandleLoadFieldClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_handle_load_field_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerHandleLoadFieldClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerHandleLoadFieldClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerHandleLoadFieldClosure_2>())
                    as *mut AccessorAssemblerHandleLoadFieldClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_load_field_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerHandleLoadFieldClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerHandleLoadFieldClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_handle_load_field_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerHandleLoadFieldClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerHandleLoadFieldClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerHandleLoadFieldClosure>())
                    as *mut AccessorAssemblerHandleLoadFieldClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_binary_op_with_feedback_without_dispatch_closure_2(
        this: *mut Self,
        __f: *mut InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_binary_op_with_feedback_without_dispatch_closure_2);
        (*this).__policy =
            __policy::__create::<InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2>())
                    as *mut InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_119(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_179(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_88 {
    pub unsafe fn __call_func_plain_negate_closure_context(
        p0: *const __policy_storage,
        p1: *mut TNode<Context>,
        p2: *mut TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        Self::__call_func_context::<UnaryOpAssemblerImplNegateClosure_3>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_increment_or_decrement_closure_context(
        p0: *const __policy_storage,
        p1: *mut TNode<Context>,
        p2: *mut TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        Self::__call_func_context::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>>(
            p0, *p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_increment_or_decrement_closure_context_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Context>,
        p2: *mut TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        Self::__call_func_context::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>>(
            p0, *p1, *p2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_negate_closure_2(this: *mut Self, __f: *mut UnaryOpAssemblerImplNegateClosure_3) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const UnaryOpAssemblerImplNegateClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_negate_closure_context);
        (*this).__policy = __policy::__create::<UnaryOpAssemblerImplNegateClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UnaryOpAssemblerImplNegateClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UnaryOpAssemblerImplNegateClosure_3>())
                    as *mut UnaryOpAssemblerImplNegateClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure_3(
        this: *mut Self,
        __f: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_increment_or_decrement_closure_context_2);
        (*this).__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>,
                >())
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure_4(
        this: *mut Self,
        __f: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_increment_or_decrement_closure_context);
        (*this).__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>,
                >())
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_180(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Int32T>> {
    #[inline]
    pub unsafe fn __call_func_change_tagged_non_smi_to_int32_closure(__buf: *const __policy_storage) -> TNode<Int32T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerChangeTaggedNonSmiToInt32Closure_2;
        __invoke_r::<
            *mut CodeStubAssemblerChangeTaggedNonSmiToInt32Closure_2,
            TNode<Int32T>,
            CodeStubAssemblerChangeTaggedNonSmiToInt32Closure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_change_tagged_non_smi_to_int32_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Int32T> {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerChangeTaggedNonSmiToInt32Closure;
        __invoke_r::<
            *mut CodeStubAssemblerChangeTaggedNonSmiToInt32Closure,
            TNode<Int32T>,
            CodeStubAssemblerChangeTaggedNonSmiToInt32Closure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_3(__buf: *const __policy_storage) -> TNode<Int32T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure<Int32T>;
        __invoke_r::<*mut SelectConstantClosure<Int32T>, TNode<Int32T>, SelectConstantClosure<Int32T>, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_4(__buf: *const __policy_storage) -> TNode<Int32T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure_2<Int32T>;
        __invoke_r::<*mut SelectConstantClosure_2<Int32T>, TNode<Int32T>, SelectConstantClosure_2<Int32T>, (), ()>(func)
    }

    #[inline]
    pub unsafe fn construct_from_change_tagged_non_smi_to_int32_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerChangeTaggedNonSmiToInt32Closure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerChangeTaggedNonSmiToInt32Closure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_change_tagged_non_smi_to_int32_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerChangeTaggedNonSmiToInt32Closure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerChangeTaggedNonSmiToInt32Closure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerChangeTaggedNonSmiToInt32Closure_2>())
                    as *mut CodeStubAssemblerChangeTaggedNonSmiToInt32Closure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_change_tagged_non_smi_to_int32_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerChangeTaggedNonSmiToInt32Closure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerChangeTaggedNonSmiToInt32Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_change_tagged_non_smi_to_int32_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerChangeTaggedNonSmiToInt32Closure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerChangeTaggedNonSmiToInt32Closure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerChangeTaggedNonSmiToInt32Closure>())
                    as *mut CodeStubAssemblerChangeTaggedNonSmiToInt32Closure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_3(this: *mut Self, __f: *mut SelectConstantClosure<Int32T>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure<Int32T>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_3);
        (*this).__policy = __policy::__create::<SelectConstantClosure<Int32T>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure<Int32T>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<Int32T>>()) as *mut SelectConstantClosure<Int32T>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_4(this: *mut Self, __f: *mut SelectConstantClosure_2<Int32T>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure_2<Int32T>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_4);
        (*this).__policy = __policy::__create::<SelectConstantClosure_2<Int32T>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure_2<Int32T>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<Int32T>>()) as *mut SelectConstantClosure_2<Int32T>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_181(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<IntPtrT>> {
    #[inline]
    pub unsafe fn __call_func_search_one_byte_in_one_byte_string_closure(
        __buf: *const __policy_storage,
    ) -> TNode<IntPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2;
        __invoke_r::<
            *mut StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2,
            TNode<IntPtrT>,
            StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_search_one_byte_in_one_byte_string_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<IntPtrT> {
        let func = *(*__buf).__large() as *mut StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure;
        __invoke_r::<
            *mut StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure,
            TNode<IntPtrT>,
            StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_transition_elements_kind_closure(__buf: *const __policy_storage) -> TNode<IntPtrT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerTransitionElementsKindClosure;
        __invoke_r::<
            *mut CodeStubAssemblerTransitionElementsKindClosure,
            TNode<IntPtrT>,
            CodeStubAssemblerTransitionElementsKindClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_transition_elements_kind_closure_2(__buf: *const __policy_storage) -> TNode<IntPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerTransitionElementsKindClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerTransitionElementsKindClosure_2,
            TNode<IntPtrT>,
            CodeStubAssemblerTransitionElementsKindClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_map_used_instance_size_in_words_closure(
        __buf: *const __policy_storage,
    ) -> TNode<IntPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerMapUsedInstanceSizeInWordsClosure;
        __invoke_r::<
            *mut CodeStubAssemblerMapUsedInstanceSizeInWordsClosure,
            TNode<IntPtrT>,
            CodeStubAssemblerMapUsedInstanceSizeInWordsClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_map_used_instance_size_in_words_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<IntPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerMapUsedInstanceSizeInWordsClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerMapUsedInstanceSizeInWordsClosure_2,
            TNode<IntPtrT>,
            CodeStubAssemblerMapUsedInstanceSizeInWordsClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_scope_info_context_local_names_offset_closure(
        __buf: *const __policy_storage,
    ) -> TNode<IntPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScopeInfoContextLocalNamesOffsetClosure;
        __invoke_r::<
            *mut ScopeInfoContextLocalNamesOffsetClosure,
            TNode<IntPtrT>,
            ScopeInfoContextLocalNamesOffsetClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_scope_info_context_local_names_offset_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<IntPtrT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScopeInfoContextLocalNamesOffsetClosure_2;
        __invoke_r::<
            *mut ScopeInfoContextLocalNamesOffsetClosure_2,
            TNode<IntPtrT>,
            ScopeInfoContextLocalNamesOffsetClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_get_function_context_slot_initial_value_closure(
        __buf: *const __policy_storage,
    ) -> TNode<IntPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure;
        __invoke_r::<
            *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure,
            TNode<IntPtrT>,
            CodeStubAssemblerGetFunctionContextSlotInitialValueClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_get_function_context_slot_initial_value_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<IntPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2,
            TNode<IntPtrT>,
            CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_word_is_power_of_two_closure(__buf: *const __policy_storage) -> TNode<IntPtrT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerWordIsPowerOfTwoClosure;
        __invoke_r::<
            *mut CodeStubAssemblerWordIsPowerOfTwoClosure,
            TNode<IntPtrT>,
            CodeStubAssemblerWordIsPowerOfTwoClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_word_is_power_of_two_closure_2(__buf: *const __policy_storage) -> TNode<IntPtrT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerWordIsPowerOfTwoClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerWordIsPowerOfTwoClosure_2,
            TNode<IntPtrT>,
            CodeStubAssemblerWordIsPowerOfTwoClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_5(__buf: *const __policy_storage) -> TNode<IntPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure<IntPtrT>;
        __invoke_r::<*mut SelectConstantClosure<IntPtrT>, TNode<IntPtrT>, SelectConstantClosure<IntPtrT>, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_6(__buf: *const __policy_storage) -> TNode<IntPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure_2<IntPtrT>;
        __invoke_r::<*mut SelectConstantClosure_2<IntPtrT>, TNode<IntPtrT>, SelectConstantClosure_2<IntPtrT>, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn construct_from_search_one_byte_in_one_byte_string_closure(
        this: *mut Self,
        __f: *mut StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_search_one_byte_in_one_byte_string_closure);
        (*this).__policy = __policy::__create::<StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2>())
                    as *mut StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_search_one_byte_in_one_byte_string_closure_2(
        this: *mut Self,
        __f: *mut StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_search_one_byte_in_one_byte_string_closure_2);
        (*this).__policy = __policy::__create::<StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure>())
                    as *mut StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_transition_elements_kind_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTransitionElementsKindClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTransitionElementsKindClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_transition_elements_kind_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTransitionElementsKindClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTransitionElementsKindClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTransitionElementsKindClosure>())
                    as *mut CodeStubAssemblerTransitionElementsKindClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_transition_elements_kind_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTransitionElementsKindClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTransitionElementsKindClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_transition_elements_kind_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTransitionElementsKindClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTransitionElementsKindClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTransitionElementsKindClosure_2>())
                    as *mut CodeStubAssemblerTransitionElementsKindClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_map_used_instance_size_in_words_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerMapUsedInstanceSizeInWordsClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerMapUsedInstanceSizeInWordsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_map_used_instance_size_in_words_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerMapUsedInstanceSizeInWordsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerMapUsedInstanceSizeInWordsClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerMapUsedInstanceSizeInWordsClosure>())
                    as *mut CodeStubAssemblerMapUsedInstanceSizeInWordsClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_map_used_instance_size_in_words_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerMapUsedInstanceSizeInWordsClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerMapUsedInstanceSizeInWordsClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_map_used_instance_size_in_words_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerMapUsedInstanceSizeInWordsClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerMapUsedInstanceSizeInWordsClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerMapUsedInstanceSizeInWordsClosure_2>())
                    as *mut CodeStubAssemblerMapUsedInstanceSizeInWordsClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_scope_info_context_local_names_offset_closure(
        this: *mut Self,
        __f: *mut ScopeInfoContextLocalNamesOffsetClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ScopeInfoContextLocalNamesOffsetClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_scope_info_context_local_names_offset_closure);
        (*this).__policy = __policy::__create::<ScopeInfoContextLocalNamesOffsetClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ScopeInfoContextLocalNamesOffsetClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ScopeInfoContextLocalNamesOffsetClosure>())
                    as *mut ScopeInfoContextLocalNamesOffsetClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_scope_info_context_local_names_offset_closure_2(
        this: *mut Self,
        __f: *mut ScopeInfoContextLocalNamesOffsetClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ScopeInfoContextLocalNamesOffsetClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_scope_info_context_local_names_offset_closure_2);
        (*this).__policy = __policy::__create::<ScopeInfoContextLocalNamesOffsetClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ScopeInfoContextLocalNamesOffsetClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ScopeInfoContextLocalNamesOffsetClosure_2>())
                    as *mut ScopeInfoContextLocalNamesOffsetClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_function_context_slot_initial_value_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_get_function_context_slot_initial_value_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>())
                    as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_function_context_slot_initial_value_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_get_function_context_slot_initial_value_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>())
                    as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_word_is_power_of_two_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerWordIsPowerOfTwoClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerWordIsPowerOfTwoClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_word_is_power_of_two_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerWordIsPowerOfTwoClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerWordIsPowerOfTwoClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerWordIsPowerOfTwoClosure>())
                    as *mut CodeStubAssemblerWordIsPowerOfTwoClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_word_is_power_of_two_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerWordIsPowerOfTwoClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerWordIsPowerOfTwoClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_word_is_power_of_two_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerWordIsPowerOfTwoClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerWordIsPowerOfTwoClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerWordIsPowerOfTwoClosure_2>())
                    as *mut CodeStubAssemblerWordIsPowerOfTwoClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_5(this: *mut Self, __f: *mut SelectConstantClosure<IntPtrT>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure<IntPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_5);
        (*this).__policy = __policy::__create::<SelectConstantClosure<IntPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure<IntPtrT>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<IntPtrT>>()) as *mut SelectConstantClosure<IntPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_6(
        this: *mut Self,
        __f: *mut SelectConstantClosure_2<IntPtrT>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure_2<IntPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_6);
        (*this).__policy = __policy::__create::<SelectConstantClosure_2<IntPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure_2<IntPtrT>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<IntPtrT>>())
                    as *mut SelectConstantClosure_2<IntPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_182(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<JSObject>> {
    #[inline]
    pub unsafe fn __call_func_allocate_js_collection_closure(__buf: *const __policy_storage) -> TNode<JSObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BaseCollectionsAssemblerAllocateJSCollectionClosure_2;
        __invoke_r::<
            *mut BaseCollectionsAssemblerAllocateJSCollectionClosure_2,
            TNode<JSObject>,
            BaseCollectionsAssemblerAllocateJSCollectionClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_allocate_js_collection_closure_2(__buf: *const __policy_storage) -> TNode<JSObject> {
        let func = *(*__buf).__large() as *mut BaseCollectionsAssemblerAllocateJSCollectionClosure;
        __invoke_r::<
            *mut BaseCollectionsAssemblerAllocateJSCollectionClosure,
            TNode<JSObject>,
            BaseCollectionsAssemblerAllocateJSCollectionClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_allocate_js_collection_closure(
        this: *mut Self,
        __f: *mut BaseCollectionsAssemblerAllocateJSCollectionClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BaseCollectionsAssemblerAllocateJSCollectionClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_allocate_js_collection_closure);
        (*this).__policy = __policy::__create::<BaseCollectionsAssemblerAllocateJSCollectionClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BaseCollectionsAssemblerAllocateJSCollectionClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BaseCollectionsAssemblerAllocateJSCollectionClosure_2>())
                    as *mut BaseCollectionsAssemblerAllocateJSCollectionClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_allocate_js_collection_closure_2(
        this: *mut Self,
        __f: *mut BaseCollectionsAssemblerAllocateJSCollectionClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BaseCollectionsAssemblerAllocateJSCollectionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_allocate_js_collection_closure_2);
        (*this).__policy = __policy::__create::<BaseCollectionsAssemblerAllocateJSCollectionClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BaseCollectionsAssemblerAllocateJSCollectionClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BaseCollectionsAssemblerAllocateJSCollectionClosure>())
                    as *mut BaseCollectionsAssemblerAllocateJSCollectionClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_183(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<JSReceiver>> {
    #[inline]
    pub unsafe fn __call_func_call_function_template_closure(__buf: *const __policy_storage) -> TNode<JSReceiver> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2;
        __invoke_r::<
            *mut CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2,
            TNode<JSReceiver>,
            CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_call_function_template_closure_2(__buf: *const __policy_storage) -> TNode<JSReceiver> {
        let func = *(*__buf).__large() as *mut CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure;
        __invoke_r::<
            *mut CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure,
            TNode<JSReceiver>,
            CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_call_function_template_closure(
        this: *mut Self,
        __f: *mut CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_function_template_closure);
        (*this).__policy = __policy::__create::<CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2>())
                    as *mut CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_function_template_closure_2(
        this: *mut Self,
        __f: *mut CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_function_template_closure_2);
        (*this).__policy = __policy::__create::<CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure>())
                    as *mut CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_184(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Name>> {
    #[inline]
    pub unsafe fn __call_func_generate_load_global_ic_closure_2(__buf: *const __policy_storage) -> TNode<Name> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerGenerateLoadGlobalICClosure_3;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLoadGlobalICClosure_3,
            TNode<Name>,
            AccessorAssemblerGenerateLoadGlobalICClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_lda_global_closure_2(__buf: *const __policy_storage) -> TNode<Name> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_3;
        __invoke_r::<
            *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_3,
            TNode<Name>,
            InterpreterLoadGlobalAssemblerLdaGlobalClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_impl_closure_2(__buf: *const __policy_storage) -> TNode<Name> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetNamedPropertyAssemblerGenerateImplClosure;
        __invoke_r_name(func)
    }

    #[inline]
    pub unsafe fn construct_from_generate_load_global_ic_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLoadGlobalICClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLoadGlobalICClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_load_global_ic_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLoadGlobalICClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLoadGlobalICClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLoadGlobalICClosure_3>())
                    as *mut AccessorAssemblerGenerateLoadGlobalICClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_lda_global_closure_2(
        this: *mut Self,
        __f: *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InterpreterLoadGlobalAssemblerLdaGlobalClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_lda_global_closure_2);
        (*this).__policy = __policy::__create::<InterpreterLoadGlobalAssemblerLdaGlobalClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InterpreterLoadGlobalAssemblerLdaGlobalClosure_3>())
                    as *mut InterpreterLoadGlobalAssemblerLdaGlobalClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_impl_closure_2(
        this: *mut Self,
        __f: *mut GetNamedPropertyAssemblerGenerateImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetNamedPropertyAssemblerGenerateImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_impl_closure_2);
        (*this).__policy = __policy::__create::<GetNamedPropertyAssemblerGenerateImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetNamedPropertyAssemblerGenerateImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetNamedPropertyAssemblerGenerateImplClosure>())
                    as *mut GetNamedPropertyAssemblerGenerateImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_120(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_98(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_185(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> {
    #[inline]
    pub unsafe fn __call_func_generate_async_from_sync_iterator_method_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3;
        __invoke_r_ref_t_node::<
            AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3,
            Object,
            ReadOnly<Undefined>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_async_from_sync_iterator_method_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func =
            *(*__buf).__large() as *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2;
        __invoke_r_ref_t_node::<
            AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2,
            Object,
            JSFunction,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_and_normalize_fixed_array_element_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2;
        __invoke_r_ref_t_node::<
            BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2,
            Object,
            ReadOnly<Undefined>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_and_normalize_fixed_array_element_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure;
        __invoke_r::<
            *mut BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure,
            TNode<Object>,
            BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_debug_break_trampoline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure;
        __invoke_r::<
            *mut DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure,
            TNode<Object>,
            DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_debug_break_trampoline_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2;
        __invoke_r::<
            *mut DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2,
            TNode<Object>,
            DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_regexp_initialize_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_3;
        __invoke_r_ref_t_node::<RegExpBuiltinsAssemblerRegExpInitializeClosure_3, Object, ReadOnly<InternalizedString>>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_regexp_initialize_closure_2(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure;
        __invoke_r_ref_t_node::<RegExpBuiltinsAssemblerRegExpInitializeClosure, Object, String>(func)
    }

    #[inline]
    pub unsafe fn __call_func_regexp_initialize_closure_3(__buf: *const __policy_storage) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_4;
        __invoke_r_ref_t_node::<RegExpBuiltinsAssemblerRegExpInitializeClosure_4, Object, ReadOnly<InternalizedString>>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_regexp_initialize_closure_4(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_2;
        __invoke_r_ref_t_node::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2, Object, String>(func)
    }

    #[inline]
    pub unsafe fn __call_func_allocate_cons_string_closure_2(__buf: *const __policy_storage) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AllocateConsStringClosure;
        __invoke_r_ref_t_node::<AllocateConsStringClosure, Object, ReadOnly<Map>>(func)
    }

    #[inline]
    pub unsafe fn __call_func_allocate_cons_string_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AllocateConsStringClosure_2;
        __invoke_r_ref_t_node::<AllocateConsStringClosure_2, Object, ReadOnly<Map>>(func)
    }

    #[inline]
    pub unsafe fn __call_func_for_each_enumerable_own_property_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerForEachEnumerableOwnPropertyClosure;
        __invoke_r::<
            *mut CodeStubAssemblerForEachEnumerableOwnPropertyClosure,
            TNode<Object>,
            CodeStubAssemblerForEachEnumerableOwnPropertyClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_map_back_pointer_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerLoadMapBackPointerClosure;
        __invoke_r_ref_t_node::<CodeStubAssemblerLoadMapBackPointerClosure, Object, HeapObject>(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_map_back_pointer_closure_2(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerLoadMapBackPointerClosure_2;
        __invoke_r_ref_t_node::<CodeStubAssemblerLoadMapBackPointerClosure_2, Object, ReadOnly<Undefined>>(func)
    }

    #[inline]
    pub unsafe fn __call_func_get_function_context_slot_initial_value_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_3;
        __invoke_r_ref_t_node::<
            CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_3,
            Object,
            ReadOnly<ContextCell>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_get_function_context_slot_initial_value_closure_4(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_4;
        __invoke_r_ref_t_node::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_4, Object, ReadOnly<Undefined>>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_7(__buf: *const __policy_storage) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure<Object>;
        __invoke_r::<*mut SelectConstantClosure<Object>, TNode<Object>, SelectConstantClosure<Object>, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_8(__buf: *const __policy_storage) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure_2<Object>;
        __invoke_r::<*mut SelectConstantClosure_2<Object>, TNode<Object>, SelectConstantClosure_2<Object>, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_handle_load_ic_smi_handler_load_named_case_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure;
        __invoke_r::<
            *mut AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure,
            TNode<Object>,
            AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_handle_load_ic_smi_handler_load_named_case_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2;
        __invoke_r::<
            *mut AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2,
            TNode<Object>,
            AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_load_ic_field_baseline_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure_2;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure_2,
            TNode<Object>,
            AccessorAssemblerGenerateLoadICFieldBaselineClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_context_trampoline_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupContextTrampolineClosure;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupContextTrampolineClosure,
            TNode<Object>,
            AccessorAssemblerGenerateLookupContextTrampolineClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_context_baseline_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupContextBaselineClosure;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupContextBaselineClosure,
            TNode<Object>,
            AccessorAssemblerGenerateLookupContextBaselineClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_global_ic_closure_2(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerGenerateLookupGlobalICClosure;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupGlobalICClosure,
            TNode<Object>,
            AccessorAssemblerGenerateLookupGlobalICClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_global_ic_trampoline_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure,
            TNode<Object>,
            AccessorAssemblerGenerateLookupGlobalICTrampolineClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_lookup_global_ic_baseline_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure;
        __invoke_r::<
            *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure,
            TNode<Object>,
            AccessorAssemblerGenerateLookupGlobalICBaselineClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_lazy_load_ic_parameters_closure_2(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AccessorAssemblerLazyLoadICParametersClosure_3;
        __invoke_r::<
            *mut AccessorAssemblerLazyLoadICParametersClosure_3,
            TNode<Object>,
            AccessorAssemblerLazyLoadICParametersClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_fn_function(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut function_2<TNode<Name>>;
        __invoke_r_ref_t_node::<function_2<TNode<Name>>, Object, Name>(func)
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_method_closure(
        this: *mut Self,
        __f: *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_async_from_sync_iterator_method_closure);
        (*this).__policy =
            __policy::__create::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>())
                    as *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_method_closure_2(
        this: *mut Self,
        __f: *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_async_from_sync_iterator_method_closure_2);
        (*this).__policy =
            __policy::__create::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>())
                    as *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_and_normalize_fixed_array_element_closure(
        this: *mut Self,
        __f: *mut BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_and_normalize_fixed_array_element_closure);
        (*this).__policy = __policy::__create::<BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2>())
                    as *mut BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_and_normalize_fixed_array_element_closure_2(
        this: *mut Self,
        __f: *mut BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_and_normalize_fixed_array_element_closure_2);
        (*this).__policy = __policy::__create::<BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure>())
                    as *mut BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_debug_break_trampoline_impl_closure(
        this: *mut Self,
        __f: *mut DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_debug_break_trampoline_impl_closure);
        (*this).__policy = __policy::__create::<DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure>())
                    as *mut DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_debug_break_trampoline_impl_closure_2(
        this: *mut Self,
        __f: *mut DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_debug_break_trampoline_impl_closure_2);
        (*this).__policy =
            __policy::__create::<DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2>())
                    as *mut DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_initialize_closure(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerRegExpInitializeClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_regexp_initialize_closure);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>())
                    as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_initialize_closure_2(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerRegExpInitializeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerRegExpInitializeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_regexp_initialize_closure_2);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpInitializeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpInitializeClosure>())
                    as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_initialize_closure_3(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerRegExpInitializeClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_regexp_initialize_closure_3);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_4, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>())
                    as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_initialize_closure_4(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerRegExpInitializeClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_regexp_initialize_closure_4);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>())
                    as *mut RegExpBuiltinsAssemblerRegExpInitializeClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_allocate_cons_string_closure_2(this: *mut Self, __f: *mut AllocateConsStringClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AllocateConsStringClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_allocate_cons_string_closure_2);
        (*this).__policy = __policy::__create::<AllocateConsStringClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AllocateConsStringClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AllocateConsStringClosure>()) as *mut AllocateConsStringClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_allocate_cons_string_closure(this: *mut Self, __f: *mut AllocateConsStringClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AllocateConsStringClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_allocate_cons_string_closure);
        (*this).__policy = __policy::__create::<AllocateConsStringClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AllocateConsStringClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AllocateConsStringClosure_2>()) as *mut AllocateConsStringClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_for_each_enumerable_own_property_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerForEachEnumerableOwnPropertyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerForEachEnumerableOwnPropertyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_for_each_enumerable_own_property_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerForEachEnumerableOwnPropertyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerForEachEnumerableOwnPropertyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerForEachEnumerableOwnPropertyClosure>())
                    as *mut CodeStubAssemblerForEachEnumerableOwnPropertyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_map_back_pointer_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerLoadMapBackPointerClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerLoadMapBackPointerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_map_back_pointer_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerLoadMapBackPointerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerLoadMapBackPointerClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerLoadMapBackPointerClosure>())
                    as *mut CodeStubAssemblerLoadMapBackPointerClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_map_back_pointer_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerLoadMapBackPointerClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerLoadMapBackPointerClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_map_back_pointer_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerLoadMapBackPointerClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerLoadMapBackPointerClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerLoadMapBackPointerClosure_2>())
                    as *mut CodeStubAssemblerLoadMapBackPointerClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_function_context_slot_initial_value_closure_3(
        this: *mut Self,
        __f: *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_get_function_context_slot_initial_value_closure_3);
        (*this).__policy = __policy::__create::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_3>())
                    as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_function_context_slot_initial_value_closure_4(
        this: *mut Self,
        __f: *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_get_function_context_slot_initial_value_closure_4);
        (*this).__policy = __policy::__create::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_4>())
                    as *mut CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_7(this: *mut Self, __f: *mut SelectConstantClosure<Object>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure<Object>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_7);
        (*this).__policy = __policy::__create::<SelectConstantClosure<Object>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure<Object>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<Object>>()) as *mut SelectConstantClosure<Object>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_8(this: *mut Self, __f: *mut SelectConstantClosure_2<Object>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure_2<Object>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_8);
        (*this).__policy = __policy::__create::<SelectConstantClosure_2<Object>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure_2<Object>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<Object>>()) as *mut SelectConstantClosure_2<Object>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_load_ic_smi_handler_load_named_case_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_handle_load_ic_smi_handler_load_named_case_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure>())
                    as *mut AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_load_ic_smi_handler_load_named_case_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_handle_load_ic_smi_handler_load_named_case_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2>())
                    as *mut AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_load_ic_field_baseline_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLoadICFieldBaselineClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_load_ic_field_baseline_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLoadICFieldBaselineClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLoadICFieldBaselineClosure_2>())
                    as *mut AccessorAssemblerGenerateLoadICFieldBaselineClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_context_trampoline_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupContextTrampolineClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupContextTrampolineClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_context_trampoline_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupContextTrampolineClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupContextTrampolineClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupContextTrampolineClosure>())
                    as *mut AccessorAssemblerGenerateLookupContextTrampolineClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_context_baseline_closure(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupContextBaselineClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupContextBaselineClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_context_baseline_closure);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupContextBaselineClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupContextBaselineClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupContextBaselineClosure>())
                    as *mut AccessorAssemblerGenerateLookupContextBaselineClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_global_ic_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupGlobalICClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupGlobalICClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_global_ic_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupGlobalICClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupGlobalICClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupGlobalICClosure>())
                    as *mut AccessorAssemblerGenerateLookupGlobalICClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_global_ic_trampoline_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupGlobalICTrampolineClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_global_ic_trampoline_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupGlobalICTrampolineClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupGlobalICTrampolineClosure>())
                    as *mut AccessorAssemblerGenerateLookupGlobalICTrampolineClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_lookup_global_ic_baseline_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerGenerateLookupGlobalICBaselineClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_lookup_global_ic_baseline_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerGenerateLookupGlobalICBaselineClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerGenerateLookupGlobalICBaselineClosure>())
                    as *mut AccessorAssemblerGenerateLookupGlobalICBaselineClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_lazy_load_ic_parameters_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerLazyLoadICParametersClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerLazyLoadICParametersClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_lazy_load_ic_parameters_closure_2);
        (*this).__policy = __policy::__create::<AccessorAssemblerLazyLoadICParametersClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AccessorAssemblerLazyLoadICParametersClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerLazyLoadICParametersClosure_3>())
                    as *mut AccessorAssemblerLazyLoadICParametersClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fn_function(this: *mut Self, __f: *mut function_2<TNode<Name>>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_function);
        (*this).__policy = __policy::__create::<function_2<TNode<Name>>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut function_2<TNode<Name>>,
                function_2::<TNode<Name>>::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<function_2<TNode<Name>>>()) as *mut function_2<TNode<Name>>,
                function_2::<TNode<Name>>::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_move_99(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }
}

impl __policy_func_90 {
    pub unsafe fn __call_func_plain_generate_async_from_sync_iterator_prototype_next_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSReceiver>,
    ) -> TNode<Object> {
        Self::__call_func::<
            TNode<JSReceiver>,
            GenerateAsyncFromSyncIteratorPrototypeNextImplClosure,
            TNode<JSReceiver>,
            0,
        >(p0, *p1)
    }

    #[inline]
    pub unsafe fn __call_func_generate_async_from_sync_iterator_method_closure_js_receiver(
        __buf: *const __policy_storage,
        __args: TNode<JSReceiver>,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure;
        __invoke_r_3::<
            *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure,
            TNode<JSReceiver>,
            TNode<Object>,
            TNode<JSAny>,
            JSAny,
            AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure,
        >(func, __args)
    }

    pub unsafe fn __call_func_plain_generate_async_from_sync_iterator_method_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSReceiver>,
    ) -> TNode<Object> {
        Self::__call_func_generate_async_from_sync_iterator_method_closure_js_receiver(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_prototype_next_impl_closure(
        this: *mut Self,
        __f: *mut GenerateAsyncFromSyncIteratorPrototypeNextImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_async_from_sync_iterator_prototype_next_impl_closure);
        (*this).__policy = __policy::__create::<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateAsyncFromSyncIteratorPrototypeNextImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>())
                    as *mut GenerateAsyncFromSyncIteratorPrototypeNextImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_method_closure_3(
        this: *mut Self,
        __f: *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_async_from_sync_iterator_method_closure);
        (*this).__policy =
            __policy::__create::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>())
                    as *mut AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_188(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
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
        Self::__call_func_smi_t_node::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure, Number>(p0, *p1, *p2, p3)
    }

    pub unsafe fn __call_func_plain_generate_multiply_with_feedback_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TNode<Smi>,
        p3: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        Self::__call_func_smi_t_node::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure, Number>(p0, *p1, *p2, p3)
    }

    pub unsafe fn __call_func_plain_generate_divide_with_feedback_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TNode<Smi>,
        p3: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        Self::__call_func_8::<
            TNode<Smi>,
            TNode<Smi>,
            *mut TypedCodeAssemblerVariable<Smi>,
            BinaryOpAssemblerGenerateDivideWithFeedbackClosure,
        >(p0, *p1, *p2, p3)
    }

    pub unsafe fn __call_func_plain_generate_modulus_with_feedback_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TNode<Smi>,
        p3: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        Self::__call_func_smi_t_node::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure, Number>(p0, *p1, *p2, p3)
    }

    pub unsafe fn __call_func_plain_generate_exponentiate_with_feedback_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TNode<Smi>,
        p3: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        Self::__call_func_smi_t_node::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure, HeapNumber>(
            p0, *p1, *p2, p3,
        )
    }

    #[inline]
    pub unsafe fn construct_from_generate_subtract_with_feedback_closure_2(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateSubtractWithFeedbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_subtract_with_feedback_closure_smi);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateSubtractWithFeedbackClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>())
                    as *mut BinaryOpAssemblerGenerateSubtractWithFeedbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_multiply_with_feedback_closure_2(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_multiply_with_feedback_closure_smi);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>())
                    as *mut BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_divide_with_feedback_closure_2(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateDivideWithFeedbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateDivideWithFeedbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_divide_with_feedback_closure_smi);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateDivideWithFeedbackClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>())
                    as *mut BinaryOpAssemblerGenerateDivideWithFeedbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_modulus_with_feedback_closure_2(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateModulusWithFeedbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateModulusWithFeedbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_modulus_with_feedback_closure_smi);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateModulusWithFeedbackClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>())
                    as *mut BinaryOpAssemblerGenerateModulusWithFeedbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exponentiate_with_feedback_closure_2(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_exponentiate_with_feedback_closure_smi);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>())
                    as *mut BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_189(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Smi>> {
    #[inline]
    pub unsafe fn __call_func_run_lazy_closure(__buf: *const __policy_storage) -> TNode<Smi> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunLazy_Lambda;
        __invoke_r::<*mut RunLazy_Lambda, TNode<Smi>, RunLazy_Lambda, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_allocate_regexp_result_closure(__buf: *const __policy_storage) -> TNode<Smi> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure;
        __invoke_r_smi(func)
    }

    #[inline]
    pub unsafe fn __call_func_allocate_regexp_result_closure_2(__buf: *const __policy_storage) -> TNode<Smi> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2;
        __invoke_r::<
            *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2,
            TNode<Smi>,
            RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_capture_count_closure(__buf: *const __policy_storage) -> TNode<Smi> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RegExpBuiltinsAssemblerLoadCaptureCountClosure;
        __invoke_r::<
            *mut RegExpBuiltinsAssemblerLoadCaptureCountClosure,
            TNode<Smi>,
            RegExpBuiltinsAssemblerLoadCaptureCountClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_load_capture_count_closure_2(__buf: *const __policy_storage) -> TNode<Smi> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut RegExpBuiltinsAssemblerLoadCaptureCountClosure_2;
        __invoke_r::<
            *mut RegExpBuiltinsAssemblerLoadCaptureCountClosure_2,
            TNode<Smi>,
            RegExpBuiltinsAssemblerLoadCaptureCountClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_string_to_array_closure(__buf: *const __policy_storage) -> TNode<Smi> {
        let func = *(*__buf).__large() as *mut StringBuiltinsAssemblerStringToArrayClosure;
        __invoke_r::<
            *mut StringBuiltinsAssemblerStringToArrayClosure,
            TNode<Smi>,
            StringBuiltinsAssemblerStringToArrayClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_string_to_array_closure_2(__buf: *const __policy_storage) -> TNode<Smi> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut StringBuiltinsAssemblerStringToArrayClosure_2;
        __invoke_r::<
            *mut StringBuiltinsAssemblerStringToArrayClosure_2,
            TNode<Smi>,
            StringBuiltinsAssemblerStringToArrayClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_9(__buf: *const __policy_storage) -> TNode<Smi> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure<Smi>;
        __invoke_r::<*mut SelectConstantClosure<Smi>, TNode<Smi>, SelectConstantClosure<Smi>, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_10(__buf: *const __policy_storage) -> TNode<Smi> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure_2<Smi>;
        __invoke_r::<*mut SelectConstantClosure_2<Smi>, TNode<Smi>, SelectConstantClosure_2<Smi>, (), ()>(func)
    }

    #[inline]
    pub unsafe fn construct_from_run_lazy_closure(this: *mut Self, __f: *mut RunLazy_Lambda) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RunLazy_Lambda>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_lazy_closure);
        (*this).__policy = __policy::__create::<RunLazy_Lambda>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunLazy_Lambda, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<RunLazy_Lambda>()) as *mut RunLazy_Lambda, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_allocate_regexp_result_closure(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerAllocateRegExpResultClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_allocate_regexp_result_closure);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerAllocateRegExpResultClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerAllocateRegExpResultClosure>())
                    as *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_allocate_regexp_result_closure_2(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_allocate_regexp_result_closure_2);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2>())
                    as *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_capture_count_closure(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerLoadCaptureCountClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerLoadCaptureCountClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_capture_count_closure);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerLoadCaptureCountClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerLoadCaptureCountClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerLoadCaptureCountClosure>())
                    as *mut RegExpBuiltinsAssemblerLoadCaptureCountClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_capture_count_closure_2(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerLoadCaptureCountClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerLoadCaptureCountClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_capture_count_closure_2);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerLoadCaptureCountClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerLoadCaptureCountClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerLoadCaptureCountClosure_2>())
                    as *mut RegExpBuiltinsAssemblerLoadCaptureCountClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_string_to_array_closure(
        this: *mut Self,
        __f: *mut StringBuiltinsAssemblerStringToArrayClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringBuiltinsAssemblerStringToArrayClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_string_to_array_closure);
        (*this).__policy = __policy::__create::<StringBuiltinsAssemblerStringToArrayClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StringBuiltinsAssemblerStringToArrayClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringBuiltinsAssemblerStringToArrayClosure>())
                    as *mut StringBuiltinsAssemblerStringToArrayClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_string_to_array_closure_2(
        this: *mut Self,
        __f: *mut StringBuiltinsAssemblerStringToArrayClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringBuiltinsAssemblerStringToArrayClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_string_to_array_closure_2);
        (*this).__policy = __policy::__create::<StringBuiltinsAssemblerStringToArrayClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StringBuiltinsAssemblerStringToArrayClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringBuiltinsAssemblerStringToArrayClosure_2>())
                    as *mut StringBuiltinsAssemblerStringToArrayClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_9(this: *mut Self, __f: *mut SelectConstantClosure<Smi>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure<Smi>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_9);
        (*this).__policy = __policy::__create::<SelectConstantClosure<Smi>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure<Smi>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<Smi>>()) as *mut SelectConstantClosure<Smi>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_10(this: *mut Self, __f: *mut SelectConstantClosure_2<Smi>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure_2<Smi>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_10);
        (*this).__policy = __policy::__create::<SelectConstantClosure_2<Smi>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure_2<Smi>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<Smi>>()) as *mut SelectConstantClosure_2<Smi>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_122(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_100(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_193(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> {
    #[inline]
    pub unsafe fn __call_func_generate_object_to_string_impl_closure(__buf: *const __policy_storage) -> TNode<String> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_2;
        __invoke_r_ref_t_node::<
            ObjectToStringAssemblerGenerateObjectToStringImplClosure_2,
            String,
            ReadOnly<InternalizedString>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_object_to_string_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<String> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure;
        __invoke_r::<
            *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure,
            TNode<String>,
            ObjectToStringAssemblerGenerateObjectToStringImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_object_to_string_impl_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<String> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_3;
        __invoke_r_ref_t_node::<
            ObjectToStringAssemblerGenerateObjectToStringImplClosure_3,
            String,
            ReadOnly<InternalizedString>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_object_to_string_impl_closure_4(
        __buf: *const __policy_storage,
    ) -> TNode<String> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_4;
        __invoke_r_ref_t_node::<
            ObjectToStringAssemblerGenerateObjectToStringImplClosure_4,
            String,
            ReadOnly<InternalizedString>,
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_generate_object_to_string_impl_closure(
        this: *mut Self,
        __f: *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_object_to_string_impl_closure);
        (*this).__policy = __policy::__create::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>())
                    as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_object_to_string_impl_closure_2(
        this: *mut Self,
        __f: *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ObjectToStringAssemblerGenerateObjectToStringImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_object_to_string_impl_closure_2);
        (*this).__policy = __policy::__create::<ObjectToStringAssemblerGenerateObjectToStringImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ObjectToStringAssemblerGenerateObjectToStringImplClosure>())
                    as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_object_to_string_impl_closure_3(
        this: *mut Self,
        __f: *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_object_to_string_impl_closure_3);
        (*this).__policy = __policy::__create::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>())
                    as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_object_to_string_impl_closure_4(
        this: *mut Self,
        __f: *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ObjectToStringAssemblerGenerateObjectToStringImplClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_object_to_string_impl_closure_4);
        (*this).__policy = __policy::__create::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_4>())
                    as *mut ObjectToStringAssemblerGenerateObjectToStringImplClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Uint16T>> {
    #[inline]
    pub unsafe fn __call_func_truncate_float64_to_float16_closure(__buf: *const __policy_storage) -> TNode<Uint16T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure;
        __invoke_r::<
            *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure,
            TNode<Uint16T>,
            CodeStubAssemblerTruncateFloat64ToFloat16Closure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_truncate_float64_to_float16_closure_2(__buf: *const __policy_storage) -> TNode<Uint16T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_2;
        __invoke_r::<
            *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_2,
            TNode<Uint16T>,
            CodeStubAssemblerTruncateFloat64ToFloat16Closure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_truncate_float64_to_float16_closure_3(__buf: *const __policy_storage) -> TNode<Uint16T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_3;
        __invoke_r::<
            *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_3,
            TNode<Uint16T>,
            CodeStubAssemblerTruncateFloat64ToFloat16Closure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_truncate_float64_to_float16_closure_4(__buf: *const __policy_storage) -> TNode<Uint16T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_4;
        __invoke_r::<
            *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_4,
            TNode<Uint16T>,
            CodeStubAssemblerTruncateFloat64ToFloat16Closure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_truncate_float64_to_float16_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTruncateFloat64ToFloat16Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_truncate_float64_to_float16_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTruncateFloat64ToFloat16Closure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTruncateFloat64ToFloat16Closure>())
                    as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_truncate_float64_to_float16_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTruncateFloat64ToFloat16Closure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_truncate_float64_to_float16_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTruncateFloat64ToFloat16Closure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTruncateFloat64ToFloat16Closure_2>())
                    as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_truncate_float64_to_float16_closure_3(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTruncateFloat64ToFloat16Closure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_truncate_float64_to_float16_closure_3);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTruncateFloat64ToFloat16Closure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTruncateFloat64ToFloat16Closure_3>())
                    as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_truncate_float64_to_float16_closure_4(
        this: *mut Self,
        __f: *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerTruncateFloat64ToFloat16Closure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_truncate_float64_to_float16_closure_4);
        (*this).__policy = __policy::__create::<CodeStubAssemblerTruncateFloat64ToFloat16Closure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_4, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerTruncateFloat64ToFloat16Closure_4>())
                    as *mut CodeStubAssemblerTruncateFloat64ToFloat16Closure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_196(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Uint32T>> {
    #[inline]
    pub unsafe fn __call_func_number_of_entries_closure(__buf: *const __policy_storage) -> TNode<Uint32T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerNumberOfEntriesClosure;
        __invoke_r::<
            *mut CodeStubAssemblerNumberOfEntriesClosure,
            TNode<Uint32T>,
            CodeStubAssemblerNumberOfEntriesClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_number_of_entries_closure_2(__buf: *const __policy_storage) -> TNode<Uint32T> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerNumberOfEntriesClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerNumberOfEntriesClosure_2,
            TNode<Uint32T>,
            CodeStubAssemblerNumberOfEntriesClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_11(__buf: *const __policy_storage) -> TNode<Uint32T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure<Uint32T>;
        __invoke_r::<*mut SelectConstantClosure<Uint32T>, TNode<Uint32T>, SelectConstantClosure<Uint32T>, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_12(__buf: *const __policy_storage) -> TNode<Uint32T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure_2<Uint32T>;
        __invoke_r::<*mut SelectConstantClosure_2<Uint32T>, TNode<Uint32T>, SelectConstantClosure_2<Uint32T>, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn construct_from_number_of_entries_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerNumberOfEntriesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerNumberOfEntriesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_number_of_entries_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerNumberOfEntriesClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerNumberOfEntriesClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerNumberOfEntriesClosure>())
                    as *mut CodeStubAssemblerNumberOfEntriesClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_number_of_entries_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerNumberOfEntriesClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerNumberOfEntriesClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_number_of_entries_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerNumberOfEntriesClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerNumberOfEntriesClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerNumberOfEntriesClosure_2>())
                    as *mut CodeStubAssemblerNumberOfEntriesClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_11(this: *mut Self, __f: *mut SelectConstantClosure<Uint32T>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure<Uint32T>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_11);
        (*this).__policy = __policy::__create::<SelectConstantClosure<Uint32T>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure<Uint32T>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<Uint32T>>()) as *mut SelectConstantClosure<Uint32T>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_12(
        this: *mut Self,
        __f: *mut SelectConstantClosure_2<Uint32T>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure_2<Uint32T>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_12);
        (*this).__policy = __policy::__create::<SelectConstantClosure_2<Uint32T>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure_2<Uint32T>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<Uint32T>>())
                    as *mut SelectConstantClosure_2<Uint32T>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_197(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn __call_func_emit_element_store_closure(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerEmitElementStoreClosure;
        __invoke_r::<
            *mut CodeStubAssemblerEmitElementStoreClosure,
            TNode<UintPtrT>,
            CodeStubAssemblerEmitElementStoreClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_emit_element_store_closure_2(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerEmitElementStoreClosure_2;
        __invoke_r::<
            *mut CodeStubAssemblerEmitElementStoreClosure_2,
            TNode<UintPtrT>,
            CodeStubAssemblerEmitElementStoreClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_13(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure<UintPtrT>;
        __invoke_r::<*mut SelectConstantClosure<UintPtrT>, TNode<UintPtrT>, SelectConstantClosure<UintPtrT>, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn __call_func_select_constant_closure_14(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SelectConstantClosure_2<UintPtrT>;
        __invoke_r::<*mut SelectConstantClosure_2<UintPtrT>, TNode<UintPtrT>, SelectConstantClosure_2<UintPtrT>, (), ()>(
            func,
        )
    }

    #[inline]
    pub unsafe fn construct_from_emit_element_store_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerEmitElementStoreClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerEmitElementStoreClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_emit_element_store_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerEmitElementStoreClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerEmitElementStoreClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerEmitElementStoreClosure>())
                    as *mut CodeStubAssemblerEmitElementStoreClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_emit_element_store_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerEmitElementStoreClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerEmitElementStoreClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_emit_element_store_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerEmitElementStoreClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerEmitElementStoreClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerEmitElementStoreClosure_2>())
                    as *mut CodeStubAssemblerEmitElementStoreClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_13(
        this: *mut Self,
        __f: *mut SelectConstantClosure<UintPtrT>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure<UintPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_13);
        (*this).__policy = __policy::__create::<SelectConstantClosure<UintPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure<UintPtrT>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<UintPtrT>>()) as *mut SelectConstantClosure<UintPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_14(
        this: *mut Self,
        __f: *mut SelectConstantClosure_2<UintPtrT>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SelectConstantClosure_2<UintPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_select_constant_closure_14);
        (*this).__policy = __policy::__create::<SelectConstantClosure_2<UintPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SelectConstantClosure_2<UintPtrT>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<UintPtrT>>())
                    as *mut SelectConstantClosure_2<UintPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> {
    #[inline]
    pub unsafe fn __call_func_run_lazy_lazy_js_any_closure(__buf: *const __policy_storage) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunLazy_Lazy_JSAny_Lambda;
        __invoke_r::<*mut RunLazy_Lazy_JSAny_Lambda, TNode<JSAny>, RunLazy_Lazy_JSAny_Lambda, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_call_receiver_is_null_or_undefined_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure,
            TNode<JSAny>,
            GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_call_receiver_is_not_null_or_undefined_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure,
            TNode<JSAny>,
            GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_call_receiver_is_any_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateCallReceiverIsAnyWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateCallReceiverIsAnyWithFeedbackImplClosure,
            TNode<JSAny>,
            GenerateCallReceiverIsAnyWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_call_receiver_closure_2(__buf: *const __policy_storage) -> TNode<JSAny> {
        let func = *(*__buf).__large() as *mut CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>;
        __invoke_r::<
            *mut CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>,
            TNode<JSAny>,
            CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_call_receiver_closure(__buf: *const __policy_storage) -> TNode<JSAny> {
        let func = *(*__buf).__large() as *mut CallReceiverClosure<CallTrampolineBaselineDescriptor>;
        __invoke_r::<
            *mut CallReceiverClosure<CallTrampolineBaselineDescriptor>,
            TNode<JSAny>,
            CallReceiverClosure<CallTrampolineBaselineDescriptor>,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_call_with_array_like_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GenerateCallWithArrayLikeWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateCallWithArrayLikeWithFeedbackImplClosure,
            TNode<JSAny>,
            GenerateCallWithArrayLikeWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_call_with_spread_baseline_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<JSAny> {
        let func = *(*__buf).__large() as *mut GenerateCallWithSpreadBaselineImplClosure;
        __invoke_r::<
            *mut GenerateCallWithSpreadBaselineImplClosure,
            TNode<JSAny>,
            GenerateCallWithSpreadBaselineImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_call_with_spread_with_feedback_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<JSAny> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenerateCallWithSpreadWithFeedbackImplClosure;
        __invoke_r::<
            *mut GenerateCallWithSpreadWithFeedbackImplClosure,
            TNode<JSAny>,
            GenerateCallWithSpreadWithFeedbackImplClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_get_result_value_for_hole_closure(__buf: *const __policy_storage) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerGetResultValueForHoleClosure_2;
        __invoke_r_ref_t_node::<CodeStubAssemblerGetResultValueForHoleClosure_2, JSAny, ReadOnly<Undefined>>(func)
    }

    #[inline]
    pub unsafe fn __call_func_get_result_value_for_hole_closure_2(__buf: *const __policy_storage) -> TNode<JSAny> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerGetResultValueForHoleClosure;
        __invoke_r::<
            *mut CodeStubAssemblerGetResultValueForHoleClosure,
            TNode<JSAny>,
            CodeStubAssemblerGetResultValueForHoleClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_call_iterator_next_closure(__buf: *const __policy_storage) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallIteratorNextClosure;
        __invoke_r_ref_js_any::<CallIteratorNextClosure>(func)
    }

    #[inline]
    pub unsafe fn __call_func_for_of_next_helper_closure(__buf: *const __policy_storage) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ForOfNextHelperClosure;
        __invoke_r_ref_js_any::<ForOfNextHelperClosure>(func)
    }

    #[inline]
    pub unsafe fn __call_func_call_js_with_spread_and_dispatch_closure(__buf: *const __policy_storage) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallJSWithSpreadAndDispatchClosure;
        __invoke_r_ref_js_any::<CallJSWithSpreadAndDispatchClosure>(func)
    }

    #[inline]
    pub unsafe fn __call_func_js_call_closure(__buf: *const __policy_storage) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSCallClosure;
        __invoke_r::<*mut JSCallClosure, TNode<JSAny>, JSCallClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_js_call_n_closure(__buf: *const __policy_storage) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSCallNClosure;
        __invoke_r::<*mut JSCallNClosure, TNode<JSAny>, JSCallNClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn construct_from_run_lazy_lazy_js_any_closure(this: *mut Self, __f: *mut RunLazy_Lazy_JSAny_Lambda) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RunLazy_Lazy_JSAny_Lambda>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_lazy_lazy_js_any_closure);
        (*this).__policy = __policy::__create::<RunLazy_Lazy_JSAny_Lambda>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunLazy_Lazy_JSAny_Lambda, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RunLazy_Lazy_JSAny_Lambda>()) as *mut RunLazy_Lazy_JSAny_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_call_receiver_is_null_or_undefined_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_call_receiver_is_null_or_undefined_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure>())
                    as *mut GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_call_receiver_is_not_null_or_undefined_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_generate_call_receiver_is_not_null_or_undefined_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure>())
                    as *mut GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_call_receiver_is_any_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateCallReceiverIsAnyWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateCallReceiverIsAnyWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_call_receiver_is_any_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateCallReceiverIsAnyWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateCallReceiverIsAnyWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateCallReceiverIsAnyWithFeedbackImplClosure>())
                    as *mut GenerateCallReceiverIsAnyWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_receiver_closure_2(
        this: *mut Self,
        __f: *mut CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_receiver_closure_2);
        (*this).__policy = __policy::__create::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>())
                    as *mut CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_receiver_closure(
        this: *mut Self,
        __f: *mut CallReceiverClosure<CallTrampolineBaselineDescriptor>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallReceiverClosure<CallTrampolineBaselineDescriptor>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_receiver_closure);
        (*this).__policy = __policy::__create::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CallReceiverClosure<CallTrampolineBaselineDescriptor>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>())
                    as *mut CallReceiverClosure<CallTrampolineBaselineDescriptor>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_call_with_array_like_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateCallWithArrayLikeWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateCallWithArrayLikeWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_call_with_array_like_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateCallWithArrayLikeWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateCallWithArrayLikeWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateCallWithArrayLikeWithFeedbackImplClosure>())
                    as *mut GenerateCallWithArrayLikeWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_call_with_spread_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateCallWithSpreadBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateCallWithSpreadBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_call_with_spread_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateCallWithSpreadBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateCallWithSpreadBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateCallWithSpreadBaselineImplClosure>())
                    as *mut GenerateCallWithSpreadBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_call_with_spread_with_feedback_impl_closure(
        this: *mut Self,
        __f: *mut GenerateCallWithSpreadWithFeedbackImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateCallWithSpreadWithFeedbackImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_call_with_spread_with_feedback_impl_closure);
        (*this).__policy = __policy::__create::<GenerateCallWithSpreadWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateCallWithSpreadWithFeedbackImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateCallWithSpreadWithFeedbackImplClosure>())
                    as *mut GenerateCallWithSpreadWithFeedbackImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_result_value_for_hole_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerGetResultValueForHoleClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerGetResultValueForHoleClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_get_result_value_for_hole_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerGetResultValueForHoleClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerGetResultValueForHoleClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerGetResultValueForHoleClosure_2>())
                    as *mut CodeStubAssemblerGetResultValueForHoleClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_result_value_for_hole_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerGetResultValueForHoleClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerGetResultValueForHoleClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_get_result_value_for_hole_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerGetResultValueForHoleClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerGetResultValueForHoleClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerGetResultValueForHoleClosure>())
                    as *mut CodeStubAssemblerGetResultValueForHoleClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_iterator_next_closure(this: *mut Self, __f: *mut CallIteratorNextClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallIteratorNextClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_iterator_next_closure);
        (*this).__policy = __policy::__create::<CallIteratorNextClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CallIteratorNextClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallIteratorNextClosure>()) as *mut CallIteratorNextClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_for_of_next_helper_closure(this: *mut Self, __f: *mut ForOfNextHelperClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ForOfNextHelperClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_for_of_next_helper_closure);
        (*this).__policy = __policy::__create::<ForOfNextHelperClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ForOfNextHelperClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ForOfNextHelperClosure>()) as *mut ForOfNextHelperClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_js_with_spread_and_dispatch_closure(
        this: *mut Self,
        __f: *mut CallJSWithSpreadAndDispatchClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallJSWithSpreadAndDispatchClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_js_with_spread_and_dispatch_closure);
        (*this).__policy = __policy::__create::<CallJSWithSpreadAndDispatchClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CallJSWithSpreadAndDispatchClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallJSWithSpreadAndDispatchClosure>())
                    as *mut CallJSWithSpreadAndDispatchClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_js_call_closure(this: *mut Self, __f: *mut JSCallClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_js_call_closure);
        (*this).__policy = __policy::__create::<JSCallClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCallClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<JSCallClosure>()) as *mut JSCallClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_js_call_n_closure(this: *mut Self, __f: *mut JSCallNClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallNClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_js_call_n_closure);
        (*this).__policy = __policy::__create::<JSCallNClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCallNClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<JSCallNClosure>()) as *mut JSCallNClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_126(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_101(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_199(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_95 {
    #[inline]
    pub unsafe fn __call_func_member_object(
        __buf: *const __policy_storage,
        __args: *mut ArrayBuiltinsAssembler,
        __args_2: TNode<Object>,
        __args_3: TNode<UintPtrT>,
    ) -> TNode<JSAny> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut rt::MemberFn;
        __invoke_r_js_any(func, __args, __args_2, __args_3)
    }

    pub unsafe fn __call_func_plain_member(
        p0: *const __policy_storage,
        p1: *mut ArrayBuiltinsAssembler,
        p2: *mut TNode<Object>,
        p3: *mut TNode<UintPtrT>,
    ) -> TNode<JSAny> {
        Self::__call_func_member_object(p0, p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn construct_from_member(this: *mut Self, __f: *mut rt::MemberFn) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_member(*__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_member);
        (*this).__policy = __policy::__create::<rt::MemberFn>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut rt::MemberFn, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<rt::MemberFn>()) as *mut rt::MemberFn, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_200(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> {
    #[inline]
    pub unsafe fn __call_func_generate_string_prototype_split_impl_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4;
        __invoke_r::<
            *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4,
            TNode<Number>,
            StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_string_prototype_split_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2;
        __invoke_r::<
            *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2,
            TNode<Number>,
            StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_to_number_inline_closure(__buf: *const __policy_storage) -> TNode<Number> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerToNumberInlineClosure_2;
        __invoke_r_ref_number::<CodeStubAssemblerToNumberInlineClosure_2>(func)
    }

    #[inline]
    pub unsafe fn __call_func_to_number_inline_closure_2(__buf: *const __policy_storage) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerToNumberInlineClosure;
        __invoke_r_ref_number::<CodeStubAssemblerToNumberInlineClosure>(func)
    }

    #[inline]
    pub unsafe fn __call_func_to_length_inline_closure(__buf: *const __policy_storage) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerToLengthInlineClosure;
        __invoke_r_ref_t_node::<CodeStubAssemblerToLengthInlineClosure, Number, Smi>(func)
    }

    #[inline]
    pub unsafe fn __call_func_to_length_inline_closure_2(__buf: *const __policy_storage) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerToLengthInlineClosure_2;
        __invoke_r_ref_number::<CodeStubAssemblerToLengthInlineClosure_2>(func)
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_split_impl_closure(
        this: *mut Self,
        __f: *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_string_prototype_split_impl_closure);
        (*this).__policy =
            __policy::__create::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4>())
                    as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_split_impl_closure_2(
        this: *mut Self,
        __f: *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_string_prototype_split_impl_closure_2);
        (*this).__policy =
            __policy::__create::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2>())
                    as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_number_inline_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerToNumberInlineClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerToNumberInlineClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_to_number_inline_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerToNumberInlineClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerToNumberInlineClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerToNumberInlineClosure_2>())
                    as *mut CodeStubAssemblerToNumberInlineClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_number_inline_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerToNumberInlineClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerToNumberInlineClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_to_number_inline_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerToNumberInlineClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerToNumberInlineClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerToNumberInlineClosure>())
                    as *mut CodeStubAssemblerToNumberInlineClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_length_inline_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerToLengthInlineClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerToLengthInlineClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_to_length_inline_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerToLengthInlineClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerToLengthInlineClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerToLengthInlineClosure>())
                    as *mut CodeStubAssemblerToLengthInlineClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_length_inline_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerToLengthInlineClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerToLengthInlineClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_to_length_inline_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerToLengthInlineClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerToLengthInlineClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerToLengthInlineClosure_2>())
                    as *mut CodeStubAssemblerToLengthInlineClosure_2,
                *__f,
            ) as *mut rt::c_void;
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
        Self::__call_func_smi_typed_code_assembler_variable::<
            UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>,
            { ADD_VALUE_INCREMENT },
        >(p0, *p1, p2, p3, p4)
    }

    pub unsafe fn __call_func_plain_increment_or_decrement_closure_smi_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TypedCodeAssemblerVariable<Smi>,
        p3: *mut CodeAssemblerLabel,
        p4: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Number> {
        Self::__call_func_smi_typed_code_assembler_variable::<
            UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>,
            { ADD_VALUE_DECREMENT },
        >(p0, *p1, p2, p3, p4)
    }

    pub unsafe fn __call_func_plain_negate_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TypedCodeAssemblerVariable<Smi>,
        p3: *mut CodeAssemblerLabel,
        p4: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Number> {
        Self::__call_func_smi_typed_code_assembler_variable::<UnaryOpAssemblerImplNegateClosure, 0>(p0, *p1, p2, p3, p4)
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure_6(
        this: *mut Self,
        __f: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_increment_or_decrement_closure_smi_2);
        (*this).__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>,
                >())
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure_5(
        this: *mut Self,
        __f: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_increment_or_decrement_closure_smi);
        (*this).__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>,
                >())
                    as *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_negate_closure_3(this: *mut Self, __f: *mut UnaryOpAssemblerImplNegateClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const UnaryOpAssemblerImplNegateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_negate_closure_smi);
        (*this).__policy = __policy::__create::<UnaryOpAssemblerImplNegateClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UnaryOpAssemblerImplNegateClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UnaryOpAssemblerImplNegateClosure>())
                    as *mut UnaryOpAssemblerImplNegateClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_202(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_98 {
    #[inline]
    pub unsafe fn __call_func_generate_construct_with_spread_baseline_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2;
        __invoke_r_ref_t_node::<
            ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2,
            Union<Undefined, FeedbackVector>,
            FeedbackVector,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_construct_with_spread_with_feedback_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2;
        __invoke_r_ref_t_node::<
            ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2,
            Union<Undefined, FeedbackVector>,
            FeedbackVector,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_construct_forward_all_args_baseline_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2;
        __invoke_r_ref_t_node::<
            ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2,
            Union<Undefined, FeedbackVector>,
            FeedbackVector,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_construct_forward_all_args_with_feedback_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2;
        __invoke_r_ref_t_node::<
            ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2,
            Union<Undefined, FeedbackVector>,
            FeedbackVector,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_construct_baseline_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2;
        __invoke_r_ref_t_node::<
            ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2,
            Union<Undefined, FeedbackVector>,
            FeedbackVector,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_generate_construct_with_feedback_impl_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2;
        __invoke_r_ref_t_node::<
            ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2,
            Union<Undefined, FeedbackVector>,
            FeedbackVector,
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_with_spread_baseline_impl_closure_2(
        this: *mut Self,
        __f: *mut ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_with_spread_baseline_impl_closure_2);
        (*this).__policy = __policy::__create::<
            ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2,
                >())
                    as *mut ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_with_spread_with_feedback_impl_closure_2(
        this: *mut Self,
        __f: *mut ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_with_spread_with_feedback_impl_closure_2);
        (*this).__policy = __policy::__create::<
            ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2>()) as *mut ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_forward_all_args_baseline_impl_closure_2(
        this: *mut Self,
        __f: *mut ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_forward_all_args_baseline_impl_closure_2);
        (*this).__policy = __policy::__create::<
            ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2>()) as *mut ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_forward_all_args_with_feedback_impl_closure_2(
        this: *mut Self,
        __f: *mut ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_forward_all_args_with_feedback_impl_closure_2);
        (*this).__policy = __policy::__create::<
            ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(rt::operator_new(size_of::<ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2>()) as *mut ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_baseline_impl_closure_2(
        this: *mut Self,
        __f: *mut ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_baseline_impl_closure_2);
        (*this).__policy = __policy::__create::<ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2>())
                    as *mut ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_with_feedback_impl_closure_2(
        this: *mut Self,
        __f: *mut ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_construct_with_feedback_impl_closure_2);
        (*this).__policy =
            __policy::__create::<ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2>())
                    as *mut ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_204(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> {
    #[inline]
    pub unsafe fn __call_func_tagged_to_word32_or_bigint_impl_closure(__buf: *const __policy_storage) -> V<Word32> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TaggedToWord32OrBigIntImplClosure;
        __invoke_r::<*mut TaggedToWord32OrBigIntImplClosure, V<Word32>, TaggedToWord32OrBigIntImplClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn construct_from_tagged_to_word32_or_bigint_impl_closure(
        this: *mut Self,
        __f: *mut TaggedToWord32OrBigIntImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TaggedToWord32OrBigIntImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_tagged_to_word32_or_bigint_impl_closure);
        (*this).__policy = __policy::__create::<TaggedToWord32OrBigIntImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TaggedToWord32OrBigIntImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TaggedToWord32OrBigIntImplClosure>())
                    as *mut TaggedToWord32OrBigIntImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_generate_string_prototype_replace_impl_closure(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure;
        __invoke_r_ref_void_2::<
            *mut StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure,
            StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_generate_string_prototype_match_all_impl_closure(__buf: *const __policy_storage) {
        let func =
            *(*__buf).__large() as *mut StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure;
        __invoke_r_ref_void_2::<
            *mut StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure,
            StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_generate_string_prototype_split_impl_closure_3(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure;
        __invoke_r_ref_void_2::<
            *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure,
            StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_branch_if_number_relational_comparison_closure(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure;
        __invoke_r_ref_void_2::<
            *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure,
            CodeStubAssemblerBranchIfNumberRelationalComparisonClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_branch_if_number_relational_comparison_closure_2(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2;
        __invoke_r_ref_void_2::<
            *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2,
            CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_branch_if_number_relational_comparison_closure_3(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3;
        __invoke_r_ref_void_2::<
            *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3,
            CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_branch_if_number_relational_comparison_closure_4(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4;
        __invoke_r_ref_void_2::<
            *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4,
            CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_branch_if_number_relational_comparison_closure_5(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5;
        __invoke_r_ref_void_2::<
            *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5,
            CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_branch_if_number_relational_comparison_closure_6(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6;
        __invoke_r_ref_void_2::<
            *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6,
            CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_branch_if_same_value_closure(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerBranchIfSameValueClosure;
        __invoke_r_ref_void_2::<
            *mut CodeStubAssemblerBranchIfSameValueClosure,
            CodeStubAssemblerBranchIfSameValueClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_branch_if_same_value_closure_2(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerBranchIfSameValueClosure_2;
        __invoke_r_ref_void_2::<
            *mut CodeStubAssemblerBranchIfSameValueClosure_2,
            CodeStubAssemblerBranchIfSameValueClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_branch_if_same_value_closure_3(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerBranchIfSameValueClosure_3;
        __invoke_r_ref_void_2::<
            *mut CodeStubAssemblerBranchIfSameValueClosure_3,
            CodeStubAssemblerBranchIfSameValueClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_extract_to_fixed_array_closure(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut ExtractToFixedArrayClosure<Smi>;
        __invoke_r_ref_void_2::<*mut ExtractToFixedArrayClosure<Smi>, ExtractToFixedArrayClosure<Smi>>(func);
    }

    #[inline]
    pub unsafe fn __call_func_extract_to_fixed_array_closure_2(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut ExtractToFixedArrayClosure<IntPtrT>;
        __invoke_r_ref_void_2::<*mut ExtractToFixedArrayClosure<IntPtrT>, ExtractToFixedArrayClosure<IntPtrT>>(func);
    }

    #[inline]
    pub unsafe fn __call_func_interpreter_assembler_closure(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut InterpreterAssemblerClosure;
        __invoke_r_ref_void_2::<*mut InterpreterAssemblerClosure, InterpreterAssemblerClosure>(func);
    }

    #[inline]
    pub unsafe fn __call_func_interpreter_assembler_closure_2(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut InterpreterAssemblerClosure_2;
        __invoke_r_ref_void_2::<*mut InterpreterAssemblerClosure_2, InterpreterAssemblerClosure_2>(func);
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_replace_impl_closure(
        this: *mut Self,
        __f: *mut StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_string_prototype_replace_impl_closure);
        (*this).__policy =
            __policy::__create::<StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure>())
                    as *mut StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_match_all_impl_closure(
        this: *mut Self,
        __f: *mut StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_string_prototype_match_all_impl_closure);
        (*this).__policy =
            __policy::__create::<StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure>())
                    as *mut StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_split_impl_closure_3(
        this: *mut Self,
        __f: *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_string_prototype_split_impl_closure_3);
        (*this).__policy = __policy::__create::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure>())
                    as *mut StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_branch_if_number_relational_comparison_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerBranchIfNumberRelationalComparisonClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_branch_if_number_relational_comparison_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure>())
                    as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_branch_if_number_relational_comparison_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_branch_if_number_relational_comparison_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2>())
                    as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_branch_if_number_relational_comparison_closure_3(
        this: *mut Self,
        __f: *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_branch_if_number_relational_comparison_closure_3);
        (*this).__policy = __policy::__create::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3>())
                    as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_branch_if_number_relational_comparison_closure_4(
        this: *mut Self,
        __f: *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_branch_if_number_relational_comparison_closure_4);
        (*this).__policy = __policy::__create::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4>())
                    as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_branch_if_number_relational_comparison_closure_5(
        this: *mut Self,
        __f: *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_branch_if_number_relational_comparison_closure_5);
        (*this).__policy = __policy::__create::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5>())
                    as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_branch_if_number_relational_comparison_closure_6(
        this: *mut Self,
        __f: *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_branch_if_number_relational_comparison_closure_6);
        (*this).__policy = __policy::__create::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6>())
                    as *mut CodeStubAssemblerBranchIfNumberRelationalComparisonClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_branch_if_same_value_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerBranchIfSameValueClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerBranchIfSameValueClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_branch_if_same_value_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerBranchIfSameValueClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerBranchIfSameValueClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerBranchIfSameValueClosure>())
                    as *mut CodeStubAssemblerBranchIfSameValueClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_branch_if_same_value_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerBranchIfSameValueClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerBranchIfSameValueClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_branch_if_same_value_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerBranchIfSameValueClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerBranchIfSameValueClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerBranchIfSameValueClosure_2>())
                    as *mut CodeStubAssemblerBranchIfSameValueClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_branch_if_same_value_closure_3(
        this: *mut Self,
        __f: *mut CodeStubAssemblerBranchIfSameValueClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerBranchIfSameValueClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_branch_if_same_value_closure_3);
        (*this).__policy = __policy::__create::<CodeStubAssemblerBranchIfSameValueClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerBranchIfSameValueClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerBranchIfSameValueClosure_3>())
                    as *mut CodeStubAssemblerBranchIfSameValueClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_extract_to_fixed_array_closure(
        this: *mut Self,
        __f: *mut ExtractToFixedArrayClosure<Smi>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ExtractToFixedArrayClosure<Smi>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_extract_to_fixed_array_closure);
        (*this).__policy = __policy::__create::<ExtractToFixedArrayClosure<Smi>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ExtractToFixedArrayClosure<Smi>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ExtractToFixedArrayClosure<Smi>>()) as *mut ExtractToFixedArrayClosure<Smi>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_extract_to_fixed_array_closure_2(
        this: *mut Self,
        __f: *mut ExtractToFixedArrayClosure<IntPtrT>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ExtractToFixedArrayClosure<IntPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_extract_to_fixed_array_closure_2);
        (*this).__policy = __policy::__create::<ExtractToFixedArrayClosure<IntPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ExtractToFixedArrayClosure<IntPtrT>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ExtractToFixedArrayClosure<IntPtrT>>())
                    as *mut ExtractToFixedArrayClosure<IntPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_interpreter_assembler_closure(this: *mut Self, __f: *mut InterpreterAssemblerClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InterpreterAssemblerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_interpreter_assembler_closure);
        (*this).__policy = __policy::__create::<InterpreterAssemblerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InterpreterAssemblerClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InterpreterAssemblerClosure>()) as *mut InterpreterAssemblerClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_interpreter_assembler_closure_2(
        this: *mut Self,
        __f: *mut InterpreterAssemblerClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InterpreterAssemblerClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_interpreter_assembler_closure_2);
        (*this).__policy = __policy::__create::<InterpreterAssemblerClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InterpreterAssemblerClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InterpreterAssemblerClosure_2>()) as *mut InterpreterAssemblerClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut MetaTableAccessor)> {
    #[inline]
    pub unsafe fn __call_func_load_swiss_name_dictionary_number_of_elements_closure(
        __buf: *const __policy_storage,
        __args: *mut MetaTableAccessor,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut LoadSwissNameDictionaryNumberOfElementsClosure;
        __invoke_r_void::<
            *mut LoadSwissNameDictionaryNumberOfElementsClosure,
            *mut MetaTableAccessor,
            LoadSwissNameDictionaryNumberOfElementsClosure,
            *mut MetaTableAccessor,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_load_swiss_name_dictionary_number_of_deleted_elements_closure(
        __buf: *const __policy_storage,
        __args: *mut MetaTableAccessor,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LoadSwissNameDictionaryNumberOfDeletedElementsClosure;
        __invoke_r_void::<
            *mut LoadSwissNameDictionaryNumberOfDeletedElementsClosure,
            *mut MetaTableAccessor,
            LoadSwissNameDictionaryNumberOfDeletedElementsClosure,
            *mut MetaTableAccessor,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_store_swiss_name_dictionary_enum_to_entry_mapping_closure(
        __buf: *const __policy_storage,
        __args: *mut MetaTableAccessor,
    ) {
        let func = *(*__buf).__large() as *mut StoreSwissNameDictionaryEnumToEntryMappingClosure;
        __invoke_r_void::<
            *mut StoreSwissNameDictionaryEnumToEntryMappingClosure,
            *mut MetaTableAccessor,
            StoreSwissNameDictionaryEnumToEntryMappingClosure,
            *mut MetaTableAccessor,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_swiss_name_dictionary_increase_element_count_or_bailout_closure(
        __buf: *const __policy_storage,
        __args: *mut MetaTableAccessor,
    ) {
        let func = *(*__buf).__large() as *mut SwissNameDictionaryIncreaseElementCountOrBailoutClosure;
        __invoke_r_void::<
            *mut SwissNameDictionaryIncreaseElementCountOrBailoutClosure,
            *mut MetaTableAccessor,
            SwissNameDictionaryIncreaseElementCountOrBailoutClosure,
            *mut MetaTableAccessor,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_swiss_name_dictionary_update_counts_for_deletion_closure(
        __buf: *const __policy_storage,
        __args: *mut MetaTableAccessor,
    ) {
        let func = *(*__buf).__large() as *mut SwissNameDictionaryUpdateCountsForDeletionClosure;
        __invoke_r_void::<
            *mut SwissNameDictionaryUpdateCountsForDeletionClosure,
            *mut MetaTableAccessor,
            SwissNameDictionaryUpdateCountsForDeletionClosure,
            *mut MetaTableAccessor,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_allocate_swiss_name_dictionary_with_capacity_closure(
        __buf: *const __policy_storage,
        __args: *mut MetaTableAccessor,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure;
        __invoke_r_void::<
            *mut CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure,
            *mut MetaTableAccessor,
            CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure,
            *mut MetaTableAccessor,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_load_swiss_name_dictionary_number_of_elements_closure(
        this: *mut Self,
        __f: *mut LoadSwissNameDictionaryNumberOfElementsClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const LoadSwissNameDictionaryNumberOfElementsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_swiss_name_dictionary_number_of_elements_closure);
        (*this).__policy = __policy::__create::<LoadSwissNameDictionaryNumberOfElementsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut LoadSwissNameDictionaryNumberOfElementsClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LoadSwissNameDictionaryNumberOfElementsClosure>())
                    as *mut LoadSwissNameDictionaryNumberOfElementsClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_swiss_name_dictionary_number_of_deleted_elements_closure(
        this: *mut Self,
        __f: *mut LoadSwissNameDictionaryNumberOfDeletedElementsClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const LoadSwissNameDictionaryNumberOfDeletedElementsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_load_swiss_name_dictionary_number_of_deleted_elements_closure);
        (*this).__policy = __policy::__create::<LoadSwissNameDictionaryNumberOfDeletedElementsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut LoadSwissNameDictionaryNumberOfDeletedElementsClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LoadSwissNameDictionaryNumberOfDeletedElementsClosure>())
                    as *mut LoadSwissNameDictionaryNumberOfDeletedElementsClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_store_swiss_name_dictionary_enum_to_entry_mapping_closure(
        this: *mut Self,
        __f: *mut StoreSwissNameDictionaryEnumToEntryMappingClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StoreSwissNameDictionaryEnumToEntryMappingClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_store_swiss_name_dictionary_enum_to_entry_mapping_closure);
        (*this).__policy = __policy::__create::<StoreSwissNameDictionaryEnumToEntryMappingClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StoreSwissNameDictionaryEnumToEntryMappingClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StoreSwissNameDictionaryEnumToEntryMappingClosure>())
                    as *mut StoreSwissNameDictionaryEnumToEntryMappingClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_swiss_name_dictionary_increase_element_count_or_bailout_closure(
        this: *mut Self,
        __f: *mut SwissNameDictionaryIncreaseElementCountOrBailoutClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SwissNameDictionaryIncreaseElementCountOrBailoutClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_swiss_name_dictionary_increase_element_count_or_bailout_closure);
        (*this).__policy = __policy::__create::<SwissNameDictionaryIncreaseElementCountOrBailoutClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut SwissNameDictionaryIncreaseElementCountOrBailoutClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SwissNameDictionaryIncreaseElementCountOrBailoutClosure>())
                    as *mut SwissNameDictionaryIncreaseElementCountOrBailoutClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_swiss_name_dictionary_update_counts_for_deletion_closure(
        this: *mut Self,
        __f: *mut SwissNameDictionaryUpdateCountsForDeletionClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SwissNameDictionaryUpdateCountsForDeletionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_swiss_name_dictionary_update_counts_for_deletion_closure);
        (*this).__policy = __policy::__create::<SwissNameDictionaryUpdateCountsForDeletionClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SwissNameDictionaryUpdateCountsForDeletionClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SwissNameDictionaryUpdateCountsForDeletionClosure>())
                    as *mut SwissNameDictionaryUpdateCountsForDeletionClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_allocate_swiss_name_dictionary_with_capacity_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_allocate_swiss_name_dictionary_with_capacity_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure>())
                    as *mut CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_152(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_245(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut ArrayBuiltinsAssembler)> {
    #[inline]
    pub unsafe fn __call_func_member(__buf: *const __policy_storage, __args: *mut ArrayBuiltinsAssembler) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut rt::MemberFn;
        type_traits::__invoke_r_void(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_member_2(this: *mut Self, __f: *mut rt::MemberFn) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_member(*__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_member);
        (*this).__policy = __policy::__create_member();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut rt::MemberFn, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<rt::MemberFn>()) as *mut rt::MemberFn, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_247(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle<Code>)> {
    pub unsafe fn __call_func_plain_setup_builtins_internal_closure(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle<Code>,
    ) {
        Self::__call_func_5::<Builtin, Handle<Code>, SetupBuiltinsInternalClosure>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_setup_builtins_internal_closure(
        this: *mut Self,
        __f: *mut SetupBuiltinsInternalClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SetupBuiltinsInternalClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_setup_builtins_internal_closure);
        (*this).__policy = __policy::__create::<SetupBuiltinsInternalClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SetupBuiltinsInternalClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SetupBuiltinsInternalClosure>()) as *mut SetupBuiltinsInternalClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8)> {
    pub unsafe fn __call_func_plain_generate_store_fast_element_ic_closure(p0: *const __policy_storage, p1: u8) {
        Self::__call_func_3::<ElementsKind, GenerateStoreFastElementICClosure, ElementsKind, ()>(
            p0,
            ElementsKind::from_raw(p1),
        )
    }

    #[inline]
    pub unsafe fn construct_from_generate_store_fast_element_ic_closure(
        this: *mut Self,
        __f: *mut GenerateStoreFastElementICClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateStoreFastElementICClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_store_fast_element_ic_closure);
        (*this).__policy = __policy::__create::<GenerateStoreFastElementICClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateStoreFastElementICClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateStoreFastElementICClosure>())
                    as *mut GenerateStoreFastElementICClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_249(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_elements_kind(this: *const Self, __args: ElementsKind) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args as u8);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8, i32, i32)> {
    pub unsafe fn __call_func_plain_get_typed_array_element_size_closure(
        p0: *const __policy_storage,
        p1: u8,
        p2: i32,
        p3: i32,
    ) {
        Self::__call_func_6::<ElementsKind, i32, i32, GetTypedArrayElementSizeClosure>(
            p0,
            ElementsKind::from_raw(p1),
            p2,
            p3,
        )
    }

    pub unsafe fn __call_func_plain_get_typed_array_elements_info_closure(
        p0: *const __policy_storage,
        p1: u8,
        p2: i32,
        p3: i32,
    ) {
        Self::__call_func_6::<ElementsKind, i32, i32, GetTypedArrayElementsInfoClosure>(
            p0,
            ElementsKind::from_raw(p1),
            p2,
            p3,
        )
    }

    pub unsafe fn __call_func_plain_get_default_constructor_closure(
        p0: *const __policy_storage,
        p1: u8,
        p2: i32,
        p3: i32,
    ) {
        Self::__call_func_6::<ElementsKind, i32, i32, GetDefaultConstructorClosure>(
            p0,
            ElementsKind::from_raw(p1),
            p2,
            p3,
        )
    }

    #[inline]
    pub unsafe fn construct_from_get_typed_array_element_size_closure(
        this: *mut Self,
        __f: *mut GetTypedArrayElementSizeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetTypedArrayElementSizeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_get_typed_array_element_size_closure);
        (*this).__policy = __policy::__create::<GetTypedArrayElementSizeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetTypedArrayElementSizeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetTypedArrayElementSizeClosure>()) as *mut GetTypedArrayElementSizeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_typed_array_elements_info_closure(
        this: *mut Self,
        __f: *mut GetTypedArrayElementsInfoClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetTypedArrayElementsInfoClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_get_typed_array_elements_info_closure);
        (*this).__policy = __policy::__create::<GetTypedArrayElementsInfoClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetTypedArrayElementsInfoClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetTypedArrayElementsInfoClosure>())
                    as *mut GetTypedArrayElementsInfoClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_default_constructor_closure(
        this: *mut Self,
        __f: *mut GetDefaultConstructorClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetDefaultConstructorClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_get_default_constructor_closure);
        (*this).__policy = __policy::__create::<GetDefaultConstructorClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetDefaultConstructorClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetDefaultConstructorClosure>()) as *mut GetDefaultConstructorClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_250(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_elements_kind_i32(this: *const Self, __args: ElementsKind, __args_2: i32, __args_3: i32) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args as u8, __args_2, __args_3);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8, u8)> {
    pub unsafe fn __call_func_plain_generate_elements_transition_and_store_closure(
        p0: *const __policy_storage,
        p1: u8,
        p2: u8,
    ) {
        Self::__call_func_7::<ElementsKind, ElementsKind, GenerateElementsTransitionAndStoreClosure>(
            p0,
            ElementsKind::from_raw(p1),
            ElementsKind::from_raw(p2),
        )
    }

    #[inline]
    pub unsafe fn construct_from_generate_elements_transition_and_store_closure(
        this: *mut Self,
        __f: *mut GenerateElementsTransitionAndStoreClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateElementsTransitionAndStoreClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_elements_transition_and_store_closure);
        (*this).__policy = __policy::__create::<GenerateElementsTransitionAndStoreClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateElementsTransitionAndStoreClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateElementsTransitionAndStoreClosure>())
                    as *mut GenerateElementsTransitionAndStoreClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_251(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_elements_kind_elements_kind(this: *const Self, __args: ElementsKind, __args_2: ElementsKind) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args as u8, __args_2 as u8);
    }
}

impl __policy_func_106 {
    pub unsafe fn __call_func_plain_generate_weak_collection_set_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<EphemeronHashTable>,
        p2: *mut TNode<IntPtrT>,
        p3: *mut TNode<JSAny>,
    ) {
        Self::__call_func_6::<
            TNode<EphemeronHashTable>,
            TNode<IntPtrT>,
            TNode<JSAny>,
            GenerateWeakCollectionSetImplClosure,
        >(p0, *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_generate_weak_map_prototype_get_or_insert_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<EphemeronHashTable>,
        p2: *mut TNode<IntPtrT>,
        p3: *mut TNode<JSAny>,
    ) {
        Self::__call_func_6::<
            TNode<EphemeronHashTable>,
            TNode<IntPtrT>,
            TNode<JSAny>,
            GenerateWeakMapPrototypeGetOrInsertImplClosure,
        >(p0, *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn construct_from_generate_weak_collection_set_impl_closure(
        this: *mut Self,
        __f: *mut GenerateWeakCollectionSetImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateWeakCollectionSetImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_weak_collection_set_impl_closure);
        (*this).__policy = __policy::__create::<GenerateWeakCollectionSetImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateWeakCollectionSetImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateWeakCollectionSetImplClosure>())
                    as *mut GenerateWeakCollectionSetImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_weak_map_prototype_get_or_insert_impl_closure(
        this: *mut Self,
        __f: *mut GenerateWeakMapPrototypeGetOrInsertImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateWeakMapPrototypeGetOrInsertImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_weak_map_prototype_get_or_insert_impl_closure);
        (*this).__policy = __policy::__create::<GenerateWeakMapPrototypeGetOrInsertImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateWeakMapPrototypeGetOrInsertImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateWeakMapPrototypeGetOrInsertImplClosure>())
                    as *mut GenerateWeakMapPrototypeGetOrInsertImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_259(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_107 {
    pub unsafe fn __call_func_plain_fill_property_array_with_undefined_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<TNode<HeapObject>, TNode<IntPtrT>, FillPropertyArrayWithUndefinedClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<TNode<HeapObject>, TNode<IntPtrT>, CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>(
            p0, *p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<TNode<HeapObject>, TNode<IntPtrT>, CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>(
            p0, *p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_3(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<TNode<HeapObject>, TNode<IntPtrT>, CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>(
            p0, *p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_4(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<
            TNode<HeapObject>,
            TNode<IntPtrT>,
            CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_5(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<TNode<HeapObject>, TNode<IntPtrT>, CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>(
            p0, *p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_6(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<
            TNode<HeapObject>,
            TNode<IntPtrT>,
            CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_move_elements_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<TNode<HeapObject>, TNode<IntPtrT>, MoveElementsClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_copy_elements_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_7::<TNode<HeapObject>, TNode<IntPtrT>, CopyElementsClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_copy_property_array_values_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_7::<TNode<HeapObject>, TNode<IntPtrT>, CopyPropertyArrayValuesClosure>(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_fill_property_array_with_undefined_closure(
        this: *mut Self,
        __f: *mut FillPropertyArrayWithUndefinedClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FillPropertyArrayWithUndefinedClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fill_property_array_with_undefined_closure);
        (*this).__policy = __policy::__create::<FillPropertyArrayWithUndefinedClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FillPropertyArrayWithUndefinedClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FillPropertyArrayWithUndefinedClosure>())
                    as *mut FillPropertyArrayWithUndefinedClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>())
                    as *mut CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>())
                    as *mut CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_3(
        this: *mut Self,
        __f: *mut CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_4);
        (*this).__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>())
                    as *mut CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_4(
        this: *mut Self,
        __f: *mut CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_3);
        (*this).__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>())
                    as *mut CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_5(
        this: *mut Self,
        __f: *mut CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_6);
        (*this).__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>())
                    as *mut CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_6(
        this: *mut Self,
        __f: *mut CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_5);
        (*this).__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>())
                    as *mut CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_move_elements_closure(this: *mut Self, __f: *mut MoveElementsClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MoveElementsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_move_elements_closure);
        (*this).__policy = __policy::__create::<MoveElementsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut MoveElementsClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<MoveElementsClosure>()) as *mut MoveElementsClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_elements_closure(this: *mut Self, __f: *mut CopyElementsClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CopyElementsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_copy_elements_closure);
        (*this).__policy = __policy::__create::<CopyElementsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CopyElementsClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<CopyElementsClosure>()) as *mut CopyElementsClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_property_array_values_closure(
        this: *mut Self,
        __f: *mut CopyPropertyArrayValuesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CopyPropertyArrayValuesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_copy_property_array_values_closure);
        (*this).__policy = __policy::__create::<CopyPropertyArrayValuesClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CopyPropertyArrayValuesClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CopyPropertyArrayValuesClosure>()) as *mut CopyPropertyArrayValuesClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_260(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> {
    pub unsafe fn __call_func_plain_clone_elements_of_fixed_array_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, CloneElementsOfFixedArrayClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_create_object_from_slow_boilerplate_helper_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<
            TNode<IntPtrT>,
            GenerateCreateObjectFromSlowBoilerplateHelperImplClosure,
            TNode<IntPtrT>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_add_constructor_entries_from_fast_js_array_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<
            TNode<IntPtrT>,
            BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure,
            TNode<IntPtrT>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_add_constructor_entries_from_fast_js_array_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<
            TNode<IntPtrT>,
            BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2,
            TNode<IntPtrT>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_add_constructor_entries_from_set_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, AddConstructorEntriesFromSetClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_fast_new_function_context_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<
            TNode<IntPtrT>,
            ConstructorBuiltinsAssemblerFastNewFunctionContextClosure,
            TNode<IntPtrT>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_fast_new_function_context_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<
            TNode<IntPtrT>,
            ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2,
            TNode<IntPtrT>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_create_shallow_object_literal_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, CreateShallowObjectLiteralClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_copy_mutable_heap_numbers_in_object_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_move::<CopyMutableHeapNumbersInObjectClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_suspend_generator_baseline_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<
            TNode<IntPtrT>,
            SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure,
            TNode<IntPtrT>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_suspend_generator_baseline_impl_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<
            TNode<IntPtrT>,
            SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2,
            TNode<IntPtrT>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_resume_generator_baseline_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, GenerateResumeGeneratorBaselineImplClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_set_or_copy_data_properties_closure_int_ptr_t(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<
            TNode<IntPtrT>,
            SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3,
            TNode<IntPtrT>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_to_lower_case_impl_closure(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_3::<TNode<IntPtrT>, ToLowerCaseImplClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_regexp_exec_internal_batched_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, RegExpExecInternalBatchedClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_regexp_match_global_closure_int_ptr_t(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_move::<RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2>(p0, *p1)
    }

    #[inline]
    pub unsafe fn __call_func_regexp_replace_global_simple_string_closure(
        __buf: *const __policy_storage,
        __args: TNode<IntPtrT>,
    ) {
    }

    pub unsafe fn __call_func_plain_regexp_replace_global_simple_string_closure_int_ptr_t(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_regexp_replace_global_simple_string_closure(p0, *p1)
    }

    pub unsafe fn __call_func_plain_initialize_match_info_from_registers_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, InitializeMatchInfoFromRegistersClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_call_wrapped_function_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, GenerateCallWrappedFunctionImplClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_string_to_array_closure(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_3::<TNode<IntPtrT>, StringBuiltinsAssemblerStringToArrayClosure_3, TNode<IntPtrT>, ()>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_copy_string_characters_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, CopyStringCharactersClosure<String>, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_copy_string_characters_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, CopyStringCharactersClosure<RawPtrT>, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_alloc_and_copy_string_characters_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, AllocAndCopyStringCharactersClosure<String>, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_alloc_and_copy_string_characters_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, AllocAndCopyStringCharactersClosure<RawPtrT>, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_fast_clone_js_object_closure(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_3::<TNode<IntPtrT>, FastCloneJSObjectClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_fast_clone_js_object_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, FastCloneJSObjectClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_lookup_linear_closure(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_3::<TNode<IntPtrT>, LookupLinearClosure<DescriptorArray>, TNode<IntPtrT>, DescriptorArray>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_lookup_linear_closure_2(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_3::<TNode<IntPtrT>, LookupLinearClosure<TransitionArray>, TNode<IntPtrT>, WeakFixedArray>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_for_each_enumerable_own_property_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, CodeStubAssemblerForEachEnumerableOwnPropertyClosure_2, TNode<IntPtrT>, ()>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_build_fast_array_for_each_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_move::<BuildFastArrayForEachClosure<IntPtrT>>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_build_fast_array_for_each_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_move::<BuildFastArrayForEachClosure<Smi>>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_initialize_fields_with_root_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, InitializeFieldsWithRootClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_allocate_swiss_name_dictionary_with_capacity_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_move::<CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure_2>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_copy_swiss_name_dictionary_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, CodeStubAssemblerCopySwissNameDictionaryClosure, TNode<IntPtrT>, ()>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_copy_swiss_name_dictionary_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, CodeStubAssemblerCopySwissNameDictionaryClosure_2, TNode<IntPtrT>, ()>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_allocate_array_list_closure(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_3::<TNode<IntPtrT>, AllocateArrayListClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_store_fields_no_write_barrier_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_move::<StoreFieldsNoWriteBarrierClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_copy_range_closure_2(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_3::<TNode<IntPtrT>, CopyRangeClosureSmi, TNode<IntPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_copy_range_closure(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_3::<TNode<IntPtrT>, CopyRangeClosureObject, TNode<IntPtrT>, ()>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_clone_elements_of_fixed_array_closure(
        this: *mut Self,
        __f: *mut CloneElementsOfFixedArrayClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CloneElementsOfFixedArrayClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_clone_elements_of_fixed_array_closure);
        (*this).__policy = __policy::__create::<CloneElementsOfFixedArrayClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CloneElementsOfFixedArrayClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CloneElementsOfFixedArrayClosure>())
                    as *mut CloneElementsOfFixedArrayClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_create_object_from_slow_boilerplate_helper_impl_closure(
        this: *mut Self,
        __f: *mut GenerateCreateObjectFromSlowBoilerplateHelperImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_create_object_from_slow_boilerplate_helper_impl_closure);
        (*this).__policy = __policy::__create::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateCreateObjectFromSlowBoilerplateHelperImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>())
                    as *mut GenerateCreateObjectFromSlowBoilerplateHelperImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_constructor_entries_from_fast_js_array_closure(
        this: *mut Self,
        __f: *mut BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_add_constructor_entries_from_fast_js_array_closure);
        (*this).__policy = __policy::__create::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>())
                    as *mut BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_constructor_entries_from_fast_js_array_closure_2(
        this: *mut Self,
        __f: *mut BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_add_constructor_entries_from_fast_js_array_closure_2);
        (*this).__policy =
            __policy::__create::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>())
                    as *mut BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_constructor_entries_from_set_closure(
        this: *mut Self,
        __f: *mut AddConstructorEntriesFromSetClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddConstructorEntriesFromSetClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_add_constructor_entries_from_set_closure);
        (*this).__policy = __policy::__create::<AddConstructorEntriesFromSetClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddConstructorEntriesFromSetClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AddConstructorEntriesFromSetClosure>())
                    as *mut AddConstructorEntriesFromSetClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fast_new_function_context_closure(
        this: *mut Self,
        __f: *mut ConstructorBuiltinsAssemblerFastNewFunctionContextClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ConstructorBuiltinsAssemblerFastNewFunctionContextClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fast_new_function_context_closure);
        (*this).__policy = __policy::__create::<ConstructorBuiltinsAssemblerFastNewFunctionContextClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ConstructorBuiltinsAssemblerFastNewFunctionContextClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ConstructorBuiltinsAssemblerFastNewFunctionContextClosure>())
                    as *mut ConstructorBuiltinsAssemblerFastNewFunctionContextClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fast_new_function_context_closure_2(
        this: *mut Self,
        __f: *mut ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fast_new_function_context_closure_2);
        (*this).__policy = __policy::__create::<ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2>())
                    as *mut ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_shallow_object_literal_closure(
        this: *mut Self,
        __f: *mut CreateShallowObjectLiteralClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CreateShallowObjectLiteralClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_create_shallow_object_literal_closure);
        (*this).__policy = __policy::__create::<CreateShallowObjectLiteralClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CreateShallowObjectLiteralClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CreateShallowObjectLiteralClosure>())
                    as *mut CreateShallowObjectLiteralClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_mutable_heap_numbers_in_object_closure(
        this: *mut Self,
        __f: *mut CopyMutableHeapNumbersInObjectClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CopyMutableHeapNumbersInObjectClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_copy_mutable_heap_numbers_in_object_closure);
        (*this).__policy = __policy::__create::<CopyMutableHeapNumbersInObjectClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CopyMutableHeapNumbersInObjectClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CopyMutableHeapNumbersInObjectClosure>())
                    as *mut CopyMutableHeapNumbersInObjectClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_suspend_generator_baseline_impl_closure(
        this: *mut Self,
        __f: *mut SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_suspend_generator_baseline_impl_closure);
        (*this).__policy =
            __policy::__create::<SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure>(),
                ) as *mut SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_suspend_generator_baseline_impl_closure_2(
        this: *mut Self,
        __f: *mut SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_suspend_generator_baseline_impl_closure_2);
        (*this).__policy =
            __policy::__create::<SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2,
                >())
                    as *mut SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_resume_generator_baseline_impl_closure(
        this: *mut Self,
        __f: *mut GenerateResumeGeneratorBaselineImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateResumeGeneratorBaselineImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_resume_generator_baseline_impl_closure);
        (*this).__policy = __policy::__create::<GenerateResumeGeneratorBaselineImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateResumeGeneratorBaselineImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateResumeGeneratorBaselineImplClosure>())
                    as *mut GenerateResumeGeneratorBaselineImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_or_copy_data_properties_closure(
        this: *mut Self,
        __f: *mut SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_set_or_copy_data_properties_closure_int_ptr_t);
        (*this).__policy = __policy::__create::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3>())
                    as *mut SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_lower_case_impl_closure(this: *mut Self, __f: *mut ToLowerCaseImplClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToLowerCaseImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_lower_case_impl_closure);
        (*this).__policy = __policy::__create::<ToLowerCaseImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ToLowerCaseImplClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ToLowerCaseImplClosure>()) as *mut ToLowerCaseImplClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_exec_internal_batched_closure(
        this: *mut Self,
        __f: *mut RegExpExecInternalBatchedClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpExecInternalBatchedClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_regexp_exec_internal_batched_closure);
        (*this).__policy = __policy::__create::<RegExpExecInternalBatchedClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegExpExecInternalBatchedClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpExecInternalBatchedClosure>())
                    as *mut RegExpExecInternalBatchedClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_match_global_closure(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_regexp_match_global_closure_int_ptr_t);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2>())
                    as *mut RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_replace_global_simple_string_closure(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_regexp_replace_global_simple_string_closure_int_ptr_t);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure_2;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_initialize_match_info_from_registers_closure(
        this: *mut Self,
        __f: *mut InitializeMatchInfoFromRegistersClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InitializeMatchInfoFromRegistersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_initialize_match_info_from_registers_closure);
        (*this).__policy = __policy::__create::<InitializeMatchInfoFromRegistersClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InitializeMatchInfoFromRegistersClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InitializeMatchInfoFromRegistersClosure>())
                    as *mut InitializeMatchInfoFromRegistersClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_call_wrapped_function_impl_closure(
        this: *mut Self,
        __f: *mut GenerateCallWrappedFunctionImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateCallWrappedFunctionImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_call_wrapped_function_impl_closure);
        (*this).__policy = __policy::__create::<GenerateCallWrappedFunctionImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateCallWrappedFunctionImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateCallWrappedFunctionImplClosure>())
                    as *mut GenerateCallWrappedFunctionImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_string_to_array_closure_3(
        this: *mut Self,
        __f: *mut StringBuiltinsAssemblerStringToArrayClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringBuiltinsAssemblerStringToArrayClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_string_to_array_closure);
        (*this).__policy = __policy::__create::<StringBuiltinsAssemblerStringToArrayClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StringBuiltinsAssemblerStringToArrayClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringBuiltinsAssemblerStringToArrayClosure_3>())
                    as *mut StringBuiltinsAssemblerStringToArrayClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_string_characters_closure_2(
        this: *mut Self,
        __f: *mut CopyStringCharactersClosure<RawPtrT>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CopyStringCharactersClosure<RawPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_copy_string_characters_closure);
        (*this).__policy = __policy::__create::<CopyStringCharactersClosure<RawPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CopyStringCharactersClosure<RawPtrT>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CopyStringCharactersClosure<RawPtrT>>())
                    as *mut CopyStringCharactersClosure<RawPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_string_characters_closure(
        this: *mut Self,
        __f: *mut CopyStringCharactersClosure<String>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CopyStringCharactersClosure<String>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_copy_string_characters_closure_2);
        (*this).__policy = __policy::__create::<CopyStringCharactersClosure<String>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CopyStringCharactersClosure<String>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CopyStringCharactersClosure<String>>())
                    as *mut CopyStringCharactersClosure<String>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_alloc_and_copy_string_characters_closure(
        this: *mut Self,
        __f: *mut AllocAndCopyStringCharactersClosure<String>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AllocAndCopyStringCharactersClosure<String>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_alloc_and_copy_string_characters_closure_2);
        (*this).__policy = __policy::__create::<AllocAndCopyStringCharactersClosure<String>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AllocAndCopyStringCharactersClosure<String>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AllocAndCopyStringCharactersClosure<String>>())
                    as *mut AllocAndCopyStringCharactersClosure<String>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_alloc_and_copy_string_characters_closure_2(
        this: *mut Self,
        __f: *mut AllocAndCopyStringCharactersClosure<RawPtrT>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AllocAndCopyStringCharactersClosure<RawPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_alloc_and_copy_string_characters_closure);
        (*this).__policy = __policy::__create::<AllocAndCopyStringCharactersClosure<RawPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AllocAndCopyStringCharactersClosure<RawPtrT>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AllocAndCopyStringCharactersClosure<RawPtrT>>())
                    as *mut AllocAndCopyStringCharactersClosure<RawPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fast_clone_js_object_closure_2(this: *mut Self, __f: *mut FastCloneJSObjectClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FastCloneJSObjectClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fast_clone_js_object_closure);
        (*this).__policy = __policy::__create_fast_clone_js_object_closure();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FastCloneJSObjectClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FastCloneJSObjectClosure>()) as *mut FastCloneJSObjectClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fast_clone_js_object_closure(this: *mut Self, __f: *mut FastCloneJSObjectClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FastCloneJSObjectClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fast_clone_js_object_closure_2);
        (*this).__policy = __policy::__create::<FastCloneJSObjectClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FastCloneJSObjectClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FastCloneJSObjectClosure>()) as *mut FastCloneJSObjectClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_lookup_linear_closure_2(
        this: *mut Self,
        __f: *mut LookupLinearClosure<TransitionArray>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const LookupLinearClosure<TransitionArray>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_lookup_linear_closure_2);
        (*this).__policy = __policy::__create::<LookupLinearClosure<TransitionArray>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut LookupLinearClosure<TransitionArray>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LookupLinearClosure<TransitionArray>>())
                    as *mut LookupLinearClosure<TransitionArray>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_lookup_linear_closure(
        this: *mut Self,
        __f: *mut LookupLinearClosure<DescriptorArray>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const LookupLinearClosure<DescriptorArray>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_lookup_linear_closure);
        (*this).__policy = __policy::__create::<LookupLinearClosure<DescriptorArray>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut LookupLinearClosure<DescriptorArray>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LookupLinearClosure<DescriptorArray>>())
                    as *mut LookupLinearClosure<DescriptorArray>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_for_each_enumerable_own_property_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerForEachEnumerableOwnPropertyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerForEachEnumerableOwnPropertyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_for_each_enumerable_own_property_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerForEachEnumerableOwnPropertyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerForEachEnumerableOwnPropertyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerForEachEnumerableOwnPropertyClosure_2>())
                    as *mut CodeStubAssemblerForEachEnumerableOwnPropertyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_fast_array_for_each_closure_2(
        this: *mut Self,
        __f: *mut BuildFastArrayForEachClosure<Smi>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BuildFastArrayForEachClosure<Smi>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_build_fast_array_for_each_closure);
        (*this).__policy = __policy::__create::<BuildFastArrayForEachClosure<Smi>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BuildFastArrayForEachClosure<Smi>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BuildFastArrayForEachClosure<Smi>>())
                    as *mut BuildFastArrayForEachClosure<Smi>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_fast_array_for_each_closure(
        this: *mut Self,
        __f: *mut BuildFastArrayForEachClosure<IntPtrT>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BuildFastArrayForEachClosure<IntPtrT>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_build_fast_array_for_each_closure_2);
        (*this).__policy = __policy::__create::<BuildFastArrayForEachClosure<IntPtrT>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BuildFastArrayForEachClosure<IntPtrT>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BuildFastArrayForEachClosure<IntPtrT>>())
                    as *mut BuildFastArrayForEachClosure<IntPtrT>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_initialize_fields_with_root_closure(
        this: *mut Self,
        __f: *mut InitializeFieldsWithRootClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InitializeFieldsWithRootClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_initialize_fields_with_root_closure);
        (*this).__policy = __policy::__create::<InitializeFieldsWithRootClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InitializeFieldsWithRootClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InitializeFieldsWithRootClosure>()) as *mut InitializeFieldsWithRootClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_allocate_swiss_name_dictionary_with_capacity_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_allocate_swiss_name_dictionary_with_capacity_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure_2>())
                    as *mut CodeStubAssemblerAllocateSwissNameDictionaryWithCapacityClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_swiss_name_dictionary_closure(
        this: *mut Self,
        __f: *mut CodeStubAssemblerCopySwissNameDictionaryClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerCopySwissNameDictionaryClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_copy_swiss_name_dictionary_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerCopySwissNameDictionaryClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerCopySwissNameDictionaryClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerCopySwissNameDictionaryClosure>())
                    as *mut CodeStubAssemblerCopySwissNameDictionaryClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_swiss_name_dictionary_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerCopySwissNameDictionaryClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerCopySwissNameDictionaryClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_copy_swiss_name_dictionary_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerCopySwissNameDictionaryClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerCopySwissNameDictionaryClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerCopySwissNameDictionaryClosure_2>())
                    as *mut CodeStubAssemblerCopySwissNameDictionaryClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_allocate_array_list_closure(this: *mut Self, __f: *mut AllocateArrayListClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AllocateArrayListClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_allocate_array_list_closure);
        (*this).__policy = __policy::__create::<AllocateArrayListClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AllocateArrayListClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AllocateArrayListClosure>()) as *mut AllocateArrayListClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_store_fields_no_write_barrier_closure(
        this: *mut Self,
        __f: *mut StoreFieldsNoWriteBarrierClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StoreFieldsNoWriteBarrierClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_store_fields_no_write_barrier_closure);
        (*this).__policy = __policy::__create::<StoreFieldsNoWriteBarrierClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StoreFieldsNoWriteBarrierClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StoreFieldsNoWriteBarrierClosure>())
                    as *mut StoreFieldsNoWriteBarrierClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_range_closure_2(this: *mut Self, __f: *mut CopyRangeClosureObject) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CopyRangeClosureObject>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_copy_range_closure);
        (*this).__policy = __policy::__create::<CopyRangeClosureObject>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CopyRangeClosureObject, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<CopyRangeClosureObject>()) as *mut CopyRangeClosureObject, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_range_closure(this: *mut Self, __f: *mut CopyRangeClosureSmi) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CopyRangeClosureSmi>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_copy_range_closure_2);
        (*this).__policy = __policy::__create::<CopyRangeClosureSmi>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CopyRangeClosureSmi, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<CopyRangeClosureSmi>()) as *mut CopyRangeClosureSmi, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_261(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_108 {
    pub unsafe fn __call_func_plain_set_or_copy_data_properties_closure_name(
        p0: *const __policy_storage,
        p1: *mut TNode<Name>,
        p2: *mut function_2<TNode<Object>>,
    ) {
        Self::__call_func_name::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>(p0, *p1, p2)
    }

    pub unsafe fn __call_func_plain_set_or_copy_data_properties_closure_name_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Name>,
        p2: *mut function_2<TNode<Object>>,
    ) {
        Self::__call_func_name::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>(p0, *p1, p2)
    }

    pub unsafe fn __call_func_plain_generate_clone_object_ic_slow_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Name>,
        p2: *mut function_2<TNode<Object>>,
    ) {
        Self::__call_func_name::<GenerateCloneObjectICSlowClosure>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn construct_from_set_or_copy_data_properties_closure_2(
        this: *mut Self,
        __f: *mut SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_set_or_copy_data_properties_closure_name);
        (*this).__policy = __policy::__create::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>())
                    as *mut SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_or_copy_data_properties_closure_3(
        this: *mut Self,
        __f: *mut SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_set_or_copy_data_properties_closure_name_2);
        (*this).__policy = __policy::__create::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>())
                    as *mut SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_clone_object_ic_slow_closure(
        this: *mut Self,
        __f: *mut GenerateCloneObjectICSlowClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateCloneObjectICSlowClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_clone_object_ic_slow_closure);
        (*this).__policy = __policy::__create::<GenerateCloneObjectICSlowClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateCloneObjectICSlowClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateCloneObjectICSlowClosure>())
                    as *mut GenerateCloneObjectICSlowClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_262(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_109 {
    pub unsafe fn __call_func_plain_handle_load_ic_proto_handler_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<NameDictionary>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_7::<TNode<NameDictionary>, TNode<IntPtrT>, HandleLoadICProtoHandlerClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_handle_store_ic_proto_handler_closure_name_dictionary(
        p0: *const __policy_storage,
        p1: *mut TNode<NameDictionary>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_7::<TNode<NameDictionary>, TNode<IntPtrT>, AccessorAssemblerHandleStoreICProtoHandlerClosure_2>(
            p0, *p1, *p2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_handle_load_ic_proto_handler_closure(
        this: *mut Self,
        __f: *mut HandleLoadICProtoHandlerClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const HandleLoadICProtoHandlerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_handle_load_ic_proto_handler_closure);
        (*this).__policy = __policy::__create::<HandleLoadICProtoHandlerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut HandleLoadICProtoHandlerClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<HandleLoadICProtoHandlerClosure>()) as *mut HandleLoadICProtoHandlerClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_store_ic_proto_handler_closure_2(
        this: *mut Self,
        __f: *mut AccessorAssemblerHandleStoreICProtoHandlerClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AccessorAssemblerHandleStoreICProtoHandlerClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_handle_store_ic_proto_handler_closure_name_dictionary);
        (*this).__policy = __policy::__create::<AccessorAssemblerHandleStoreICProtoHandlerClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AccessorAssemblerHandleStoreICProtoHandlerClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerHandleStoreICProtoHandlerClosure_2>())
                    as *mut AccessorAssemblerHandleStoreICProtoHandlerClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_263(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel)> {
    pub unsafe fn __call_func_plain_find_key_index_for_insertion_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_5::<TNode<Object>, *mut CodeAssemblerLabel, FindKeyIndexForInsertionClosure>(p0, *p1, p2)
    }

    pub unsafe fn __call_func_plain_find_key_index_for_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_7::<TNode<Object>, *mut CodeAssemblerLabel, FindKeyIndexForKeyClosure>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn construct_from_find_key_index_for_insertion_closure(
        this: *mut Self,
        __f: *mut FindKeyIndexForInsertionClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindKeyIndexForInsertionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_key_index_for_insertion_closure);
        (*this).__policy = __policy::__create::<FindKeyIndexForInsertionClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FindKeyIndexForInsertionClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindKeyIndexForInsertionClosure>()) as *mut FindKeyIndexForInsertionClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_key_index_for_key_closure(this: *mut Self, __f: *mut FindKeyIndexForKeyClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindKeyIndexForKeyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_key_index_for_key_closure);
        (*this).__policy = __policy::__create::<FindKeyIndexForKeyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FindKeyIndexForKeyClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindKeyIndexForKeyClosure>()) as *mut FindKeyIndexForKeyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_266(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_111 {
    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_smi_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_6::<
            TNode<Object>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
            FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>,
        >(p0, *p1, p2, p3)
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_smi_key_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_6::<
            TNode<Object>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
            FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>,
        >(p0, *p1, p2, p3)
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_string_key_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_6::<
            TNode<Object>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
            FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>,
        >(p0, *p1, p2, p3)
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_string_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_6::<
            TNode<Object>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
            FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>,
        >(p0, *p1, p2, p3)
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_heap_number_key_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_6::<
            TNode<Object>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
            FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>,
        >(p0, *p1, p2, p3)
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_heap_number_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_6::<
            TNode<Object>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
            FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>,
        >(p0, *p1, p2, p3)
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_bigint_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_6::<
            TNode<Object>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
            FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>,
        >(p0, *p1, p2, p3)
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_bigint_key_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_6::<
            TNode<Object>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
            FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>,
        >(p0, *p1, p2, p3)
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_other_key_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_6::<
            TNode<Object>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
            FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>,
        >(p0, *p1, p2, p3)
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_other_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_6::<
            TNode<Object>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
            FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>,
        >(p0, *p1, p2, p3)
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_smi_key_closure(
        this: *mut Self,
        __f: *mut FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_smi_key_closure);
        (*this).__policy = __policy::__create::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>>())
                    as *mut FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_smi_key_closure_2(
        this: *mut Self,
        __f: *mut FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_smi_key_closure_2);
        (*this).__policy = __policy::__create::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>>())
                    as *mut FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_string_key_closure(
        this: *mut Self,
        __f: *mut FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_string_key_closure_2);
        (*this).__policy = __policy::__create::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>>())
                    as *mut FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_string_key_closure_2(
        this: *mut Self,
        __f: *mut FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_string_key_closure);
        (*this).__policy = __policy::__create::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>>())
                    as *mut FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_heap_number_key_closure_2(
        this: *mut Self,
        __f: *mut FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_heap_number_key_closure_2);
        (*this).__policy = __policy::__create::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>>())
                    as *mut FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_heap_number_key_closure(
        this: *mut Self,
        __f: *mut FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_heap_number_key_closure);
        (*this).__policy = __policy::__create::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>>())
                    as *mut FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_bigint_key_closure_2(
        this: *mut Self,
        __f: *mut FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_bigint_key_closure_2);
        (*this).__policy = __policy::__create::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>>())
                    as *mut FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_bigint_key_closure(
        this: *mut Self,
        __f: *mut FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_bigint_key_closure);
        (*this).__policy = __policy::__create::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>>())
                    as *mut FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_other_key_closure_2(
        this: *mut Self,
        __f: *mut FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_other_key_closure_2);
        (*this).__policy = __policy::__create::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>>())
                    as *mut FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_other_key_closure(
        this: *mut Self,
        __f: *mut FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_other_key_closure);
        (*this).__policy = __policy::__create::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>>())
                    as *mut FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_267(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_112 {
    pub unsafe fn __call_func_plain_transition_and_update_closure_ordered_hash_map(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashMap>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<
            TNode<OrderedHashMap>,
            TNode<IntPtrT>,
            TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_table_set_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashMap>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_7::<TNode<OrderedHashMap>, TNode<IntPtrT>, CollectionsBuiltinsAssemblerTableSetClosure_2>(
            p0, *p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_table_set_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashMap>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<TNode<OrderedHashMap>, TNode<IntPtrT>, CollectionsBuiltinsAssemblerTableSetClosure_3>(
            p0, *p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_generate_map_prototype_get_or_insert_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashMap>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_7::<
            TNode<OrderedHashMap>,
            TNode<IntPtrT>,
            MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_generate_map_prototype_get_or_insert_impl_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashMap>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_7::<
            TNode<OrderedHashMap>,
            TNode<IntPtrT>,
            MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_generate_map_prototype_for_each_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashMap>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_t_node(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_add_value_to_keyed_group_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashMap>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_7::<
            TNode<OrderedHashMap>,
            TNode<IntPtrT>,
            CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_add_value_to_keyed_group_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashMap>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_7::<
            TNode<OrderedHashMap>,
            TNode<IntPtrT>,
            CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3,
        >(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_transition_and_update_closure(
        this: *mut Self,
        __f: *mut TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_transition_and_update_closure_ordered_hash_map);
        (*this).__policy = __policy::__create::<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>())
                    as *mut TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_table_set_closure_2(
        this: *mut Self,
        __f: *mut CollectionsBuiltinsAssemblerTableSetClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CollectionsBuiltinsAssemblerTableSetClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_table_set_closure);
        (*this).__policy = __policy::__create::<CollectionsBuiltinsAssemblerTableSetClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CollectionsBuiltinsAssemblerTableSetClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CollectionsBuiltinsAssemblerTableSetClosure_2>())
                    as *mut CollectionsBuiltinsAssemblerTableSetClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_table_set_closure_3(
        this: *mut Self,
        __f: *mut CollectionsBuiltinsAssemblerTableSetClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CollectionsBuiltinsAssemblerTableSetClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_table_set_closure_2);
        (*this).__policy = __policy::__create::<CollectionsBuiltinsAssemblerTableSetClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CollectionsBuiltinsAssemblerTableSetClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CollectionsBuiltinsAssemblerTableSetClosure_3>())
                    as *mut CollectionsBuiltinsAssemblerTableSetClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_map_prototype_get_or_insert_impl_closure_2(
        this: *mut Self,
        __f: *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_map_prototype_get_or_insert_impl_closure);
        (*this).__policy =
            __policy::__create::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2>(),
                ) as *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_map_prototype_get_or_insert_impl_closure_3(
        this: *mut Self,
        __f: *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_map_prototype_get_or_insert_impl_closure_2);
        (*this).__policy =
            __policy::__create::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3>(),
                ) as *mut MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_map_prototype_for_each_impl_closure(
        this: *mut Self,
        __f: *mut GenerateMapPrototypeForEachImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateMapPrototypeForEachImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_map_prototype_for_each_impl_closure);
        (*this).__policy = __policy::__create::<GenerateMapPrototypeForEachImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut GenerateMapPrototypeForEachImplClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<GenerateMapPrototypeForEachImplClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_value_to_keyed_group_closure_2(
        this: *mut Self,
        __f: *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_add_value_to_keyed_group_closure);
        (*this).__policy = __policy::__create::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2>())
                    as *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_value_to_keyed_group_closure_3(
        this: *mut Self,
        __f: *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_add_value_to_keyed_group_closure_2);
        (*this).__policy = __policy::__create::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3>())
                    as *mut CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_268(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_113 {
    pub unsafe fn __call_func_plain_transition_and_update_closure_ordered_hash_set(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashSet>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<
            TNode<OrderedHashSet>,
            TNode<IntPtrT>,
            TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_transition_ordered_hash_set_no_update_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashSet>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_t_node(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_generate_set_prototype_add_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashSet>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<
            TNode<OrderedHashSet>,
            TNode<IntPtrT>,
            SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2,
        >(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_generate_set_prototype_add_impl_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashSet>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_t_node(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_add_to_set_table_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashSet>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<TNode<OrderedHashSet>, TNode<IntPtrT>, CollectionsBuiltinsAssemblerAddToSetTableClosure_2>(
            p0, *p1, *p2,
        )
    }

    pub unsafe fn __call_func_plain_add_to_set_table_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashSet>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_t_node(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_generate_set_prototype_for_each_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashSet>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_t_node(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_add_new_to_ordered_hash_set_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashSet>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_5::<TNode<OrderedHashSet>, TNode<IntPtrT>, AddNewToOrderedHashSetClosure>(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_transition_and_update_closure_2(
        this: *mut Self,
        __f: *mut TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_transition_and_update_closure_ordered_hash_set);
        (*this).__policy = __policy::__create::<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>())
                    as *mut TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_transition_ordered_hash_set_no_update_closure(
        this: *mut Self,
        __f: *mut TransitionOrderedHashSetNoUpdateClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TransitionOrderedHashSetNoUpdateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_transition_ordered_hash_set_no_update_closure);
        (*this).__policy = __policy::__create::<TransitionOrderedHashSetNoUpdateClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TransitionOrderedHashSetNoUpdateClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TransitionOrderedHashSetNoUpdateClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_set_prototype_add_impl_closure_2(
        this: *mut Self,
        __f: *mut SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_set_prototype_add_impl_closure);
        (*this).__policy = __policy::__create::<SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2>())
                    as *mut SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_set_prototype_add_impl_closure_3(
        this: *mut Self,
        __f: *mut SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_set_prototype_add_impl_closure_2);
        (*this).__policy = __policy::__create::<SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_3;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_to_set_table_closure_2(
        this: *mut Self,
        __f: *mut CollectionsBuiltinsAssemblerAddToSetTableClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CollectionsBuiltinsAssemblerAddToSetTableClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_add_to_set_table_closure);
        (*this).__policy = __policy::__create::<CollectionsBuiltinsAssemblerAddToSetTableClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CollectionsBuiltinsAssemblerAddToSetTableClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CollectionsBuiltinsAssemblerAddToSetTableClosure_2>())
                    as *mut CollectionsBuiltinsAssemblerAddToSetTableClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_to_set_table_closure_3(
        this: *mut Self,
        __f: *mut CollectionsBuiltinsAssemblerAddToSetTableClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CollectionsBuiltinsAssemblerAddToSetTableClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_add_to_set_table_closure_2);
        (*this).__policy = __policy::__create::<CollectionsBuiltinsAssemblerAddToSetTableClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CollectionsBuiltinsAssemblerAddToSetTableClosure_3;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<CollectionsBuiltinsAssemblerAddToSetTableClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_set_prototype_for_each_impl_closure(
        this: *mut Self,
        __f: *mut GenerateSetPrototypeForEachImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateSetPrototypeForEachImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_set_prototype_for_each_impl_closure);
        (*this).__policy = __policy::__create::<GenerateSetPrototypeForEachImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut GenerateSetPrototypeForEachImplClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<GenerateSetPrototypeForEachImplClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_new_to_ordered_hash_set_closure(
        this: *mut Self,
        __f: *mut AddNewToOrderedHashSetClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddNewToOrderedHashSetClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_add_new_to_ordered_hash_set_closure);
        (*this).__policy = __policy::__create::<AddNewToOrderedHashSetClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddNewToOrderedHashSetClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AddNewToOrderedHashSetClosure>()) as *mut AddNewToOrderedHashSetClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_269(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<RawPtrT>)> {
    pub unsafe fn __call_func_plain_string_equal_fast_loop_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<RawPtrT>,
    ) {
        Self::__call_func_3::<TNode<RawPtrT>, StringBuiltinsAssemblerStringEqualFastLoopClosure, TNode<RawPtrT>, ()>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_string_equal_fast_loop_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<RawPtrT>,
    ) {
        Self::__call_func_3::<TNode<RawPtrT>, StringBuiltinsAssemblerStringEqualFastLoopClosure_2, TNode<RawPtrT>, ()>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_string_equal_loop_closure(p0: *const __policy_storage, p1: *mut TNode<RawPtrT>) {
        Self::__call_func_3::<TNode<RawPtrT>, StringEqualLoopClosure, TNode<RawPtrT>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_for_each_closure(p0: *const __policy_storage, p1: *mut TNode<RawPtrT>) {
        Self::__call_func_move::<ForEachClosure>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_string_equal_fast_loop_closure(
        this: *mut Self,
        __f: *mut StringBuiltinsAssemblerStringEqualFastLoopClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringBuiltinsAssemblerStringEqualFastLoopClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_string_equal_fast_loop_closure);
        (*this).__policy = __policy::__create::<StringBuiltinsAssemblerStringEqualFastLoopClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StringBuiltinsAssemblerStringEqualFastLoopClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringBuiltinsAssemblerStringEqualFastLoopClosure>())
                    as *mut StringBuiltinsAssemblerStringEqualFastLoopClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_string_equal_fast_loop_closure_2(
        this: *mut Self,
        __f: *mut StringBuiltinsAssemblerStringEqualFastLoopClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringBuiltinsAssemblerStringEqualFastLoopClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_string_equal_fast_loop_closure_2);
        (*this).__policy = __policy::__create::<StringBuiltinsAssemblerStringEqualFastLoopClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut StringBuiltinsAssemblerStringEqualFastLoopClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringBuiltinsAssemblerStringEqualFastLoopClosure_2>())
                    as *mut StringBuiltinsAssemblerStringEqualFastLoopClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_string_equal_loop_closure(this: *mut Self, __f: *mut StringEqualLoopClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringEqualLoopClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_string_equal_loop_closure);
        (*this).__policy = __policy::__create::<StringEqualLoopClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StringEqualLoopClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<StringEqualLoopClosure>()) as *mut StringEqualLoopClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_for_each_closure(this: *mut Self, __f: *mut ForEachClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ForEachClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_for_each_closure);
        (*this).__policy = __policy::__create::<ForEachClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ForEachClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ForEachClosure>()) as *mut ForEachClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_270(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_114 {
    pub unsafe fn __call_func_plain_regexp_match_global_closure_raw_ptr_t(
        p0: *const __policy_storage,
        p1: *mut TNode<RawPtrT>,
        p2: *mut TNode<Int32T>,
        p3: *mut TNode<Int32T>,
    ) {
        Self::__call_func_raw_ptr_t::<RegExpBuiltinsAssemblerRegExpMatchGlobalClosure>(p0, *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_regexp_replace_global_simple_string_closure_raw_ptr_t(
        p0: *const __policy_storage,
        p1: *mut TNode<RawPtrT>,
        p2: *mut TNode<Int32T>,
        p3: *mut TNode<Int32T>,
    ) {
        Self::__call_func_raw_ptr_t::<RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure>(p0, *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn construct_from_regexp_match_global_closure_2(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerRegExpMatchGlobalClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerRegExpMatchGlobalClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_regexp_match_global_closure_raw_ptr_t);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpMatchGlobalClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerRegExpMatchGlobalClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpMatchGlobalClosure>())
                    as *mut RegExpBuiltinsAssemblerRegExpMatchGlobalClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_replace_global_simple_string_closure_2(
        this: *mut Self,
        __f: *mut RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_regexp_replace_global_simple_string_closure_raw_ptr_t);
        (*this).__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure>())
                    as *mut RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_271(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Smi>)> {
    pub unsafe fn __call_func_plain_generate_binary_op_and_try_patch_code_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
    ) {
        Self::__call_func_move::<CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure_2>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_unary_op_and_try_patch_code_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
    ) {
        Self::__call_func_move::<GenerateUnaryOpAndTryPatchCodeClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_make_vector_slot_feedback_updater_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
    ) {
        Self::__call_func_3::<TNode<Smi>, MakeVectorSlotFeedbackUpdaterClosure, TNode<Smi>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_make_embedded_feedback_updater_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
    ) {
        Self::__call_func_3::<TNode<Smi>, BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure, TNode<Smi>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_make_embedded_feedback_updater_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
    ) {
        Self::__call_func_3::<TNode<Smi>, UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure, TNode<Smi>, ()>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_generate_binary_op_and_try_patch_code_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_binary_op_and_try_patch_code_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure_2>())
                    as *mut CodeStubAssemblerGenerateBinaryOpAndTryPatchCodeClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_unary_op_and_try_patch_code_closure(
        this: *mut Self,
        __f: *mut GenerateUnaryOpAndTryPatchCodeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateUnaryOpAndTryPatchCodeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_unary_op_and_try_patch_code_closure);
        (*this).__policy = __policy::__create::<GenerateUnaryOpAndTryPatchCodeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateUnaryOpAndTryPatchCodeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateUnaryOpAndTryPatchCodeClosure>())
                    as *mut GenerateUnaryOpAndTryPatchCodeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_make_vector_slot_feedback_updater_closure(
        this: *mut Self,
        __f: *mut MakeVectorSlotFeedbackUpdaterClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MakeVectorSlotFeedbackUpdaterClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_make_vector_slot_feedback_updater_closure);
        (*this).__policy = __policy::__create::<MakeVectorSlotFeedbackUpdaterClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MakeVectorSlotFeedbackUpdaterClosure,
                MakeVectorSlotFeedbackUpdaterClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MakeVectorSlotFeedbackUpdaterClosure>())
                    as *mut MakeVectorSlotFeedbackUpdaterClosure,
                MakeVectorSlotFeedbackUpdaterClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_make_embedded_feedback_updater_closure(
        this: *mut Self,
        __f: *mut BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_make_embedded_feedback_updater_closure);
        (*this).__policy = __policy::__create::<BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>())
                    as *mut BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_make_embedded_feedback_updater_closure_2(
        this: *mut Self,
        __f: *mut UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_make_embedded_feedback_updater_closure_2);
        (*this).__policy = __policy::__create::<UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>())
                    as *mut UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_272(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<UintPtrT>)> {
    pub unsafe fn __call_func_plain_visit_all_typed_array_elements_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<UintPtrT>,
    ) {
        Self::__call_func_3::<TNode<UintPtrT>, VisitAllTypedArrayElementsClosure, TNode<UintPtrT>, ()>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_visit_all_typed_array_elements_closure(
        this: *mut Self,
        __f: *mut VisitAllTypedArrayElementsClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const VisitAllTypedArrayElementsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_visit_all_typed_array_elements_closure);
        (*this).__policy = __policy::__create::<VisitAllTypedArrayElementsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut VisitAllTypedArrayElementsClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<VisitAllTypedArrayElementsClosure>())
                    as *mut VisitAllTypedArrayElementsClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_273(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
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
            p0, *p1, *p2, *p3, *p4, *p5, p6, p7,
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
            p0, *p1, *p2, *p3, *p4, *p5, p6, p7,
        )
    }

    #[inline]
    pub unsafe fn __call_func_has_property_closure_int_ptr_t(
        __buf: *const __policy_storage,
        __args: TNode<JSAnyNotSmi>,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<Map>,
        __args_4: TNode<Int32T>,
        __args_5: TNode<IntPtrT>,
        __args_6: *mut CodeAssemblerLabel,
        __args_7: *mut CodeAssemblerLabel,
    ) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerHasPropertyClosure;
        __invoke_r_js_any_not_smi_has_property_closure::<CodeStubAssemblerHasPropertyClosure, IntPtrT>(
            func, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
        );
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
        Self::__call_func_has_property_closure_int_ptr_t(p0, *p1, *p2, *p3, *p4, *p5, p6, p7)
    }

    #[inline]
    pub unsafe fn construct_from_generate_get_property_impl_closure(
        this: *mut Self,
        __f: *mut GetPropertyAssemblerGenerateGetPropertyImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetPropertyAssemblerGenerateGetPropertyImplClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_get_property_impl_closure_int_ptr_t);
        (*this).__policy = __policy::__create::<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GetPropertyAssemblerGenerateGetPropertyImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>())
                    as *mut GetPropertyAssemblerGenerateGetPropertyImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_get_property_with_receiver_impl_closure(
        this: *mut Self,
        __f: *mut GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_get_property_with_receiver_impl_closure_int_ptr_t);
        (*this).__policy =
            __policy::__create::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>(),
                ) as *mut GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_has_property_closure(this: *mut Self, __f: *mut CodeStubAssemblerHasPropertyClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerHasPropertyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_has_property_closure_int_ptr_t);
        (*this).__policy = __policy::__create::<CodeStubAssemblerHasPropertyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerHasPropertyClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerHasPropertyClosure>())
                    as *mut CodeStubAssemblerHasPropertyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_274(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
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
            p0, *p1, *p2, *p3, *p4, *p5, p6, p7,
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
            p0, *p1, *p2, *p3, *p4, *p5, p6, p7,
        )
    }

    #[inline]
    pub unsafe fn __call_func_has_property_closure_name(
        __buf: *const __policy_storage,
        __args: TNode<JSAnyNotSmi>,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<Map>,
        __args_4: TNode<Int32T>,
        __args_5: TNode<Name>,
        __args_6: *mut CodeAssemblerLabel,
        __args_7: *mut CodeAssemblerLabel,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerHasPropertyClosure_2;
        __invoke_r_js_any_not_smi_has_property_closure::<CodeStubAssemblerHasPropertyClosure_2, Name>(
            func, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
        );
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
        Self::__call_func_has_property_closure_name(p0, *p1, *p2, *p3, *p4, *p5, p6, p7)
    }

    #[inline]
    pub unsafe fn construct_from_generate_get_property_impl_closure_2(
        this: *mut Self,
        __f: *mut GetPropertyAssemblerGenerateGetPropertyImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetPropertyAssemblerGenerateGetPropertyImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_get_property_impl_closure_name);
        (*this).__policy = __policy::__create::<GetPropertyAssemblerGenerateGetPropertyImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetPropertyAssemblerGenerateGetPropertyImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetPropertyAssemblerGenerateGetPropertyImplClosure>())
                    as *mut GetPropertyAssemblerGenerateGetPropertyImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_get_property_with_receiver_impl_closure_2(
        this: *mut Self,
        __f: *mut GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_get_property_with_receiver_impl_closure_name);
        (*this).__policy =
            __policy::__create::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>())
                    as *mut GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_has_property_closure_2(
        this: *mut Self,
        __f: *mut CodeStubAssemblerHasPropertyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerHasPropertyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_has_property_closure_name);
        (*this).__policy = __policy::__create::<CodeStubAssemblerHasPropertyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerHasPropertyClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerHasPropertyClosure_2>())
                    as *mut CodeStubAssemblerHasPropertyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_275(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> {
    pub unsafe fn __call_func_plain_generate_array_prototype_push_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_move_3::<GenerateArrayPrototypePushImplClosure, TNode<Object>, JSAny>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_wasm_string_to_lower_case_intl_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_move_4::<GenerateWasmStringToLowerCaseIntlImplClosure, TNode<Object>, JSAny>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_string_prototype_to_locale_lower_case_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_move::<GenerateStringPrototypeToLocaleLowerCaseImplClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_string_to_lower_case_intl_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_move_4::<GenerateStringToLowerCaseIntlImplClosure, TNode<Object>, JSAny>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_object_assign_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_move_3::<GenerateObjectAssignImplClosure, TNode<Object>, JSAny>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_generate_string_from_char_code_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_move_3::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure, TNode<Object>, JSAny>(
            p0, *p1,
        )
    }

    pub unsafe fn __call_func_plain_generate_string_from_char_code_impl_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_move_3::<
            StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2,
            TNode<Object>,
            JSAny,
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_build_append_js_array_closure(p0: *const __policy_storage, p1: *mut TNode<JSAny>) {
        Self::__call_func_move_3::<BuildAppendJSArrayClosure, TNode<Object>, JSAny>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_generate_array_prototype_push_impl_closure(
        this: *mut Self,
        __f: *mut GenerateArrayPrototypePushImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateArrayPrototypePushImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_array_prototype_push_impl_closure);
        (*this).__policy = __policy::__create::<GenerateArrayPrototypePushImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateArrayPrototypePushImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateArrayPrototypePushImplClosure>())
                    as *mut GenerateArrayPrototypePushImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_wasm_string_to_lower_case_intl_impl_closure(
        this: *mut Self,
        __f: *mut GenerateWasmStringToLowerCaseIntlImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateWasmStringToLowerCaseIntlImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_wasm_string_to_lower_case_intl_impl_closure);
        (*this).__policy = __policy::__create::<GenerateWasmStringToLowerCaseIntlImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateWasmStringToLowerCaseIntlImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateWasmStringToLowerCaseIntlImplClosure>())
                    as *mut GenerateWasmStringToLowerCaseIntlImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_to_locale_lower_case_impl_closure(
        this: *mut Self,
        __f: *mut GenerateStringPrototypeToLocaleLowerCaseImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateStringPrototypeToLocaleLowerCaseImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_string_prototype_to_locale_lower_case_impl_closure);
        (*this).__policy = __policy::__create::<GenerateStringPrototypeToLocaleLowerCaseImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateStringPrototypeToLocaleLowerCaseImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateStringPrototypeToLocaleLowerCaseImplClosure>())
                    as *mut GenerateStringPrototypeToLocaleLowerCaseImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_to_lower_case_intl_impl_closure(
        this: *mut Self,
        __f: *mut GenerateStringToLowerCaseIntlImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateStringToLowerCaseIntlImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_string_to_lower_case_intl_impl_closure);
        (*this).__policy = __policy::__create::<GenerateStringToLowerCaseIntlImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateStringToLowerCaseIntlImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateStringToLowerCaseIntlImplClosure>())
                    as *mut GenerateStringToLowerCaseIntlImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_object_assign_impl_closure(
        this: *mut Self,
        __f: *mut GenerateObjectAssignImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GenerateObjectAssignImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_object_assign_impl_closure);
        (*this).__policy = __policy::__create::<GenerateObjectAssignImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenerateObjectAssignImplClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateObjectAssignImplClosure>()) as *mut GenerateObjectAssignImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_from_char_code_impl_closure(
        this: *mut Self,
        __f: *mut StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_string_from_char_code_impl_closure);
        (*this).__policy = __policy::__create::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>())
                    as *mut StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_from_char_code_impl_closure_2(
        this: *mut Self,
        __f: *mut StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_generate_string_from_char_code_impl_closure_2);
        (*this).__policy = __policy::__create::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>())
                    as *mut StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_append_js_array_closure(this: *mut Self, __f: *mut BuildAppendJSArrayClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BuildAppendJSArrayClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_build_append_js_array_closure);
        (*this).__policy = __policy::__create::<BuildAppendJSArrayClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BuildAppendJSArrayClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<BuildAppendJSArrayClosure>()) as *mut BuildAppendJSArrayClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_276(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel)> {
    #[inline]
    pub unsafe fn __call_func_check_closure(
        __buf: *const __policy_storage,
        __args: *mut CodeAssemblerLabel,
        __args_2: *mut CodeAssemblerLabel,
    ) {
        let func = *(*__buf).__large() as *mut CodeStubAssemblerCheckClosure;
        __invoke_r_void_5::<CodeStubAssemblerCheckClosure, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_check_closure_2(
        __buf: *const __policy_storage,
        __args: *mut CodeAssemblerLabel,
        __args_2: *mut CodeAssemblerLabel,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeStubAssemblerCheckClosure_2;
        __invoke_r_void_5::<CodeStubAssemblerCheckClosure_2, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_from_check_closure(this: *mut Self, __f: *mut CodeStubAssemblerCheckClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerCheckClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_check_closure);
        (*this).__policy = __policy::__create::<CodeStubAssemblerCheckClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CodeStubAssemblerCheckClosure,
                CodeStubAssemblerCheckClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerCheckClosure>()) as *mut CodeStubAssemblerCheckClosure,
                CodeStubAssemblerCheckClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_check_closure_2(this: *mut Self, __f: *mut CodeStubAssemblerCheckClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CodeStubAssemblerCheckClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_check_closure_2);
        (*this).__policy = __policy::__create::<CodeStubAssemblerCheckClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeStubAssemblerCheckClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerCheckClosure_2>()) as *mut CodeStubAssemblerCheckClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_282(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> {
    #[inline]
    pub unsafe fn __call_func_compile_bytecode_handler_closure(
        __buf: *const __policy_storage,
        __args: *mut CodeAssemblerState,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CompileBytecodeHandlerClosure;
        __invoke_r_void::<
            *mut CompileBytecodeHandlerClosure,
            *mut CodeAssemblerState,
            CompileBytecodeHandlerClosure,
            *mut CodeAssemblerState,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_fn_code_assembler_state(__buf: *const __policy_storage, __args: *mut CodeAssemblerState) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(*mut CodeAssemblerState)>;
        __invoke_r_void::<
            Option<unsafe fn(*mut CodeAssemblerState)>,
            *mut CodeAssemblerState,
            Option<unsafe fn(*mut CodeAssemblerState)>,
            *mut CodeAssemblerState,
            (),
        >(*func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_compile_bytecode_handler_closure(
        this: *mut Self,
        __f: *mut CompileBytecodeHandlerClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CompileBytecodeHandlerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_compile_bytecode_handler_closure);
        (*this).__policy = __policy::__create::<CompileBytecodeHandlerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CompileBytecodeHandlerClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CompileBytecodeHandlerClosure>()) as *mut CompileBytecodeHandlerClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fn_11(this: *mut Self, __f: Option<unsafe fn(*mut CodeAssemblerState)>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn_3::<CodeAssemblerState>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_code_assembler_state);
        (*this).__policy = __policy::__create::<Option<unsafe fn(*mut CodeAssemblerState)>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut Option<unsafe fn(*mut CodeAssemblerState)>, __f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*mut CodeAssemblerState)>>())
                    as *mut Option<unsafe fn(*mut CodeAssemblerState)>,
                __f,
            ) as *mut rt::c_void;
        }
    }
}

impl function<*const __policy_storage, *mut TNode<IntPtrT>> {
    #[inline]
    pub unsafe fn construct_from_fast_clone_js_object_closure(this: *mut Self, mut __f: FastCloneJSObjectClosure) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)>::construct_from_fast_clone_js_object_closure(&raw mut (*this).__f, &raw mut __f);
    }
}

impl function_5<*const __policy_storage, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel> {
    #[inline]
    pub unsafe fn construct_from_check_closure(this: *mut Self, __f: *mut CodeStubAssemblerCheckClosure) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel)>::construct_from_check_closure(&raw mut (*this).__f, __f);
    }
}

impl function_26 {
    /// function invocation:
    #[inline]
    pub unsafe fn call_object(
        this: *const Self,
        __args: *mut ArrayBuiltinsAssembler,
        mut __args_2: TNode<Object>,
        mut __args_3: TNode<UintPtrT>,
    ) -> TNode<JSAny> {
        __policy_func_95::call_move_2(&raw const (*this).__f, __args, &raw mut __args_2, &raw mut __args_3)
    }
}

impl function_27 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut __args: TNode<Smi>,
        __args_2: *mut TypedCodeAssemblerVariable<Smi>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Number> {
        __policy_func_96::call_move_move_move(&raw const (*this).__f, &raw mut __args, __args_2, __args_3, __args_4)
    }
}

impl function<*const __policy_storage, u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: ElementsKind) {
        __policy_func::<unsafe fn(*const __policy_storage, u8)>::call_elements_kind(&raw const (*this).__f, __args);
    }
}

impl function_7<u8, i32> {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: ElementsKind, __args_2: i32, __args_3: i32) {
        __policy_func::<unsafe fn(*const __policy_storage, u8, i32, i32)>::call_elements_kind_i32(
            &raw const (*this).__f,
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl function_5<*const __policy_storage, u8, u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: ElementsKind, __args_2: ElementsKind) {
        __policy_func::<unsafe fn(*const __policy_storage, u8, u8)>::call_elements_kind_elements_kind(
            &raw const (*this).__f,
            __args,
            __args_2,
        );
    }
}

impl function_37 {
    #[inline]
    pub unsafe fn call_fn(
        this: *const Self,
        mut __args: TNode<NativeContext>,
        mut __args_2: TNode<JSPromise>,
        mut __args_3: TNode<JSReceiver>,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        __policy_func_110::call_move_move(
            &raw const (*this).__f,
            &raw mut __args,
            &raw mut __args_2,
            &raw mut __args_3,
            __args_4,
        );
    }
}

impl function_7<*mut TNode<Object>, *mut CodeAssemblerLabel> {
    #[inline]
    pub unsafe fn call_object(
        this: *const Self,
        mut __args: TNode<Object>,
        __args_2: *mut CodeAssemblerLabel,
        __args_3: *mut CodeAssemblerLabel,
    ) {
        __policy_func_111::call_move_3(&raw const (*this).__f, &raw mut __args, __args_2, __args_3);
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut MetaTableAccessor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut MetaTableAccessor>) {
        function::<*const __policy_storage, *mut MetaTableAccessor>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut ArrayBuiltinsAssembler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut ArrayBuiltinsAssembler>) {
        function::<*const __policy_storage, *mut ArrayBuiltinsAssembler>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, u8>) {
        function::<*const __policy_storage, u8>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<Code>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<Code>>) {
        function::<*const __policy_storage, *mut TNode<Code>>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<IntPtrT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<IntPtrT>>) {
        function::<*const __policy_storage, *mut TNode<IntPtrT>>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<RawPtrT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<RawPtrT>>) {
        function::<*const __policy_storage, *mut TNode<RawPtrT>>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<Smi>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<Smi>>) {
        function::<*const __policy_storage, *mut TNode<Smi>>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<UintPtrT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<UintPtrT>>) {
        function::<*const __policy_storage, *mut TNode<UintPtrT>>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<JSAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<JSAny>>) {
        function::<*const __policy_storage, *mut TNode<JSAny>>::destroy(this)
    }
}
