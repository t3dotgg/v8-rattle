// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/gen/intl-wasm/static-roots.h

use crate::src::copies::lib::array::array_u32_1032;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticReadOnlyRoot {
    pub _empty: u8,
}

impl StaticReadOnlyRoot {
    pub const kUndefinedValue: u32 = 0x11;

    pub const kNullValue: u32 = 0x2d;

    pub const kempty_string: u32 = 0x49;

    pub const kFalseValue: u32 = 0x55;

    pub const kTrueValue: u32 = 0x71;

    pub const kSharedSeqTwoByteStringMap: u32 = Self::kTrueValue + 28;

    pub const kSharedSeqOneByteStringMap: u32 = Self::kSharedSeqTwoByteStringMap + 40;

    pub const kSeqTwoByteStringMap: u32 = Self::kSharedSeqOneByteStringMap + 40;

    pub const kSeqOneByteStringMap: u32 = Self::kSeqTwoByteStringMap + 40;

    pub const kInternalizedTwoByteStringMap: u32 = Self::kSeqOneByteStringMap + 40;

    pub const kInternalizedOneByteStringMap: u32 = Self::kInternalizedTwoByteStringMap + 40;

    pub const kExternalInternalizedTwoByteStringMap: u32 = Self::kInternalizedOneByteStringMap + 40;

    pub const kExternalInternalizedOneByteStringMap: u32 = Self::kExternalInternalizedTwoByteStringMap + 40;

    pub const kUncachedExternalInternalizedTwoByteStringMap: u32 = Self::kExternalInternalizedOneByteStringMap + 40;

    pub const kUncachedExternalInternalizedOneByteStringMap: u32 =
        Self::kUncachedExternalInternalizedTwoByteStringMap + 40;

    pub const kUncachedExternalTwoByteStringMap: u32 = Self::kUncachedExternalInternalizedOneByteStringMap + 40;

    pub const kUncachedExternalOneByteStringMap: u32 = Self::kUncachedExternalTwoByteStringMap + 40;

    pub const kSharedUncachedExternalTwoByteStringMap: u32 = Self::kUncachedExternalOneByteStringMap + 40;

    pub const kSharedUncachedExternalOneByteStringMap: u32 = Self::kSharedUncachedExternalTwoByteStringMap + 40;

    pub const kSharedExternalTwoByteStringMap: u32 = Self::kSharedUncachedExternalOneByteStringMap + 40;

    pub const kSharedExternalOneByteStringMap: u32 = Self::kSharedExternalTwoByteStringMap + 40;

    pub const kExternalTwoByteStringMap: u32 = Self::kSharedExternalOneByteStringMap + 40;

    pub const kExternalOneByteStringMap: u32 = Self::kExternalTwoByteStringMap + 40;

    pub const kConsTwoByteStringMap: u32 = Self::kExternalOneByteStringMap + 40;

    pub const kConsOneByteStringMap: u32 = Self::kConsTwoByteStringMap + 40;

    pub const kSlicedTwoByteStringMap: u32 = Self::kConsOneByteStringMap + 40;

    pub const kSlicedOneByteStringMap: u32 = Self::kSlicedTwoByteStringMap + 40;

    pub const kThinTwoByteStringMap: u32 = Self::kSlicedOneByteStringMap + 40;

    pub const kThinOneByteStringMap: u32 = Self::kThinTwoByteStringMap + 40;

    pub const kSymbolMap: u32 = Self::kThinOneByteStringMap + 40;

    pub const kMetaMap: u32 = Self::kSymbolMap + 40;

    pub const kUndefinedMap: u32 = Self::kMetaMap + 40;

    pub const kNullMap: u32 = Self::kUndefinedMap + 40;

    pub const kBooleanMap: u32 = Self::kNullMap + 40;

    pub const kHeapNumberMap: u32 = Self::kBooleanMap + 40;

    pub const kBigIntMap: u32 = Self::kHeapNumberMap + 40;

    pub const kFreeSpaceMap: u32 = Self::kBigIntMap + 40;

    pub const kOnePointerFillerMap: u32 = Self::kFreeSpaceMap + 40;

    pub const kTwoPointerFillerMap: u32 = Self::kOnePointerFillerMap + 40;

    pub const kFixedArrayMap: u32 = Self::kTwoPointerFillerMap + 40;

    pub const kTrustedFixedArrayMap: u32 = Self::kFixedArrayMap + 40;

    pub const kProtectedFixedArrayMap: u32 = Self::kTrustedFixedArrayMap + 40;

    pub const kWeakFixedArrayMap: u32 = Self::kProtectedFixedArrayMap + 40;

    pub const kWeakHomomorphicFixedArrayMap: u32 = Self::kWeakFixedArrayMap + 40;

    pub const kTrustedWeakFixedArrayMap: u32 = Self::kWeakHomomorphicFixedArrayMap + 40;

    pub const kProtectedWeakFixedArrayMap: u32 = Self::kTrustedWeakFixedArrayMap + 40;

    pub const kWeakArrayListMap: u32 = Self::kProtectedWeakFixedArrayMap + 40;

    pub const kFixedCOWArrayMap: u32 = Self::kWeakArrayListMap + 40;

    pub const kDescriptorArrayMap: u32 = Self::kFixedCOWArrayMap + 40;

    pub const kHoleMap: u32 = Self::kDescriptorArrayMap + 40;

    pub const kCallSiteInfoMap: u32 = Self::kHoleMap + 40;

    pub const kEnumCacheMap: u32 = Self::kCallSiteInfoMap + 40;

    pub const kEmptyFixedArray: u32 = Self::kEnumCacheMap + 40;

    pub const kEmptyWeakFixedArray: u32 = Self::kEmptyFixedArray + 8;

    pub const kEmptyWeakArrayList: u32 = Self::kEmptyWeakFixedArray + 8;

    pub const kEmptyEnumCache: u32 = Self::kEmptyWeakArrayList + 12;

    pub const kEmptyDescriptorArray: u32 = Self::kEmptyEnumCache + 12;

    pub const kScopeInfoMap: u32 = Self::kEmptyDescriptorArray + 16;

    pub const kModuleInfoMap: u32 = Self::kScopeInfoMap + 40;

    pub const kClosureFeedbackCellArrayMap: u32 = Self::kModuleInfoMap + 40;

    pub const kFeedbackVectorMap: u32 = Self::kClosureFeedbackCellArrayMap + 40;

    pub const kForeignMap: u32 = Self::kFeedbackVectorMap + 40;

    pub const kTrustedForeignMap: u32 = Self::kForeignMap + 40;

    pub const kHashSeedWrapperMap: u32 = Self::kTrustedForeignMap + 40;

    pub const kMegaDomHandlerMap: u32 = Self::kHashSeedWrapperMap + 40;

    pub const kFixedDoubleArrayMap: u32 = Self::kMegaDomHandlerMap + 40;

    pub const kFeedbackMetadataArrayMap: u32 = Self::kFixedDoubleArrayMap + 40;

    pub const kByteArrayMap: u32 = Self::kFeedbackMetadataArrayMap + 40;

    pub const kTrustedByteArrayMap: u32 = Self::kByteArrayMap + 40;

    pub const kBytecodeArrayMap: u32 = Self::kTrustedByteArrayMap + 40;

    pub const kPropertyArrayMap: u32 = Self::kBytecodeArrayMap + 40;

    pub const kSmallOrderedHashMapMap: u32 = Self::kPropertyArrayMap + 40;

    pub const kSmallOrderedHashSetMap: u32 = Self::kSmallOrderedHashMapMap + 40;

    pub const kSmallOrderedNameDictionaryMap: u32 = Self::kSmallOrderedHashSetMap + 40;

    pub const kInstructionStreamMap: u32 = Self::kSmallOrderedNameDictionaryMap + 40;

    pub const kCellMap: u32 = Self::kInstructionStreamMap + 40;

    pub const kInvalidPrototypeValidityCell: u32 = Self::kCellMap + 40;

    pub const kGlobalPropertyCellMap: u32 = Self::kInvalidPrototypeValidityCell + 8;

    pub const kContextCellMap: u32 = Self::kGlobalPropertyCellMap + 40;

    pub const kNoClosuresCellMap: u32 = Self::kContextCellMap + 40;

    pub const kOneClosureCellMap: u32 = Self::kNoClosuresCellMap + 40;

    pub const kManyClosuresCellMap: u32 = Self::kOneClosureCellMap + 40;

    pub const kTransitionArrayMap: u32 = Self::kManyClosuresCellMap + 40;

    pub const kHashTableMap: u32 = Self::kTransitionArrayMap + 40;

    pub const kOrderedNameDictionaryMap: u32 = Self::kHashTableMap + 40;

    pub const kNameDictionaryMap: u32 = Self::kOrderedNameDictionaryMap + 40;

    pub const kSwissNameDictionaryMap: u32 = Self::kNameDictionaryMap + 40;

    pub const kGlobalDictionaryMap: u32 = Self::kSwissNameDictionaryMap + 40;

    pub const kNumberDictionaryMap: u32 = Self::kGlobalDictionaryMap + 40;

    pub const kRegisteredSymbolTableMap: u32 = Self::kNumberDictionaryMap + 40;

    pub const kArrayListMap: u32 = Self::kRegisteredSymbolTableMap + 40;

    pub const kAccessorInfoMap: u32 = Self::kArrayListMap + 40;

    pub const kInterceptorInfoMap: u32 = Self::kAccessorInfoMap + 40;

    pub const kPreparseDataMap: u32 = Self::kInterceptorInfoMap + 40;

    pub const kSharedFunctionInfoMap: u32 = Self::kPreparseDataMap + 40;

    pub const kCodeMap: u32 = Self::kSharedFunctionInfoMap + 40;

    pub const kHashSeed: u32 = Self::kCodeMap + 40;

    pub const kprototype_string: u32 = Self::kHashSeed + 36;

    pub const kname_string: u32 = Self::kprototype_string + 24;

    pub const klength_string: u32 = Self::kname_string + 16;

    pub const kenumerable_string: u32 = Self::klength_string + 20;

    pub const kconfigurable_string: u32 = Self::kenumerable_string + 24;

    pub const kvalue_string: u32 = Self::kconfigurable_string + 24;

    pub const kwritable_string: u32 = Self::kvalue_string + 20;

    pub const knot_mapped_symbol: u32 = Self::kwritable_string + 20;

    pub const kuninitialized_symbol: u32 = Self::knot_mapped_symbol + 16;

    pub const kmegamorphic_symbol: u32 = Self::kuninitialized_symbol + 16;

    pub const kelements_transition_symbol: u32 = Self::kmegamorphic_symbol + 16;

    pub const kmega_dom_symbol: u32 = Self::kelements_transition_symbol + 16;

    pub const kEmptyPropertyDictionary: u32 = Self::kmega_dom_symbol + 16;

    pub const kEmptyOrderedPropertyDictionary: u32 = Self::kEmptyPropertyDictionary + 44;

    pub const kEmptyByteArray: u32 = Self::kEmptyOrderedPropertyDictionary + 24;

    pub const kEmptyScopeInfo: u32 = Self::kEmptyByteArray + 8;

    pub const kEmptyPropertyArray: u32 = Self::kEmptyScopeInfo + 24;

    pub const kUndefinedContextCell: u32 = Self::kEmptyPropertyArray + 8;

    pub const kMinusZeroValue: u32 = Self::kUndefinedContextCell + 24;

    pub const kNanValue: u32 = Self::kMinusZeroValue + 12;

    pub const kUndefinedNanValue: u32 = Self::kNanValue + 12;

    pub const kHoleNanValue: u32 = Self::kUndefinedNanValue + 12;

    pub const kInfinityValue: u32 = Self::kHoleNanValue + 12;

    pub const kMinusInfinityValue: u32 = Self::kInfinityValue + 12;

    pub const kPromiseFulfillReactionJobTaskMap: u32 = Self::kMinusInfinityValue + 12;

    // -- End of values that fit in arm64 add/sub immediates --
    pub const kPromiseRejectReactionJobTaskMap: u32 = Self::kPromiseFulfillReactionJobTaskMap + 40;

    pub const kAsyncResumeTaskMap: u32 = Self::kPromiseRejectReactionJobTaskMap + 40;

    pub const kCallableTaskMap: u32 = Self::kAsyncResumeTaskMap + 40;

    pub const kCallbackTaskMap: u32 = Self::kCallableTaskMap + 40;

    pub const kPromiseResolveThenableJobTaskMap: u32 = Self::kCallbackTaskMap + 40;

    pub const kAccessCheckInfoMap: u32 = Self::kPromiseResolveThenableJobTaskMap + 40;

    pub const kAccessorPairMap: u32 = Self::kAccessCheckInfoMap + 40;

    pub const kAliasedArgumentsEntryMap: u32 = Self::kAccessorPairMap + 40;

    pub const kArrayBoilerplateDescriptionMap: u32 = Self::kAliasedArgumentsEntryMap + 40;

    pub const kAsyncGeneratorRequestMap: u32 = Self::kArrayBoilerplateDescriptionMap + 40;

    pub const kBreakPointMap: u32 = Self::kAsyncGeneratorRequestMap + 40;

    pub const kBreakPointInfoMap: u32 = Self::kBreakPointMap + 40;

    pub const kBytecodeWrapperMap: u32 = Self::kBreakPointInfoMap + 40;

    pub const kClassBoilerplateMap: u32 = Self::kBytecodeWrapperMap + 40;

    pub const kClassPositionsMap: u32 = Self::kClassBoilerplateMap + 40;

    pub const kCodeWrapperMap: u32 = Self::kClassPositionsMap + 40;

    pub const kDebugScriptScopeInfoMap: u32 = Self::kCodeWrapperMap + 40;

    pub const kErrorStackDataMap: u32 = Self::kDebugScriptScopeInfoMap + 40;

    pub const kForInEnumeratorHolderMap: u32 = Self::kErrorStackDataMap + 40;

    pub const kFunctionTemplateRareDataMap: u32 = Self::kForInEnumeratorHolderMap + 40;

    pub const kModuleRequestMap: u32 = Self::kFunctionTemplateRareDataMap + 40;

    pub const kPromiseCapabilityMap: u32 = Self::kModuleRequestMap + 40;

    pub const kPromiseReactionMap: u32 = Self::kPromiseCapabilityMap + 40;

    pub const kPropertyDescriptorObjectMap: u32 = Self::kPromiseReactionMap + 40;

    pub const kPrototypeInfoMap: u32 = Self::kPropertyDescriptorObjectMap + 40;

    pub const kPrototypeSharedClosureInfoMap: u32 = Self::kPrototypeInfoMap + 40;

    pub const kRegExpBoilerplateDescriptionMap: u32 = Self::kPrototypeSharedClosureInfoMap + 40;

    pub const kRegExpDataWrapperMap: u32 = Self::kRegExpBoilerplateDescriptionMap + 40;

    pub const kScriptMap: u32 = Self::kRegExpDataWrapperMap + 40;

    pub const kScriptOrModuleMap: u32 = Self::kScriptMap + 40;

    pub const kSourceTextModuleInfoEntryMap: u32 = Self::kScriptOrModuleMap + 40;

    pub const kStackFrameInfoMap: u32 = Self::kSourceTextModuleInfoEntryMap + 40;

    pub const kStackTraceInfoMap: u32 = Self::kStackFrameInfoMap + 40;

    pub const kTemplateObjectDescriptionMap: u32 = Self::kStackTraceInfoMap + 40;

    pub const kTuple2Map: u32 = Self::kTemplateObjectDescriptionMap + 40;

    pub const kWasmExceptionTagMap: u32 = Self::kTuple2Map + 40;

    pub const kAllocationSiteMap: u32 = Self::kWasmExceptionTagMap + 40;

    pub const kLoadHandler1Map: u32 = Self::kAllocationSiteMap + 40;

    pub const kLoadHandler2Map: u32 = Self::kLoadHandler1Map + 40;

    pub const kLoadHandler3Map: u32 = Self::kLoadHandler2Map + 40;

    pub const kLoadHandler4Map: u32 = Self::kLoadHandler3Map + 40;

    pub const kLoadHandler5Map: u32 = Self::kLoadHandler4Map + 40;

    pub const kStoreHandler0Map: u32 = Self::kLoadHandler5Map + 40;

    pub const kStoreHandler1Map: u32 = Self::kStoreHandler0Map + 40;

    pub const kStoreHandler2Map: u32 = Self::kStoreHandler1Map + 40;

    pub const kStoreHandler3Map: u32 = Self::kStoreHandler2Map + 40;

    pub const kUninitializedHeapNumberMap: u32 = Self::kStoreHandler3Map + 40;

    pub const kTurboshaftWord32SetTypeMap: u32 = Self::kUninitializedHeapNumberMap + 40;

    pub const kTurboshaftWord64SetTypeMap: u32 = Self::kTurboshaftWord32SetTypeMap + 40;

    pub const kTurboshaftFloat64SetTypeMap: u32 = Self::kTurboshaftWord64SetTypeMap + 40;

    pub const kOnHeapBasicBlockProfilerDataMap: u32 = Self::kTurboshaftFloat64SetTypeMap + 40;

    pub const kTurbofanBitsetTypeMap: u32 = Self::kOnHeapBasicBlockProfilerDataMap + 40;

    pub const kTurbofanUnionTypeMap: u32 = Self::kTurbofanBitsetTypeMap + 40;

    pub const kTurbofanRangeTypeMap: u32 = Self::kTurbofanUnionTypeMap + 40;

    pub const kTurbofanHeapConstantTypeMap: u32 = Self::kTurbofanRangeTypeMap + 40;

    pub const kTurbofanOtherNumberConstantTypeMap: u32 = Self::kTurbofanHeapConstantTypeMap + 40;

    pub const kTurboshaftWord32RangeTypeMap: u32 = Self::kTurbofanOtherNumberConstantTypeMap + 40;

    pub const kTurboshaftWord64RangeTypeMap: u32 = Self::kTurboshaftWord32RangeTypeMap + 40;

    pub const kTurboshaftFloat64RangeTypeMap: u32 = Self::kTurboshaftWord64RangeTypeMap + 40;

    pub const kSortStateMap: u32 = Self::kTurboshaftFloat64RangeTypeMap + 40;

    pub const kWasmFastApiCallDataMap: u32 = Self::kSortStateMap + 40;

    pub const kWasmStringViewIterMap: u32 = Self::kWasmFastApiCallDataMap + 40;

    pub const kOrderedHashMapMap: u32 = Self::kWasmStringViewIterMap + 40;

    pub const kOrderedHashSetMap: u32 = Self::kOrderedHashMapMap + 40;

    pub const kSimpleNumberDictionaryMap: u32 = Self::kOrderedHashSetMap + 40;

    pub const kSimpleNameDictionaryMap: u32 = Self::kSimpleNumberDictionaryMap + 40;

    pub const kNameToIndexHashTableMap: u32 = Self::kSimpleNameDictionaryMap + 40;

    pub const kDoubleStringCacheMap: u32 = Self::kNameToIndexHashTableMap + 40;

    pub const kEmbedderDataArrayMap: u32 = Self::kDoubleStringCacheMap + 40;

    pub const kEphemeronHashTableMap: u32 = Self::kEmbedderDataArrayMap + 40;

    pub const kScriptContextTableMap: u32 = Self::kEphemeronHashTableMap + 40;

    pub const kSloppyArgumentsElementsMap: u32 = Self::kScriptContextTableMap + 40;

    pub const kObjectBoilerplateDescriptionMap: u32 = Self::kSloppyArgumentsElementsMap + 40;

    pub const kCoverageInfoMap: u32 = Self::kObjectBoilerplateDescriptionMap + 40;

    pub const kRegExpMatchInfoMap: u32 = Self::kCoverageInfoMap + 40;

    pub const kRegExpDataMap: u32 = Self::kRegExpMatchInfoMap + 40;

    pub const kAtomRegExpDataMap: u32 = Self::kRegExpDataMap + 40;

    pub const kIrRegExpDataMap: u32 = Self::kAtomRegExpDataMap + 40;

    pub const kSourceTextModuleMap: u32 = Self::kIrRegExpDataMap + 40;

    pub const kSyntheticModuleMap: u32 = Self::kSourceTextModuleMap + 40;

    pub const kWasmImportDataMap: u32 = Self::kSyntheticModuleMap + 40;

    pub const kWasmCapiFunctionDataMap: u32 = Self::kWasmImportDataMap + 40;

    pub const kWasmExportedFunctionDataMap: u32 = Self::kWasmCapiFunctionDataMap + 40;

    pub const kWasmInternalFunctionMap: u32 = Self::kWasmExportedFunctionDataMap + 40;

    pub const kWasmFuncRefMap: u32 = Self::kWasmInternalFunctionMap + 40;

    pub const kWasmResumeDataMap: u32 = Self::kWasmFuncRefMap + 40;

    pub const kWasmSuspenderObjectMap: u32 = Self::kWasmResumeDataMap + 40;

    pub const kWasmContinuationObjectMap: u32 = Self::kWasmSuspenderObjectMap + 40;

    pub const kWasmStackObjectMap: u32 = Self::kWasmContinuationObjectMap + 40;

    pub const kWasmTypeInfoMap: u32 = Self::kWasmStackObjectMap + 40;

    pub const kWasmNullMap: u32 = Self::kWasmTypeInfoMap + 40;

    pub const kWasmTrustedInstanceDataMap: u32 = Self::kWasmNullMap + 40;

    pub const kWasmDispatchTableMap: u32 = Self::kWasmTrustedInstanceDataMap + 40;

    pub const kWasmDispatchTableForImportsMap: u32 = Self::kWasmDispatchTableMap + 40;

    pub const kWeakCellMap: u32 = Self::kWasmDispatchTableForImportsMap + 40;

    pub const kDictionaryTemplateInfoMap: u32 = Self::kWeakCellMap + 40;

    pub const kFunctionTemplateInfoMap: u32 = Self::kDictionaryTemplateInfoMap + 40;

    pub const kObjectTemplateInfoMap: u32 = Self::kFunctionTemplateInfoMap + 40;

    pub const kInterpreterDataMap: u32 = Self::kObjectTemplateInfoMap + 40;

    pub const kDebugInfoMap: u32 = Self::kInterpreterDataMap + 40;

    pub const kUncompiledDataWithoutPreparseDataMap: u32 = Self::kDebugInfoMap + 40;

    pub const kUncompiledDataWithPreparseDataMap: u32 = Self::kUncompiledDataWithoutPreparseDataMap + 40;

    pub const kUncompiledDataWithoutPreparseDataWithJobMap: u32 = Self::kUncompiledDataWithPreparseDataMap + 40;

    pub const kUncompiledDataWithPreparseDataAndJobMap: u32 = Self::kUncompiledDataWithoutPreparseDataWithJobMap + 40;

    pub const kSharedFunctionInfoWrapperMap: u32 = Self::kUncompiledDataWithPreparseDataAndJobMap + 40;

    pub const kMaxSafeInteger: u32 = Self::kSharedFunctionInfoWrapperMap + 40;

    pub const kMaxUInt32: u32 = Self::kMaxSafeInteger + 12;

    pub const kSmiMinValue: u32 = Self::kMaxUInt32 + 12;

    pub const kSmiMaxValuePlusOne: u32 = Self::kSmiMinValue + 12;

    pub const kEmptyArrayList: u32 = Self::kSmiMaxValuePlusOne + 12;

    pub const kEmptyObjectBoilerplateDescription: u32 = Self::kEmptyArrayList + 12;

    pub const kEmptyArrayBoilerplateDescription: u32 = Self::kEmptyObjectBoilerplateDescription + 16;

    pub const kEmptyClosureFeedbackCellArray: u32 = Self::kEmptyArrayBoilerplateDescription + 12;

    pub const kEmptySwissPropertyDictionary: u32 = Self::kEmptyClosureFeedbackCellArray + 20;

    pub const kadoptText_string: u32 = Self::kEmptySwissPropertyDictionary + 32;

    pub const kapproximatelySign_string: u32 = Self::kadoptText_string + 24;

    pub const kbaseName_string: u32 = Self::kapproximatelySign_string + 32;

    pub const kaccounting_string: u32 = Self::kbaseName_string + 20;

    pub const kbreakType_string: u32 = Self::kaccounting_string + 24;

    pub const kcalendars_string: u32 = Self::kbreakType_string + 24;

    pub const kcardinal_string: u32 = Self::kcalendars_string + 24;

    pub const kcaseFirst_string: u32 = Self::kcardinal_string + 20;

    pub const kceil_string: u32 = Self::kcaseFirst_string + 24;

    pub const kcompare_string: u32 = Self::kceil_string + 16;

    pub const kcollation_string: u32 = Self::kcompare_string + 20;

    pub const kcollations_string: u32 = Self::kcollation_string + 24;

    pub const kcompact_string: u32 = Self::kcollations_string + 24;

    pub const kcompactDisplay_string: u32 = Self::kcompact_string + 20;

    pub const kcurrency_string: u32 = Self::kcompactDisplay_string + 28;

    pub const kcurrencyDisplay_string: u32 = Self::kcurrency_string + 20;

    pub const kcurrencySign_string: u32 = Self::kcurrencyDisplay_string + 28;

    pub const kdateStyle_string: u32 = Self::kcurrencySign_string + 24;

    pub const kdateTimeField_string: u32 = Self::kdateStyle_string + 24;

    pub const kdayPeriod_string: u32 = Self::kdateTimeField_string + 28;

    pub const kdaysDisplay_string: u32 = Self::kdayPeriod_string + 24;

    pub const kdecimal_string: u32 = Self::kdaysDisplay_string + 24;

    pub const kdialect_string: u32 = Self::kdecimal_string + 20;

    pub const kdigital_string: u32 = Self::kdialect_string + 20;

    pub const kendRange_string: u32 = Self::kdigital_string + 20;

    pub const kengineering_string: u32 = Self::kendRange_string + 20;

    pub const kexceptZero_string: u32 = Self::kengineering_string + 24;

    pub const kexpand_string: u32 = Self::kexceptZero_string + 24;

    pub const kexponentInteger_string: u32 = Self::kexpand_string + 20;

    pub const kexponentMinusSign_string: u32 = Self::kexponentInteger_string + 28;

    pub const kexponentSeparator_string: u32 = Self::kexponentMinusSign_string + 32;

    pub const kfallback_string: u32 = Self::kexponentSeparator_string + 32;

    pub const kfirst_string: u32 = Self::kfallback_string + 20;

    pub const kfirstDay_string: u32 = Self::kfirst_string + 20;

    pub const kfirstDayOfWeek_string: u32 = Self::kfirstDay_string + 20;

    pub const kfloor_string: u32 = Self::kfirstDayOfWeek_string + 28;

    pub const kformat_string: u32 = Self::kfloor_string + 20;

    pub const kformatMatcher_string: u32 = Self::kformat_string + 20;

    pub const kfraction_string: u32 = Self::kformatMatcher_string + 28;

    pub const kfractionalDigits_string: u32 = Self::kfraction_string + 20;

    pub const kfractionalSecond_string: u32 = Self::kfractionalDigits_string + 28;

    pub const kfull_string: u32 = Self::kfractionalSecond_string + 28;

    pub const kgranularity_string: u32 = Self::kfull_string + 16;

    pub const kgrapheme_string: u32 = Self::kgranularity_string + 24;

    pub const kgroup_string: u32 = Self::kgrapheme_string + 20;

    pub const kh11_string: u32 = Self::kgroup_string + 20;

    pub const kh12_string: u32 = Self::kh11_string + 16;

    pub const kh23_string: u32 = Self::kh12_string + 16;

    pub const kh24_string: u32 = Self::kh23_string + 16;

    pub const khalfCeil_string: u32 = Self::kh24_string + 16;

    pub const khalfEven_string: u32 = Self::khalfCeil_string + 20;

    pub const khalfExpand_string: u32 = Self::khalfEven_string + 20;

    pub const khalfFloor_string: u32 = Self::khalfExpand_string + 24;

    pub const khalfTrunc_string: u32 = Self::khalfFloor_string + 24;

    pub const khour12_string: u32 = Self::khalfTrunc_string + 24;

    pub const khourCycle_string: u32 = Self::khour12_string + 20;

    pub const khourCycles_string: u32 = Self::khourCycle_string + 24;

    pub const khoursDisplay_string: u32 = Self::khourCycles_string + 24;

    pub const kideo_string: u32 = Self::khoursDisplay_string + 24;

    pub const kignorePunctuation_string: u32 = Self::kideo_string + 16;

    pub const kInvalid_Date_string: u32 = Self::kignorePunctuation_string + 32;

    pub const kinteger_string: u32 = Self::kInvalid_Date_string + 24;

    pub const kisWordLike_string: u32 = Self::kinteger_string + 20;

    pub const kkana_string: u32 = Self::kisWordLike_string + 24;

    pub const klanguage_string: u32 = Self::kkana_string + 16;

    pub const klanguageDisplay_string: u32 = Self::klanguage_string + 20;

    pub const klessPrecision_string: u32 = Self::klanguageDisplay_string + 28;

    pub const kletter_string: u32 = Self::klessPrecision_string + 28;

    pub const klist_string: u32 = Self::kletter_string + 20;

    pub const kliteral_string: u32 = Self::klist_string + 16;

    pub const klocale_string: u32 = Self::kliteral_string + 20;

    pub const klocaleMatcher_string: u32 = Self::klocale_string + 20;

    pub const kloose_string: u32 = Self::klocaleMatcher_string + 28;

    pub const klower_string: u32 = Self::kloose_string + 20;

    pub const kltr_string: u32 = Self::klower_string + 20;

    pub const kmaximumFractionDigits_string: u32 = Self::kltr_string + 16;

    pub const kmaximumSignificantDigits_string: u32 = Self::kmaximumFractionDigits_string + 36;

    pub const kmicrosecondsDisplay_string: u32 = Self::kmaximumSignificantDigits_string + 36;

    pub const kmillisecondsDisplay_string: u32 = Self::kmicrosecondsDisplay_string + 32;

    pub const kmin2_string: u32 = Self::kmillisecondsDisplay_string + 32;

    pub const kminimalDays_string: u32 = Self::kmin2_string + 16;

    pub const kminimumFractionDigits_string: u32 = Self::kminimalDays_string + 24;

    pub const kminimumIntegerDigits_string: u32 = Self::kminimumFractionDigits_string + 36;

    pub const kminimumSignificantDigits_string: u32 = Self::kminimumIntegerDigits_string + 32;

    pub const kminus_0: u32 = Self::kminimumSignificantDigits_string + 36;

    pub const kminusSign_string: u32 = Self::kminus_0 + 16;

    pub const kminutesDisplay_string: u32 = Self::kminusSign_string + 24;

    pub const kmonthsDisplay_string: u32 = Self::kminutesDisplay_string + 28;

    pub const kmorePrecision_string: u32 = Self::kmonthsDisplay_string + 28;

    pub const knan_string: u32 = Self::kmorePrecision_string + 28;

    pub const knanosecondsDisplay_string: u32 = Self::knan_string + 16;

    pub const knarrowSymbol_string: u32 = Self::knanosecondsDisplay_string + 32;

    pub const knegative_string: u32 = Self::knarrowSymbol_string + 24;

    pub const knever_string: u32 = Self::knegative_string + 20;

    pub const knone_string: u32 = Self::knever_string + 20;

    pub const knotation_string: u32 = Self::knone_string + 16;

    pub const knormal_string: u32 = Self::knotation_string + 20;

    pub const knumberingSystem_string: u32 = Self::knormal_string + 20;

    pub const knumberingSystems_string: u32 = Self::knumberingSystem_string + 28;

    pub const knumeric_string: u32 = Self::knumberingSystems_string + 28;

    pub const kordinal_string: u32 = Self::knumeric_string + 20;

    pub const kpercentSign_string: u32 = Self::kordinal_string + 20;

    pub const kplusSign_string: u32 = Self::kpercentSign_string + 24;

    pub const kquarter_string: u32 = Self::kplusSign_string + 20;

    pub const kregion_string: u32 = Self::kquarter_string + 20;

    pub const krelatedYear_string: u32 = Self::kregion_string + 20;

    pub const kroundingPriority_string: u32 = Self::krelatedYear_string + 24;

    pub const krtl_string: u32 = Self::kroundingPriority_string + 28;

    pub const kscientific_string: u32 = Self::krtl_string + 16;

    pub const ksecondsDisplay_string: u32 = Self::kscientific_string + 24;

    pub const ksegment_string: u32 = Self::ksecondsDisplay_string + 28;

    pub const kSegmentIterator_string: u32 = Self::ksegment_string + 20;

    pub const kSegments_string: u32 = Self::kSegmentIterator_string + 28;

    pub const ksensitivity_string: u32 = Self::kSegments_string + 20;

    pub const ksep_string: u32 = Self::ksensitivity_string + 24;

    pub const kshared_string: u32 = Self::ksep_string + 16;

    pub const ksignDisplay_string: u32 = Self::kshared_string + 20;

    pub const kstandard_string: u32 = Self::ksignDisplay_string + 24;

    pub const kstartRange_string: u32 = Self::kstandard_string + 20;

    pub const kstrict_string: u32 = Self::kstartRange_string + 24;

    pub const kstripIfInteger_string: u32 = Self::kstrict_string + 20;

    pub const kstyle_string: u32 = Self::kstripIfInteger_string + 28;

    pub const kterm_string: u32 = Self::kstyle_string + 20;

    pub const ktextInfo_string: u32 = Self::kterm_string + 16;

    pub const ktimeStyle_string: u32 = Self::ktextInfo_string + 20;

    pub const ktimeZones_string: u32 = Self::ktimeStyle_string + 24;

    pub const ktrailingZeroDisplay_string: u32 = Self::ktimeZones_string + 24;

    pub const ktrunc_string: u32 = Self::ktrailingZeroDisplay_string + 32;

    pub const ktwo_digit_string: u32 = Self::ktrunc_string + 20;

    pub const ktype_string: u32 = Self::ktwo_digit_string + 20;

    pub const kunknown_string: u32 = Self::ktype_string + 16;

    pub const kupper_string: u32 = Self::kunknown_string + 20;

    pub const kusage_string: u32 = Self::kupper_string + 20;

    pub const kuseGrouping_string: u32 = Self::kusage_string + 20;

    pub const kunitDisplay_string: u32 = Self::kuseGrouping_string + 24;

    pub const kvariants_string: u32 = Self::kunitDisplay_string + 24;

    pub const kweekday_string: u32 = Self::kvariants_string + 20;

    pub const kweekend_string: u32 = Self::kweekday_string + 20;

    pub const kweeksDisplay_string: u32 = Self::kweekend_string + 20;

    pub const kweekInfo_string: u32 = Self::kweeksDisplay_string + 24;

    pub const kyearName_string: u32 = Self::kweekInfo_string + 20;

    pub const kyearsDisplay_string: u32 = Self::kyearName_string + 20;

    pub const kascii_nul_string: u32 = Self::kyearsDisplay_string + 24;

    pub const kascii_soh_string: u32 = Self::kascii_nul_string + 16;

    pub const kascii_stx_string: u32 = Self::kascii_soh_string + 16;

    pub const kascii_etx_string: u32 = Self::kascii_stx_string + 16;

    pub const kascii_eot_string: u32 = Self::kascii_etx_string + 16;

    pub const kascii_enq_string: u32 = Self::kascii_eot_string + 16;

    pub const kascii_ack_string: u32 = Self::kascii_enq_string + 16;

    pub const kascii_bel_string: u32 = Self::kascii_ack_string + 16;

    pub const kascii_bs_string: u32 = Self::kascii_bel_string + 16;

    pub const kascii_ht_string: u32 = Self::kascii_bs_string + 16;

    pub const kascii_lf_string: u32 = Self::kascii_ht_string + 16;

    pub const kascii_vt_string: u32 = Self::kascii_lf_string + 16;

    pub const kascii_ff_string: u32 = Self::kascii_vt_string + 16;

    pub const kascii_cr_string: u32 = Self::kascii_ff_string + 16;

    pub const kascii_so_string: u32 = Self::kascii_cr_string + 16;

    pub const kascii_si_string: u32 = Self::kascii_so_string + 16;

    pub const kascii_dle_string: u32 = Self::kascii_si_string + 16;

    pub const kascii_dc1_string: u32 = Self::kascii_dle_string + 16;

    pub const kascii_dc2_string: u32 = Self::kascii_dc1_string + 16;

    pub const kascii_dc3_string: u32 = Self::kascii_dc2_string + 16;

    pub const kascii_dc4_string: u32 = Self::kascii_dc3_string + 16;

    pub const kascii_nak_string: u32 = Self::kascii_dc4_string + 16;

    pub const kascii_syn_string: u32 = Self::kascii_nak_string + 16;

    pub const kascii_etb_string: u32 = Self::kascii_syn_string + 16;

    pub const kascii_can_string: u32 = Self::kascii_etb_string + 16;

    pub const kascii_em_string: u32 = Self::kascii_can_string + 16;

    pub const kascii_sub_string: u32 = Self::kascii_em_string + 16;

    pub const kascii_esc_string: u32 = Self::kascii_sub_string + 16;

    pub const kascii_fs_string: u32 = Self::kascii_esc_string + 16;

    pub const kascii_gs_string: u32 = Self::kascii_fs_string + 16;

    pub const kascii_rs_string: u32 = Self::kascii_gs_string + 16;

    pub const kascii_us_string: u32 = Self::kascii_rs_string + 16;

    pub const kspace_string: u32 = Self::kascii_us_string + 16;

    pub const kexclamation_mark_string: u32 = Self::kspace_string + 16;

    pub const kdouble_quotes_string: u32 = Self::kexclamation_mark_string + 16;

    pub const khash_string: u32 = Self::kdouble_quotes_string + 16;

    pub const kdollar_string: u32 = Self::khash_string + 16;

    pub const kpercent_sign_string: u32 = Self::kdollar_string + 16;

    pub const kampersand_string: u32 = Self::kpercent_sign_string + 16;

    pub const ksingle_quote_string: u32 = Self::kampersand_string + 16;

    pub const kopen_parenthesis_string: u32 = Self::ksingle_quote_string + 16;

    pub const kclose_parenthesis_string: u32 = Self::kopen_parenthesis_string + 16;

    pub const kasterisk_string: u32 = Self::kclose_parenthesis_string + 16;

    pub const kplus_string: u32 = Self::kasterisk_string + 16;

    pub const kcomma_string: u32 = Self::kplus_string + 16;

    pub const kminus_string: u32 = Self::kcomma_string + 16;

    pub const kdot_string: u32 = Self::kminus_string + 16;

    pub const kslash_string: u32 = Self::kdot_string + 16;

    pub const kzero_string: u32 = Self::kslash_string + 16;

    pub const kone_string: u32 = Self::kzero_string + 16;

    pub const ktwo_string: u32 = Self::kone_string + 16;

    pub const kthree_string: u32 = Self::ktwo_string + 16;

    pub const kfour_string: u32 = Self::kthree_string + 16;

    pub const kfive_string: u32 = Self::kfour_string + 16;

    pub const ksix_string: u32 = Self::kfive_string + 16;

    pub const kseven_string: u32 = Self::ksix_string + 16;

    pub const keight_string: u32 = Self::kseven_string + 16;

    pub const knine_string: u32 = Self::keight_string + 16;

    pub const kcolon_string: u32 = Self::knine_string + 16;

    pub const ksemicolon_string: u32 = Self::kcolon_string + 16;

    pub const kless_than_string: u32 = Self::ksemicolon_string + 16;

    pub const kequals_string: u32 = Self::kless_than_string + 16;

    pub const kgreater_than_string: u32 = Self::kequals_string + 16;

    pub const kquestion_mark_string: u32 = Self::kgreater_than_string + 16;

    pub const kat_sign_string: u32 = Self::kquestion_mark_string + 16;

    pub const kA_string: u32 = Self::kat_sign_string + 16;

    pub const kB_string: u32 = Self::kA_string + 16;

    pub const kC_string: u32 = Self::kB_string + 16;

    pub const kD_string: u32 = Self::kC_string + 16;

    pub const kE_string: u32 = Self::kD_string + 16;

    pub const kF_string: u32 = Self::kE_string + 16;

    pub const kG_string: u32 = Self::kF_string + 16;

    pub const kH_string: u32 = Self::kG_string + 16;

    pub const kI_string: u32 = Self::kH_string + 16;

    pub const kJ_string: u32 = Self::kI_string + 16;

    pub const kK_string: u32 = Self::kJ_string + 16;

    pub const kL_string: u32 = Self::kK_string + 16;

    pub const kM_string: u32 = Self::kL_string + 16;

    pub const kN_string: u32 = Self::kM_string + 16;

    pub const kO_string: u32 = Self::kN_string + 16;

    pub const kP_string: u32 = Self::kO_string + 16;

    pub const kQ_string: u32 = Self::kP_string + 16;

    pub const kR_string: u32 = Self::kQ_string + 16;

    pub const kS_string: u32 = Self::kR_string + 16;

    pub const kT_string: u32 = Self::kS_string + 16;

    pub const kU_string: u32 = Self::kT_string + 16;

    pub const kV_string: u32 = Self::kU_string + 16;

    pub const kW_string: u32 = Self::kV_string + 16;

    pub const kX_string: u32 = Self::kW_string + 16;

    pub const kY_string: u32 = Self::kX_string + 16;

    pub const kZ_string: u32 = Self::kY_string + 16;

    pub const kopen_bracket_string: u32 = Self::kZ_string + 16;

    pub const kbackslash_string: u32 = Self::kopen_bracket_string + 16;

    pub const kclose_bracket_string: u32 = Self::kbackslash_string + 16;

    pub const kcaret_string: u32 = Self::kclose_bracket_string + 16;

    pub const kunderscore_string: u32 = Self::kcaret_string + 16;

    pub const kbacktick_string: u32 = Self::kunderscore_string + 16;

    pub const ka_string: u32 = Self::kbacktick_string + 16;

    pub const kb_string: u32 = Self::ka_string + 16;

    pub const kc_string: u32 = Self::kb_string + 16;

    pub const kd_string: u32 = Self::kc_string + 16;

    pub const ke_string: u32 = Self::kd_string + 16;

    pub const kf_string: u32 = Self::ke_string + 16;

    pub const kg_string: u32 = Self::kf_string + 16;

    pub const kh_string: u32 = Self::kg_string + 16;

    pub const ki_string: u32 = Self::kh_string + 16;

    pub const kj_string: u32 = Self::ki_string + 16;

    pub const kk_string: u32 = Self::kj_string + 16;

    pub const kl_string: u32 = Self::kk_string + 16;

    pub const km_string: u32 = Self::kl_string + 16;

    pub const kn_string: u32 = Self::km_string + 16;

    pub const ko_string: u32 = Self::kn_string + 16;

    pub const kp_string: u32 = Self::ko_string + 16;

    pub const kq_string: u32 = Self::kp_string + 16;

    pub const kr_string: u32 = Self::kq_string + 16;

    pub const ks_string: u32 = Self::kr_string + 16;

    pub const kt_string: u32 = Self::ks_string + 16;

    pub const ku_string: u32 = Self::kt_string + 16;

    pub const kv_string: u32 = Self::ku_string + 16;

    pub const kw_string: u32 = Self::kv_string + 16;

    pub const kx_string: u32 = Self::kw_string + 16;

    pub const ky_string: u32 = Self::kx_string + 16;

    pub const kz_string: u32 = Self::ky_string + 16;

    pub const kopen_brace_string: u32 = Self::kz_string + 16;

    pub const kpipe_string: u32 = Self::kopen_brace_string + 16;

    pub const kclose_brace_string: u32 = Self::kpipe_string + 16;

    pub const ktilde_string: u32 = Self::kclose_brace_string + 16;

    pub const kascii_del_string: u32 = Self::ktilde_string + 16;

    pub const klatin1_80_string: u32 = Self::kascii_del_string + 16;

    pub const klatin1_81_string: u32 = Self::klatin1_80_string + 16;

    pub const klatin1_82_string: u32 = Self::klatin1_81_string + 16;

    pub const klatin1_83_string: u32 = Self::klatin1_82_string + 16;

    pub const klatin1_84_string: u32 = Self::klatin1_83_string + 16;

    pub const klatin1_85_string: u32 = Self::klatin1_84_string + 16;

    pub const klatin1_86_string: u32 = Self::klatin1_85_string + 16;

    pub const klatin1_87_string: u32 = Self::klatin1_86_string + 16;

    pub const klatin1_88_string: u32 = Self::klatin1_87_string + 16;

    pub const klatin1_89_string: u32 = Self::klatin1_88_string + 16;

    pub const klatin1_8a_string: u32 = Self::klatin1_89_string + 16;

    pub const klatin1_8b_string: u32 = Self::klatin1_8a_string + 16;

    pub const klatin1_8c_string: u32 = Self::klatin1_8b_string + 16;

    pub const klatin1_8d_string: u32 = Self::klatin1_8c_string + 16;

    pub const klatin1_8e_string: u32 = Self::klatin1_8d_string + 16;

    pub const klatin1_8f_string: u32 = Self::klatin1_8e_string + 16;

    pub const klatin1_90_string: u32 = Self::klatin1_8f_string + 16;

    pub const klatin1_91_string: u32 = Self::klatin1_90_string + 16;

    pub const klatin1_92_string: u32 = Self::klatin1_91_string + 16;

    pub const klatin1_93_string: u32 = Self::klatin1_92_string + 16;

    pub const klatin1_94_string: u32 = Self::klatin1_93_string + 16;

    pub const klatin1_95_string: u32 = Self::klatin1_94_string + 16;

    pub const klatin1_96_string: u32 = Self::klatin1_95_string + 16;

    pub const klatin1_97_string: u32 = Self::klatin1_96_string + 16;

    pub const klatin1_98_string: u32 = Self::klatin1_97_string + 16;

    pub const klatin1_99_string: u32 = Self::klatin1_98_string + 16;

    pub const klatin1_9a_string: u32 = Self::klatin1_99_string + 16;

    pub const klatin1_9b_string: u32 = Self::klatin1_9a_string + 16;

    pub const klatin1_9c_string: u32 = Self::klatin1_9b_string + 16;

    pub const klatin1_9d_string: u32 = Self::klatin1_9c_string + 16;

    pub const klatin1_9e_string: u32 = Self::klatin1_9d_string + 16;

    pub const klatin1_9f_string: u32 = Self::klatin1_9e_string + 16;

    pub const klatin1_a0_string: u32 = Self::klatin1_9f_string + 16;

    pub const klatin1_a1_string: u32 = Self::klatin1_a0_string + 16;

    pub const klatin1_a2_string: u32 = Self::klatin1_a1_string + 16;

    pub const klatin1_a3_string: u32 = Self::klatin1_a2_string + 16;

    pub const klatin1_a4_string: u32 = Self::klatin1_a3_string + 16;

    pub const klatin1_a5_string: u32 = Self::klatin1_a4_string + 16;

    pub const klatin1_a6_string: u32 = Self::klatin1_a5_string + 16;

    pub const klatin1_a7_string: u32 = Self::klatin1_a6_string + 16;

    pub const klatin1_a8_string: u32 = Self::klatin1_a7_string + 16;

    pub const klatin1_a9_string: u32 = Self::klatin1_a8_string + 16;

    pub const klatin1_aa_string: u32 = Self::klatin1_a9_string + 16;

    pub const klatin1_ab_string: u32 = Self::klatin1_aa_string + 16;

    pub const klatin1_ac_string: u32 = Self::klatin1_ab_string + 16;

    pub const klatin1_ad_string: u32 = Self::klatin1_ac_string + 16;

    pub const klatin1_ae_string: u32 = Self::klatin1_ad_string + 16;

    pub const klatin1_af_string: u32 = Self::klatin1_ae_string + 16;

    pub const klatin1_b0_string: u32 = Self::klatin1_af_string + 16;

    pub const klatin1_b1_string: u32 = Self::klatin1_b0_string + 16;

    pub const klatin1_b2_string: u32 = Self::klatin1_b1_string + 16;

    pub const klatin1_b3_string: u32 = Self::klatin1_b2_string + 16;

    pub const klatin1_b4_string: u32 = Self::klatin1_b3_string + 16;

    pub const klatin1_b5_string: u32 = Self::klatin1_b4_string + 16;

    pub const klatin1_b6_string: u32 = Self::klatin1_b5_string + 16;

    pub const klatin1_b7_string: u32 = Self::klatin1_b6_string + 16;

    pub const klatin1_b8_string: u32 = Self::klatin1_b7_string + 16;

    pub const klatin1_b9_string: u32 = Self::klatin1_b8_string + 16;

    pub const klatin1_ba_string: u32 = Self::klatin1_b9_string + 16;

    pub const klatin1_bb_string: u32 = Self::klatin1_ba_string + 16;

    pub const klatin1_bc_string: u32 = Self::klatin1_bb_string + 16;

    pub const klatin1_bd_string: u32 = Self::klatin1_bc_string + 16;

    pub const klatin1_be_string: u32 = Self::klatin1_bd_string + 16;

    pub const klatin1_bf_string: u32 = Self::klatin1_be_string + 16;

    pub const klatin1_c0_string: u32 = Self::klatin1_bf_string + 16;

    pub const klatin1_c1_string: u32 = Self::klatin1_c0_string + 16;

    pub const klatin1_c2_string: u32 = Self::klatin1_c1_string + 16;

    pub const klatin1_c3_string: u32 = Self::klatin1_c2_string + 16;

    pub const klatin1_c4_string: u32 = Self::klatin1_c3_string + 16;

    pub const klatin1_c5_string: u32 = Self::klatin1_c4_string + 16;

    pub const klatin1_c6_string: u32 = Self::klatin1_c5_string + 16;

    pub const klatin1_c7_string: u32 = Self::klatin1_c6_string + 16;

    pub const klatin1_c8_string: u32 = Self::klatin1_c7_string + 16;

    pub const klatin1_c9_string: u32 = Self::klatin1_c8_string + 16;

    pub const klatin1_ca_string: u32 = Self::klatin1_c9_string + 16;

    pub const klatin1_cb_string: u32 = Self::klatin1_ca_string + 16;

    pub const klatin1_cc_string: u32 = Self::klatin1_cb_string + 16;

    pub const klatin1_cd_string: u32 = Self::klatin1_cc_string + 16;

    pub const klatin1_ce_string: u32 = Self::klatin1_cd_string + 16;

    pub const klatin1_cf_string: u32 = Self::klatin1_ce_string + 16;

    pub const klatin1_d0_string: u32 = Self::klatin1_cf_string + 16;

    pub const klatin1_d1_string: u32 = Self::klatin1_d0_string + 16;

    pub const klatin1_d2_string: u32 = Self::klatin1_d1_string + 16;

    pub const klatin1_d3_string: u32 = Self::klatin1_d2_string + 16;

    pub const klatin1_d4_string: u32 = Self::klatin1_d3_string + 16;

    pub const klatin1_d5_string: u32 = Self::klatin1_d4_string + 16;

    pub const klatin1_d6_string: u32 = Self::klatin1_d5_string + 16;

    pub const klatin1_d7_string: u32 = Self::klatin1_d6_string + 16;

    pub const klatin1_d8_string: u32 = Self::klatin1_d7_string + 16;

    pub const klatin1_d9_string: u32 = Self::klatin1_d8_string + 16;

    pub const klatin1_da_string: u32 = Self::klatin1_d9_string + 16;

    pub const klatin1_db_string: u32 = Self::klatin1_da_string + 16;

    pub const klatin1_dc_string: u32 = Self::klatin1_db_string + 16;

    pub const klatin1_dd_string: u32 = Self::klatin1_dc_string + 16;

    pub const klatin1_de_string: u32 = Self::klatin1_dd_string + 16;

    pub const klatin1_df_string: u32 = Self::klatin1_de_string + 16;

    pub const klatin1_e0_string: u32 = Self::klatin1_df_string + 16;

    pub const klatin1_e1_string: u32 = Self::klatin1_e0_string + 16;

    pub const klatin1_e2_string: u32 = Self::klatin1_e1_string + 16;

    pub const klatin1_e3_string: u32 = Self::klatin1_e2_string + 16;

    pub const klatin1_e4_string: u32 = Self::klatin1_e3_string + 16;

    pub const klatin1_e5_string: u32 = Self::klatin1_e4_string + 16;

    pub const klatin1_e6_string: u32 = Self::klatin1_e5_string + 16;

    pub const klatin1_e7_string: u32 = Self::klatin1_e6_string + 16;

    pub const klatin1_e8_string: u32 = Self::klatin1_e7_string + 16;

    pub const klatin1_e9_string: u32 = Self::klatin1_e8_string + 16;

    pub const klatin1_ea_string: u32 = Self::klatin1_e9_string + 16;

    pub const klatin1_eb_string: u32 = Self::klatin1_ea_string + 16;

    pub const klatin1_ec_string: u32 = Self::klatin1_eb_string + 16;

    pub const klatin1_ed_string: u32 = Self::klatin1_ec_string + 16;

    pub const klatin1_ee_string: u32 = Self::klatin1_ed_string + 16;

    pub const klatin1_ef_string: u32 = Self::klatin1_ee_string + 16;

    pub const klatin1_f0_string: u32 = Self::klatin1_ef_string + 16;

    pub const klatin1_f1_string: u32 = Self::klatin1_f0_string + 16;

    pub const klatin1_f2_string: u32 = Self::klatin1_f1_string + 16;

    pub const klatin1_f3_string: u32 = Self::klatin1_f2_string + 16;

    pub const klatin1_f4_string: u32 = Self::klatin1_f3_string + 16;

    pub const klatin1_f5_string: u32 = Self::klatin1_f4_string + 16;

    pub const klatin1_f6_string: u32 = Self::klatin1_f5_string + 16;

    pub const klatin1_f7_string: u32 = Self::klatin1_f6_string + 16;

    pub const klatin1_f8_string: u32 = Self::klatin1_f7_string + 16;

    pub const klatin1_f9_string: u32 = Self::klatin1_f8_string + 16;

    pub const klatin1_fa_string: u32 = Self::klatin1_f9_string + 16;

    pub const klatin1_fb_string: u32 = Self::klatin1_fa_string + 16;

    pub const klatin1_fc_string: u32 = Self::klatin1_fb_string + 16;

    pub const klatin1_fd_string: u32 = Self::klatin1_fc_string + 16;

    pub const klatin1_fe_string: u32 = Self::klatin1_fd_string + 16;

    pub const klatin1_ff_string: u32 = Self::klatin1_fe_string + 16;

    pub const kadd_string: u32 = Self::klatin1_ff_string + 16;

    pub const kAggregateError_string: u32 = Self::kadd_string + 16;

    pub const kalphabet_string: u32 = Self::kAggregateError_string + 28;

    pub const kalways_string: u32 = Self::kalphabet_string + 20;

    pub const kanonymous_string: u32 = Self::kalways_string + 20;

    pub const kapply_string: u32 = Self::kanonymous_string + 24;

    pub const kArguments_string: u32 = Self::kapply_string + 20;

    pub const karguments_string: u32 = Self::kArguments_string + 24;

    pub const karguments_to_string: u32 = Self::karguments_string + 24;

    pub const kArray_string: u32 = Self::karguments_to_string + 32;

    pub const karray_to_string: u32 = Self::kArray_string + 20;

    pub const kArrayBuffer_string: u32 = Self::karray_to_string + 28;

    pub const kArrayIterator_string: u32 = Self::kArrayBuffer_string + 24;

    pub const kas_string: u32 = Self::kArrayIterator_string + 28;

    pub const kassert_string: u32 = Self::kas_string + 16;

    pub const kasync_string: u32 = Self::kassert_string + 20;

    pub const kauto_string: u32 = Self::kasync_string + 20;

    pub const kBigInt64Array_string: u32 = Self::kauto_string + 16;

    pub const kBigInt_string: u32 = Self::kBigInt64Array_string + 28;

    pub const kbigint_string: u32 = Self::kBigInt_string + 20;

    pub const kBigUint64Array_string: u32 = Self::kbigint_string + 20;

    pub const kbind_string: u32 = Self::kBigUint64Array_string + 28;

    pub const kblank_string: u32 = Self::kbind_string + 16;

    pub const kBoolean_string: u32 = Self::kblank_string + 20;

    pub const kboolean_string: u32 = Self::kBoolean_string + 20;

    pub const kboolean_to_string: u32 = Self::kboolean_string + 20;

    pub const kbound__string: u32 = Self::kboolean_to_string + 28;

    pub const kbuffer_string: u32 = Self::kbound__string + 20;

    pub const kbyte_length_string: u32 = Self::kbuffer_string + 20;

    pub const kbyte_offset_string: u32 = Self::kbyte_length_string + 24;

    pub const kcalendar_string: u32 = Self::kbyte_offset_string + 24;

    pub const kcalendarId_string: u32 = Self::kcalendar_string + 20;

    pub const kcalendarName_string: u32 = Self::kcalendarId_string + 24;

    pub const kcallee_string: u32 = Self::kcalendarName_string + 24;

    pub const kcaller_string: u32 = Self::kcallee_string + 20;

    pub const kcause_string: u32 = Self::kcaller_string + 20;

    pub const kcharacter_string: u32 = Self::kcause_string + 20;

    pub const kcode_string: u32 = Self::kcharacter_string + 24;

    pub const kcolumn_string: u32 = Self::kcode_string + 16;

    pub const kCompileError_string: u32 = Self::kcolumn_string + 20;

    pub const kcomputed_string: u32 = Self::kCompileError_string + 24;

    pub const kconjunction_string: u32 = Self::kcomputed_string + 24;

    pub const kconsole_string: u32 = Self::kconjunction_string + 24;

    pub const kconstrain_string: u32 = Self::kconsole_string + 20;

    pub const kconstruct_string: u32 = Self::kconstrain_string + 24;

    pub const kcurrent_string: u32 = Self::kconstruct_string + 24;

    pub const kDate_string: u32 = Self::kcurrent_string + 20;

    pub const kdate_to_string: u32 = Self::kDate_string + 16;

    pub const kdateAdd_string: u32 = Self::kdate_to_string + 28;

    pub const kdateFromFields_string: u32 = Self::kdateAdd_string + 20;

    pub const kdateUntil_string: u32 = Self::kdateFromFields_string + 28;

    pub const kday_string: u32 = Self::kdateUntil_string + 24;

    pub const kdayOfWeek_string: u32 = Self::kday_string + 16;

    pub const kdayOfYear_string: u32 = Self::kdayOfWeek_string + 24;

    pub const kdays_string: u32 = Self::kdayOfYear_string + 24;

    pub const kdaysInMonth_string: u32 = Self::kdays_string + 16;

    pub const kdaysInWeek_string: u32 = Self::kdaysInMonth_string + 24;

    pub const kdaysInYear_string: u32 = Self::kdaysInWeek_string + 24;

    pub const kdefault_string: u32 = Self::kdaysInYear_string + 24;

    pub const kdefer_string: u32 = Self::kdefault_string + 20;

    pub const kDeferred_Module_string: u32 = Self::kdefer_string + 20;

    pub const kdefineProperty_string: u32 = Self::kDeferred_Module_string + 28;

    pub const kdeleteProperty_string: u32 = Self::kdefineProperty_string + 28;

    pub const kdetached_string: u32 = Self::kdeleteProperty_string + 28;

    pub const kdirection_string: u32 = Self::kdetached_string + 20;

    pub const kdisambiguation_string: u32 = Self::kdirection_string + 24;

    pub const kdisjunction_string: u32 = Self::kdisambiguation_string + 28;

    pub const kdisposed_string: u32 = Self::kdisjunction_string + 24;

    pub const kdone_string: u32 = Self::kdisposed_string + 20;

    pub const kdot_brand_string: u32 = Self::kdone_string + 16;

    pub const kdot_catch_string: u32 = Self::kdot_brand_string + 20;

    pub const kdot_default_string: u32 = Self::kdot_catch_string + 20;

    pub const kdot_for_string: u32 = Self::kdot_default_string + 20;

    pub const kdot_generator_object_string: u32 = Self::kdot_for_string + 16;

    pub const kdot_home_object_string: u32 = Self::kdot_generator_object_string + 32;

    pub const kdot_new_target_string: u32 = Self::kdot_home_object_string + 24;

    pub const kdot_repl_result_string: u32 = Self::kdot_new_target_string + 24;

    pub const kdot_result_string: u32 = Self::kdot_repl_result_string + 24;

    pub const kdot_static_home_object_string: u32 = Self::kdot_result_string + 20;

    pub const kdot_switch_tag_string: u32 = Self::kdot_static_home_object_string + 32;

    pub const kdot_this_function_string: u32 = Self::kdot_switch_tag_string + 24;

    pub const kdotAll_string: u32 = Self::kdot_this_function_string + 28;

    pub const kelement_string: u32 = Self::kdotAll_string + 20;

    pub const kepochMilliseconds_string: u32 = Self::kelement_string + 20;

    pub const kepochNanoseconds_string: u32 = Self::kepochMilliseconds_string + 32;

    pub const kera_string: u32 = Self::kepochNanoseconds_string + 28;

    pub const keraYear_string: u32 = Self::kera_string + 16;

    pub const kError_string: u32 = Self::keraYear_string + 20;

    pub const kerror_string: u32 = Self::kError_string + 20;

    pub const kerror_to_string: u32 = Self::kerror_string + 20;

    pub const kerrors_string: u32 = Self::kerror_to_string + 28;

    pub const keval_string: u32 = Self::kerrors_string + 20;

    pub const kEvalError_string: u32 = Self::keval_string + 16;

    pub const kexception_string: u32 = Self::kEvalError_string + 24;

    pub const kexec_string: u32 = Self::kexception_string + 24;

    pub const kfalse_string: u32 = Self::kexec_string + 16;

    pub const kfields_string: u32 = Self::kfalse_string + 20;

    pub const kFinalizationRegistry_string: u32 = Self::kfields_string + 20;

    pub const kflags_string: u32 = Self::kFinalizationRegistry_string + 32;

    pub const kFloat16Array_string: u32 = Self::kflags_string + 20;

    pub const kFloat32Array_string: u32 = Self::kFloat16Array_string + 24;

    pub const kFloat64Array_string: u32 = Self::kFloat32Array_string + 24;

    pub const kfractionalSecondDigits_string: u32 = Self::kFloat64Array_string + 24;

    pub const kfrom_string: u32 = Self::kfractionalSecondDigits_string + 36;

    pub const kfunction_native_code_string: u32 = Self::kfrom_string + 16;

    pub const kFunction_prototype_apply_string: u32 = Self::kfunction_native_code_string + 44;

    pub const kFunction_prototype_call_string: u32 = Self::kFunction_prototype_apply_string + 36;

    pub const kFunction_string: u32 = Self::kFunction_prototype_call_string + 36;

    pub const kfunction_string: u32 = Self::kFunction_string + 20;

    pub const kfunction_to_string: u32 = Self::kfunction_string + 20;

    pub const kGenerator_string: u32 = Self::kfunction_to_string + 32;

    pub const kget_space_string: u32 = Self::kGenerator_string + 24;

    pub const kget_string: u32 = Self::kget_space_string + 16;

    pub const kgetOffsetNanosecondsFor_string: u32 = Self::kget_string + 16;

    pub const kgetOwnPropertyDescriptor_string: u32 = Self::kgetOffsetNanosecondsFor_string + 36;

    pub const kgetPossibleInstantsFor_string: u32 = Self::kgetOwnPropertyDescriptor_string + 36;

    pub const kgetPrototypeOf_string: u32 = Self::kgetPossibleInstantsFor_string + 36;

    pub const kgetTimeZoneTransition_string: u32 = Self::kgetPrototypeOf_string + 28;

    pub const kglobal_string: u32 = Self::kgetTimeZoneTransition_string + 36;

    pub const kglobalThis_string: u32 = Self::kglobal_string + 20;

    pub const kgroups_string: u32 = Self::kglobalThis_string + 24;

    pub const kgrowable_string: u32 = Self::kgroups_string + 20;

    pub const khas_string: u32 = Self::kgrowable_string + 20;

    pub const khasIndices_string: u32 = Self::khas_string + 16;

    pub const khour_string: u32 = Self::khasIndices_string + 24;

    pub const khours_string: u32 = Self::khour_string + 16;

    pub const khoursInDay_string: u32 = Self::khours_string + 20;

    pub const kid_string: u32 = Self::khoursInDay_string + 24;

    pub const kignoreCase_string: u32 = Self::kid_string + 16;

    pub const killegal_access_string: u32 = Self::kignoreCase_string + 24;

    pub const killegal_argument_string: u32 = Self::killegal_access_string + 28;

    pub const kimmutable_string: u32 = Self::killegal_argument_string + 28;

    pub const kindex_string: u32 = Self::kimmutable_string + 24;

    pub const kindices_string: u32 = Self::kindex_string + 20;

    pub const kInfinity_string: u32 = Self::kindices_string + 20;

    pub const kinfinity_string: u32 = Self::kInfinity_string + 20;

    pub const kinLeapYear_string: u32 = Self::kinfinity_string + 20;

    pub const kinput_string: u32 = Self::kinLeapYear_string + 24;

    pub const kinstance_members_initializer_string: u32 = Self::kinput_string + 20;

    pub const kInt16Array_string: u32 = Self::kinstance_members_initializer_string + 44;

    pub const kInt32Array_string: u32 = Self::kInt16Array_string + 24;

    pub const kInt8Array_string: u32 = Self::kInt32Array_string + 24;

    pub const kisExtensible_string: u32 = Self::kInt8Array_string + 24;

    pub const kiso8601_string: u32 = Self::kisExtensible_string + 24;

    pub const kisoDay_string: u32 = Self::kiso8601_string + 20;

    pub const kisoHour_string: u32 = Self::kisoDay_string + 20;

    pub const kisoMicrosecond_string: u32 = Self::kisoHour_string + 20;

    pub const kisoMillisecond_string: u32 = Self::kisoMicrosecond_string + 28;

    pub const kisoMinute_string: u32 = Self::kisoMillisecond_string + 28;

    pub const kisoMonth_string: u32 = Self::kisoMinute_string + 24;

    pub const kisoNanosecond_string: u32 = Self::kisoMonth_string + 20;

    pub const kisoSecond_string: u32 = Self::kisoNanosecond_string + 28;

    pub const kisoYear_string: u32 = Self::kisoSecond_string + 24;

    pub const kIterator_string: u32 = Self::kisoYear_string + 20;

    pub const kjsMemoryEstimate_string: u32 = Self::kIterator_string + 20;

    pub const kjsMemoryRange_string: u32 = Self::kjsMemoryEstimate_string + 28;

    pub const kkeys_string: u32 = Self::kjsMemoryRange_string + 28;

    pub const klargestUnit_string: u32 = Self::kkeys_string + 16;

    pub const klast_chunk_handling_string: u32 = Self::klargestUnit_string + 24;

    pub const klastIndex_string: u32 = Self::klast_chunk_handling_string + 32;

    pub const klet_string: u32 = Self::klastIndex_string + 24;

    pub const kline_string: u32 = Self::klet_string + 16;

    pub const klinear_string: u32 = Self::kline_string + 16;

    pub const kLinkError_string: u32 = Self::klinear_string + 20;

    pub const klong_string: u32 = Self::kLinkError_string + 24;

    pub const kMap_string: u32 = Self::klong_string + 16;

    pub const kMapIterator_string: u32 = Self::kMap_string + 16;

    pub const kmax_byte_length_string: u32 = Self::kMapIterator_string + 24;

    pub const kmedium_string: u32 = Self::kmax_byte_length_string + 28;

    pub const kmergeFields_string: u32 = Self::kmedium_string + 20;

    pub const kmessage_string: u32 = Self::kmergeFields_string + 24;

    pub const kmeta_string: u32 = Self::kmessage_string + 20;

    pub const kmicrosecond_string: u32 = Self::kmeta_string + 16;

    pub const kmicroseconds_string: u32 = Self::kmicrosecond_string + 24;

    pub const kmillisecond_string: u32 = Self::kmicroseconds_string + 24;

    pub const kmilliseconds_string: u32 = Self::kmillisecond_string + 24;

    pub const kminus_Infinity_string: u32 = Self::kmilliseconds_string + 24;

    pub const kminute_string: u32 = Self::kminus_Infinity_string + 24;

    pub const kminutes_string: u32 = Self::kminute_string + 20;

    pub const kModule_string: u32 = Self::kminutes_string + 20;

    pub const kmonth_string: u32 = Self::kModule_string + 20;

    pub const kmonthCode_string: u32 = Self::kmonth_string + 20;

    pub const kmonthDayFromFields_string: u32 = Self::kmonthCode_string + 24;

    pub const kmonths_string: u32 = Self::kmonthDayFromFields_string + 32;

    pub const kmonthsInYear_string: u32 = Self::kmonths_string + 20;

    pub const kmultiline_string: u32 = Self::kmonthsInYear_string + 24;

    pub const kNaN_string: u32 = Self::kmultiline_string + 24;

    pub const knanosecond_string: u32 = Self::kNaN_string + 16;

    pub const knanoseconds_string: u32 = Self::knanosecond_string + 24;

    pub const knarrow_string: u32 = Self::knanoseconds_string + 24;

    pub const knative_string: u32 = Self::knarrow_string + 20;

    pub const kNFC_string: u32 = Self::knative_string + 20;

    pub const kNFD_string: u32 = Self::kNFC_string + 16;

    pub const kNFKC_string: u32 = Self::kNFD_string + 16;

    pub const kNFKD_string: u32 = Self::kNFKC_string + 16;

    pub const knot_equal_string: u32 = Self::kNFKD_string + 16;

    pub const knull_string: u32 = Self::knot_equal_string + 24;

    pub const knull_to_string: u32 = Self::knull_string + 16;

    pub const kNumber_string: u32 = Self::knull_to_string + 28;

    pub const knumber_string: u32 = Self::kNumber_string + 20;

    pub const knumber_to_string: u32 = Self::knumber_string + 20;

    pub const kObject_prototype_string: u32 = Self::knumber_to_string + 28;

    pub const kObject_string: u32 = Self::kObject_prototype_string + 28;

    pub const kobject_string: u32 = Self::kObject_string + 20;

    pub const kobject_to_string: u32 = Self::kobject_string + 20;

    pub const koffset_string: u32 = Self::kobject_to_string + 28;

    pub const koffsetNanoseconds_string: u32 = Self::koffset_string + 20;

    pub const kok_string: u32 = Self::koffsetNanoseconds_string + 32;

    pub const kother_string: u32 = Self::kok_string + 16;

    pub const koverflow_string: u32 = Self::kother_string + 20;

    pub const kownKeys_string: u32 = Self::koverflow_string + 20;

    pub const kpercent_string: u32 = Self::kownKeys_string + 20;

    pub const kplainDate_string: u32 = Self::kpercent_string + 20;

    pub const kplainTime_string: u32 = Self::kplainDate_string + 24;

    pub const kposition_string: u32 = Self::kplainTime_string + 24;

    pub const kpreventExtensions_string: u32 = Self::kposition_string + 20;

    pub const kprivate_constructor_string: u32 = Self::kpreventExtensions_string + 32;

    pub const kPromise_string: u32 = Self::kprivate_constructor_string + 24;

    pub const kpromise_string: u32 = Self::kPromise_string + 20;

    pub const kproto_string: u32 = Self::kpromise_string + 20;

    pub const kproxy_string: u32 = Self::kproto_string + 24;

    pub const kProxy_string: u32 = Self::kproxy_string + 20;

    pub const kquery_colon_string: u32 = Self::kProxy_string + 20;

    pub const kRangeError_string: u32 = Self::kquery_colon_string + 16;

    pub const kraw_json_string: u32 = Self::kRangeError_string + 24;

    pub const kraw_string: u32 = Self::kraw_json_string + 20;

    pub const kread_string: u32 = Self::kraw_string + 16;

    pub const kReferenceError_string: u32 = Self::kread_string + 16;

    pub const kReflectGet_string: u32 = Self::kReferenceError_string + 28;

    pub const kReflectHas_string: u32 = Self::kReflectGet_string + 24;

    pub const kRegExp_string: u32 = Self::kReflectHas_string + 24;

    pub const kregexp_to_string: u32 = Self::kRegExp_string + 20;

    pub const kreject_string: u32 = Self::kregexp_to_string + 28;

    pub const krelativeTo_string: u32 = Self::kreject_string + 20;

    pub const kresizable_string: u32 = Self::krelativeTo_string + 24;

    pub const kResizableArrayBuffer_string: u32 = Self::kresizable_string + 24;

    pub const kreturn_string: u32 = Self::kResizableArrayBuffer_string + 32;

    pub const krevoke_string: u32 = Self::kreturn_string + 20;

    pub const kroundingIncrement_string: u32 = Self::krevoke_string + 20;

    pub const kroundingMode_string: u32 = Self::kroundingIncrement_string + 32;

    pub const kRuntimeError_string: u32 = Self::kroundingMode_string + 24;

    pub const kScript_string: u32 = Self::kRuntimeError_string + 24;

    pub const kscript_string: u32 = Self::kScript_string + 20;

    pub const ksecond_string: u32 = Self::kscript_string + 20;

    pub const kseconds_string: u32 = Self::ksecond_string + 20;

    pub const ksentence_string: u32 = Self::kseconds_string + 20;

    pub const kset_space_string: u32 = Self::ksentence_string + 20;

    pub const kSet_string: u32 = Self::kset_space_string + 16;

    pub const kset_string: u32 = Self::kSet_string + 16;

    pub const kSetIterator_string: u32 = Self::kset_string + 16;

    pub const ksetPrototypeOf_string: u32 = Self::kSetIterator_string + 24;

    pub const kShadowRealm_string: u32 = Self::ksetPrototypeOf_string + 28;

    pub const kSharedArrayBuffer_string: u32 = Self::kShadowRealm_string + 24;

    pub const kshort_string: u32 = Self::kSharedArrayBuffer_string + 32;

    pub const ksign_string: u32 = Self::kshort_string + 20;

    pub const ksize_string: u32 = Self::ksign_string + 16;

    pub const ksmallestUnit_string: u32 = Self::ksize_string + 16;

    pub const ksource_string: u32 = Self::ksmallestUnit_string + 24;

    pub const ksourceText_string: u32 = Self::ksource_string + 20;

    pub const kstack_string: u32 = Self::ksourceText_string + 24;

    pub const kstackTraceLimit_string: u32 = Self::kstack_string + 20;

    pub const kstatic_initializer_string: u32 = Self::kstackTraceLimit_string + 28;

    pub const ksticky_string: u32 = Self::kstatic_initializer_string + 32;

    pub const kString_string: u32 = Self::ksticky_string + 20;

    pub const kstring_string: u32 = Self::kString_string + 20;

    pub const kstring_to_string: u32 = Self::kstring_string + 20;

    pub const ksuppressed_string: u32 = Self::kstring_to_string + 28;

    pub const kSuppressedError_string: u32 = Self::ksuppressed_string + 24;

    pub const kSuspendError_string: u32 = Self::kSuppressedError_string + 28;

    pub const kSymbol_iterator_string: u32 = Self::kSuspendError_string + 24;

    pub const kSymbol_match_all_string: u32 = Self::kSymbol_iterator_string + 28;

    pub const kSymbol_replace_string: u32 = Self::kSymbol_match_all_string + 28;

    pub const ksymbol_species_string: u32 = Self::kSymbol_replace_string + 28;

    pub const kSymbol_species_string: u32 = Self::ksymbol_species_string + 28;

    pub const kSymbol_split_string: u32 = Self::kSymbol_species_string + 28;

    pub const kSymbol_string: u32 = Self::kSymbol_split_string + 24;

    pub const ksymbol_string: u32 = Self::kSymbol_string + 20;

    pub const kSyntaxError_string: u32 = Self::ksymbol_string + 20;

    pub const ktarget_string: u32 = Self::kSyntaxError_string + 24;

    pub const kthis_string: u32 = Self::ktarget_string + 20;

    pub const kthrow_string: u32 = Self::kthis_string + 16;

    pub const ktimed_out_string: u32 = Self::kthrow_string + 20;

    pub const ktimeZone_string: u32 = Self::ktimed_out_string + 24;

    pub const ktimeZoneId_string: u32 = Self::ktimeZone_string + 20;

    pub const ktimeZoneName_string: u32 = Self::ktimeZoneId_string + 24;

    pub const ktoJSON_string: u32 = Self::ktimeZoneName_string + 24;

    pub const ktoString_string: u32 = Self::ktoJSON_string + 20;

    pub const ktotal_string: u32 = Self::ktoString_string + 20;

    pub const ktrue_string: u32 = Self::ktotal_string + 20;

    pub const kTypedArrayLength_string: u32 = Self::ktrue_string + 16;

    pub const kTypeError_string: u32 = Self::kTypedArrayLength_string + 44;

    pub const kUint16Array_string: u32 = Self::kTypeError_string + 24;

    pub const kUint32Array_string: u32 = Self::kUint16Array_string + 24;

    pub const kUint8Array_string: u32 = Self::kUint32Array_string + 24;

    pub const kUint8ClampedArray_string: u32 = Self::kUint8Array_string + 24;

    pub const kundefined_string: u32 = Self::kUint8ClampedArray_string + 32;

    pub const kundefined_to_string: u32 = Self::kundefined_string + 24;

    pub const kunicode_string: u32 = Self::kundefined_to_string + 32;

    pub const kunicodeSets_string: u32 = Self::kunicode_string + 20;

    pub const kunit_string: u32 = Self::kunicodeSets_string + 24;

    pub const kURIError_string: u32 = Self::kunit_string + 16;

    pub const kUTC_string: u32 = Self::kURIError_string + 20;

    pub const kWeakMap_string: u32 = Self::kUTC_string + 16;

    pub const kWeakRef_string: u32 = Self::kWeakMap_string + 20;

    pub const kWeakSet_string: u32 = Self::kWeakRef_string + 20;

    pub const kWebAssemblyException_string: u32 = Self::kWeakSet_string + 20;

    pub const kWebAssemblyModule_string: u32 = Self::kWebAssemblyException_string + 36;

    pub const kweek_string: u32 = Self::kWebAssemblyModule_string + 32;

    pub const kweekOfYear_string: u32 = Self::kweek_string + 16;

    pub const kweeks_string: u32 = Self::kweekOfYear_string + 24;

    pub const kwith_string: u32 = Self::kweeks_string + 20;

    pub const kword_string: u32 = Self::kwith_string + 16;

    pub const kwritten_string: u32 = Self::kword_string + 16;

    pub const kyear_string: u32 = Self::kwritten_string + 20;

    pub const kyearMonthFromFields_string: u32 = Self::kyear_string + 16;

    pub const kyearOfWeek_string: u32 = Self::kyearMonthFromFields_string + 32;

    pub const kyears_string: u32 = Self::kyearOfWeek_string + 24;

    pub const karray_buffer_wasm_memory_symbol: u32 = Self::kyears_string + 20;

    pub const kcall_site_info_symbol: u32 = Self::karray_buffer_wasm_memory_symbol + 16;

    pub const kclass_fields_symbol: u32 = Self::kcall_site_info_symbol + 16;

    pub const kclass_positions_symbol: u32 = Self::kclass_fields_symbol + 16;

    pub const kdetached_symbol: u32 = Self::kclass_positions_symbol + 16;

    pub const kerror_end_pos_symbol: u32 = Self::kdetached_symbol + 16;

    pub const kerror_message_symbol: u32 = Self::kerror_end_pos_symbol + 16;

    pub const kerror_script_symbol: u32 = Self::kerror_message_symbol + 16;

    pub const kerror_stack_symbol: u32 = Self::kerror_script_symbol + 16;

    pub const kerror_start_pos_symbol: u32 = Self::kerror_stack_symbol + 16;

    pub const kfrozen_symbol: u32 = Self::kerror_start_pos_symbol + 16;

    pub const kinterpreter_trampoline_symbol: u32 = Self::kfrozen_symbol + 16;

    pub const knative_context_index_symbol: u32 = Self::kinterpreter_trampoline_symbol + 16;

    pub const knonextensible_symbol: u32 = Self::knative_context_index_symbol + 16;

    pub const kpromise_debug_message_symbol: u32 = Self::knonextensible_symbol + 16;

    pub const kpromise_forwarding_handler_symbol: u32 = Self::kpromise_debug_message_symbol + 16;

    pub const kpromise_handled_by_symbol: u32 = Self::kpromise_forwarding_handler_symbol + 16;

    pub const kpromise_awaited_by_symbol: u32 = Self::kpromise_handled_by_symbol + 16;

    pub const kregexp_result_regexp_input_symbol: u32 = Self::kpromise_awaited_by_symbol + 16;

    pub const kregexp_result_regexp_last_index_symbol: u32 = Self::kregexp_result_regexp_input_symbol + 16;

    pub const ksealed_symbol: u32 = Self::kregexp_result_regexp_last_index_symbol + 16;

    pub const ktemplate_literal_function_literal_id_symbol: u32 = Self::ksealed_symbol + 16;

    pub const ktemplate_literal_slot_id_symbol: u32 = Self::ktemplate_literal_function_literal_id_symbol + 16;

    pub const kwasm_cross_instance_call_symbol: u32 = Self::ktemplate_literal_slot_id_symbol + 16;

    pub const kwasm_exception_tag_symbol: u32 = Self::kwasm_cross_instance_call_symbol + 16;

    pub const kwasm_exception_values_symbol: u32 = Self::kwasm_exception_tag_symbol + 16;

    pub const kwasm_uncatchable_symbol: u32 = Self::kwasm_exception_values_symbol + 16;

    pub const kwasm_debug_proxy_cache_symbol: u32 = Self::kwasm_uncatchable_symbol + 16;

    pub const kwasm_debug_proxy_names_symbol: u32 = Self::kwasm_debug_proxy_cache_symbol + 16;

    pub const kasync_iterator_symbol: u32 = Self::kwasm_debug_proxy_names_symbol + 16;

    pub const kintl_fallback_symbol: u32 = Self::kasync_iterator_symbol + 48;

    pub const kmatch_symbol: u32 = Self::kintl_fallback_symbol + 56;

    pub const ksearch_symbol: u32 = Self::kmatch_symbol + 40;

    pub const kunscopables_symbol: u32 = Self::ksearch_symbol + 44;

    pub const kdispose_symbol: u32 = Self::kunscopables_symbol + 48;

    pub const kasync_dispose_symbol: u32 = Self::kdispose_symbol + 44;

    pub const khas_instance_symbol: u32 = Self::kasync_dispose_symbol + 48;

    pub const kto_string_tag_symbol: u32 = Self::khas_instance_symbol + 48;

    pub const kconstructor_string: u32 = Self::kto_string_tag_symbol + 120;

    pub const knext_string: u32 = Self::kconstructor_string + 24;

    pub const kresolve_string: u32 = Self::knext_string + 16;

    pub const kthen_string: u32 = Self::kresolve_string + 20;

    pub const kvalueOf_string: u32 = Self::kthen_string + 16;

    pub const kiterator_symbol: u32 = Self::kvalueOf_string + 20;

    pub const kmatch_all_symbol: u32 = Self::kiterator_symbol + 16;

    pub const kreplace_symbol: u32 = Self::kmatch_all_symbol + 16;

    pub const kspecies_symbol: u32 = Self::kreplace_symbol + 16;

    pub const ksplit_symbol: u32 = Self::kspecies_symbol + 16;

    pub const kto_primitive_symbol: u32 = Self::ksplit_symbol + 16;

    pub const kis_concat_spreadable_symbol: u32 = Self::kto_primitive_symbol + 16;

    pub const kEmptySlowElementDictionary: u32 = Self::kis_concat_spreadable_symbol + 16;

    pub const kEmptySymbolTable: u32 = Self::kEmptySlowElementDictionary + 36;

    pub const kEmptyOrderedHashMap: u32 = Self::kEmptySymbolTable + 28;

    pub const kEmptyOrderedHashSet: u32 = Self::kEmptyOrderedHashMap + 20;

    pub const kEmptyFeedbackMetadata: u32 = Self::kEmptyOrderedHashSet + 20;

    pub const kGlobalThisBindingScopeInfo: u32 = Self::kEmptyFeedbackMetadata + 12;

    pub const kEmptyFunctionScopeInfo: u32 = Self::kGlobalThisBindingScopeInfo + 32;

    pub const kNativeScopeInfo: u32 = Self::kEmptyFunctionScopeInfo + 40;

    pub const kShadowRealmScopeInfo: u32 = Self::kNativeScopeInfo + 24;

    pub const kManyClosuresCell: u32 = Self::kShadowRealmScopeInfo + 24;

    pub const kPreallocatedNumberStringTable: u32 = Self::kManyClosuresCell + 16;

    pub const kTheHoleValue: u32 = 0xfffd;

    pub const kPropertyCellHoleValue: u32 = 0x2fffd;

    // -- End of page 0 --
    pub const kHashTableHoleValue: u32 = 0x4fffd;

    pub const kPromiseHoleValue: u32 = 0x6fffd;

    pub const kTdzHoleValue: u32 = 0x8fffd;

    pub const kUninitializedValue: u32 = 0xafffd;

    // -- End of page 2 --
    pub const kArgumentsMarker: u32 = 0xcfffd;

    pub const kTerminationException: u32 = 0xefffd;

    // -- End of page 3 --
    pub const kException: u32 = 0x10fffd;

    pub const kOptimizedOut: u32 = 0x12fffd;

    // -- End of page 4 --
    pub const kStaleRegister: u32 = 0x14fffd;

    pub const kSelfReferenceMarker: u32 = 0x16fffd;

    // -- End of page 5 --
    pub const kBasicBlockCountersMarker: u32 = 0x18fffd;

    pub const kWasmNull: u32 = 0x1a0001;

    pub const kNoOpNamedInterceptorInfo: u32 = 0x1b00a1;

    pub const kNoOpIndexedInterceptorInfo: u32 = 0x1b00f5;

    pub const kLastAllocatedRoot: u32 = 0x1b00f5;
}

pub static StaticReadOnlyRootsPointerTable: rt::Const<array_u32_1032> = rt::Const::new(array_u32_1032 {
    __elems_: [
        17, 65533, 45, 113, 85, 73, 3641, 3665, 3681, 2477, 1501, 1821, 2397, 3085, 1101, 261, 341, 3525, 2797, 2845,
        1301, 3045, 2597, 1621, 2049, 3945, 3969, 2021, 2061, 2037, 2837, 24437, 851965, 1114109, 327677, 1245181,
        458749, 196605, 1376253, 983037, 589821, 720893, 1141, 1661, 1381, 1421, 1461, 3405, 3365, 1341, 2157, 2885,
        7033, 7913, 6793, 2437, 2197, 2237, 2317, 7953, 3245, 3445, 3005, 2357, 2117, 3165, 6753, 2925, 3285, 6993,
        7993, 2965, 6593, 6633, 3125, 3485, 7073, 3325, 2077, 6913, 6953, 6713, 6673, 2637, 2677, 2717, 7233, 3205,
        7273, 7473, 7713, 7513, 7593, 7633, 7673, 1781, 6873, 6833, 7873, 5953, 7153, 3565, 8073, 2757, 8033, 7193,
        1581, 1741, 7113, 8273, 2277, 1701, 7353, 7793, 7833, 7393, 7313, 7433, 7553, 7753, 2557, 2517, 1541, 8113,
        8153, 8193, 8233, 221, 861, 901, 1021, 1061, 941, 981, 781, 821, 301, 381, 421, 461, 501, 541, 581, 181, 141,
        741, 701, 661, 621, 1181, 1221, 1261, 1901, 1861, 6113, 6153, 6193, 6233, 6273, 6313, 6353, 5993, 6393, 6033,
        6433, 6073, 6473, 6513, 6553, 3937, 8373, 8389, 8401, 24201, 24265, 24285, 24305, 3869, 3913, 8421, 1769633,
        1769717, 8361, 2029, 4013, 4025, 4037, 4049, 4001, 4061, 8313, 8325, 8337, 8349, 1507325, 1638397, 24317,
        24349, 24389, 24413, 24237, 3977, 3605, 24453, 1703937, 3701, 3725, 3749, 3769, 8453, 8477, 8509, 8529, 8553,
        8577, 8601, 8621, 8645, 8661, 8681, 8705, 8729, 8749, 8777, 8797, 8825, 8849, 8873, 8901, 8925, 8949, 8969,
        8989, 9009, 9029, 9053, 9077, 9097, 9125, 9157, 9189, 9209, 9229, 9249, 9277, 9297, 9317, 9345, 9365, 9393,
        9421, 9437, 9461, 9481, 9501, 9517, 9533, 9549, 9565, 9585, 9605, 9629, 9653, 9677, 9697, 9721, 9745, 9769,
        9785, 9817, 9841, 9861, 9885, 9901, 9921, 9949, 9977, 9997, 10013, 10033, 10053, 10081, 10101, 10121, 10137,
        10173, 10209, 10241, 10273, 10289, 10313, 10349, 10381, 10417, 10433, 10457, 10485, 10513, 10541, 10557, 10589,
        10613, 10633, 10653, 10669, 10689, 10709, 10737, 10765, 10785, 10805, 10829, 10849, 10869, 10889, 10913, 10941,
        10957, 10981, 11009, 11029, 11057, 11077, 11101, 11117, 11137, 11161, 11181, 11205, 11225, 11253, 11273, 11289,
        11309, 11333, 11357, 11389, 11409, 11429, 11445, 11465, 11485, 11505, 11529, 11553, 11573, 11593, 11613, 11637,
        11657, 11677, 11701, 11717, 11733, 11749, 11765, 11781, 11797, 11813, 11829, 11845, 11861, 11877, 11893, 11909,
        11925, 11941, 11957, 11973, 11989, 12005, 12021, 12037, 12053, 12069, 12085, 12101, 12117, 12133, 12149, 12165,
        12181, 12197, 12213, 12229, 12245, 12261, 12277, 12293, 12309, 12325, 12341, 12357, 12373, 12389, 12405, 12421,
        12437, 12453, 12469, 12485, 12501, 12517, 12533, 12549, 12565, 12581, 12597, 12613, 12629, 12645, 12661, 12677,
        12693, 12709, 12725, 12741, 12757, 12773, 12789, 12805, 12821, 12837, 12853, 12869, 12885, 12901, 12917, 12933,
        12949, 12965, 12981, 12997, 13013, 13029, 13045, 13061, 13077, 13093, 13109, 13125, 13141, 13157, 13173, 13189,
        13205, 13221, 13237, 13253, 13269, 13285, 13301, 13317, 13333, 13349, 13365, 13381, 13397, 13413, 13429, 13445,
        13461, 13477, 13493, 13509, 13525, 13541, 13557, 13573, 13589, 13605, 13621, 13637, 13653, 13669, 13685, 13701,
        13717, 13733, 13749, 13765, 13781, 13797, 13813, 13829, 13845, 13861, 13877, 13893, 13909, 13925, 13941, 13957,
        13973, 13989, 14005, 14021, 14037, 14053, 14069, 14085, 14101, 14117, 14133, 14149, 14165, 14181, 14197, 14213,
        14229, 14245, 14261, 14277, 14293, 14309, 14325, 14341, 14357, 14373, 14389, 14405, 14421, 14437, 14453, 14469,
        14485, 14501, 14517, 14533, 14549, 14565, 14581, 14597, 14613, 14629, 14645, 14661, 14677, 14693, 14709, 14725,
        14741, 14757, 14773, 14789, 14805, 14821, 14837, 14853, 14869, 14885, 14901, 14917, 14933, 14949, 14965, 14981,
        14997, 15013, 15029, 15045, 15061, 15077, 15093, 15109, 15125, 15141, 15157, 15173, 15189, 15205, 15221, 15237,
        15253, 15269, 15285, 15301, 15317, 15333, 15349, 15365, 15381, 15397, 15413, 15429, 15445, 15461, 15477, 15493,
        15509, 15525, 15541, 15557, 15573, 15589, 15605, 15621, 15637, 15653, 15669, 15685, 15701, 15717, 15733, 15749,
        15765, 15781, 15797, 15813, 15841, 15861, 15881, 15905, 15925, 15949, 15973, 16005, 16025, 16053, 16077, 16105,
        16121, 16141, 16161, 16177, 16205, 16225, 16245, 16273, 16289, 16309, 16329, 16349, 16377, 16397, 16417, 16441,
        16465, 16485, 16509, 16533, 16553, 16573, 16593, 16617, 16633, 16653, 16677, 16701, 16725, 16745, 16769, 16793,
        16813, 16829, 16857, 16877, 16905, 16929, 16945, 16969, 16993, 17009, 17033, 17057, 17081, 17101, 17121, 17149,
        17177, 17205, 17225, 17249, 17277, 17301, 17321, 17337, 17357, 17377, 17397, 17413, 17445, 17469, 17493, 17517,
        17537, 17569, 17593, 17621, 17641, 17661, 17693, 17721, 17737, 17757, 17777, 17797, 17825, 17845, 17861, 17885,
        17909, 17925, 17945, 17965, 17997, 18017, 18041, 18065, 18089, 18125, 18141, 18185, 18221, 18257, 18277, 18297,
        18329, 18353, 18369, 18385, 18421, 18457, 18493, 18521, 18557, 18577, 18601, 18621, 18641, 18657, 18681, 18697,
        18717, 18741, 18757, 18781, 18809, 18837, 18861, 18881, 18901, 18921, 18941, 18965, 18985, 19029, 19053, 19077,
        19101, 19125, 19145, 19165, 19185, 19213, 19241, 19265, 19285, 19313, 19337, 19357, 19377, 19405, 19433, 19449,
        19473, 19505, 19529, 19545, 19561, 19581, 19605, 19621, 19637, 19661, 19689, 19709, 19733, 19753, 19769, 19793,
        19817, 19841, 19865, 19889, 19909, 19929, 19949, 19969, 19993, 20025, 20045, 20069, 20093, 20109, 20133, 20157,
        20177, 20197, 20213, 20229, 20245, 20261, 20285, 20301, 20329, 20349, 20369, 20397, 20425, 20445, 20465, 20493,
        20513, 20545, 20561, 20581, 20601, 20621, 20641, 20665, 20689, 20709, 20741, 20765, 20785, 20805, 20829, 20849,
        20869, 20885, 20909, 20929, 20945, 20961, 20989, 21013, 21037, 21057, 21085, 21105, 21129, 21153, 21185, 21205,
        21225, 21257, 21281, 21305, 21325, 21345, 21365, 21385, 21405, 21421, 21437, 21453, 21477, 21505, 21529, 21561,
        21581, 21597, 21613, 21637, 21657, 21681, 21701, 21729, 21761, 21781, 21801, 21821, 21849, 21873, 21901, 21925,
        21953, 21981, 22009, 22037, 22065, 22089, 22109, 22129, 22153, 22173, 22189, 22209, 22233, 22253, 22277, 22301,
        22321, 22341, 22361, 22377, 22421, 22445, 22469, 22493, 22517, 22549, 22573, 22605, 22625, 22649, 22665, 22685,
        22701, 22721, 22741, 22761, 22797, 22829, 22845, 22869, 22889, 22905, 22921, 22941, 22957, 22989, 23013, 3789,
        3805, 3821, 3837, 3853, 23033, 23049, 23065, 23081, 23097, 23113, 23129, 23145, 23161, 23177, 23193, 23209,
        23225, 23241, 23257, 23273, 23289, 23305, 23321, 23337, 23353, 23369, 23385, 23401, 23417, 23433, 23449, 23465,
        23481, 23497, 23545, 23601, 23641, 23685, 23733, 23777, 23825, 23873, 4073, 4113, 4153, 4193, 4233, 4273, 4313,
        4353, 4393, 4433, 4473, 4513, 4553, 4593, 1941, 4633, 4673, 4713, 4753, 1981, 4793, 4833, 4873, 4913, 4953,
        4993, 5033, 5073, 5113, 5153, 5193, 5233, 5273, 5313, 5353, 5393, 5433, 5473, 5513, 5553, 23993, 24017, 24033,
        24053, 24069, 24089, 24105, 24121, 24137, 24153, 24169, 24185, 5593, 5633, 5673, 5713, 5753, 5793, 5833, 5873,
        5913, 1769513, 1769473, 1769553, 1769593,
    ],
});
