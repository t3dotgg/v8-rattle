// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

//! Where the read-only roots are, as compressed addresses in their order. mksnapshot writes this file.
//!
//! If the read-only heap has changed (a new root, or an object of another size), write new roots anywhere into this
//! list, set IS_OUT_OF_DATE, build mksnapshot without DCHECKs and run it. It makes the heap without this list,
//! writes a new static_roots.rs into the current folder, and stops. If the maps of strings have moved, a second
//! round is needed. mksnapshot says so.

use crate::src::execution::isolate::Isolate;
use crate::src::roots::roots::RootIndex;

pub const IS_OUT_OF_DATE: bool = false;

pub const UndefinedValue: u32 = 0x11;
pub const NullValue: u32 = UndefinedValue + 28;
pub const empty_string: u32 = NullValue + 28;
pub const FalseValue: u32 = empty_string + 12;
pub const TrueValue: u32 = FalseValue + 28;
pub const SharedSeqTwoByteStringMap: u32 = TrueValue + 28;
pub const SharedSeqOneByteStringMap: u32 = SharedSeqTwoByteStringMap + 40;
pub const SeqTwoByteStringMap: u32 = SharedSeqOneByteStringMap + 40;
pub const SeqOneByteStringMap: u32 = SeqTwoByteStringMap + 40;
pub const InternalizedTwoByteStringMap: u32 = SeqOneByteStringMap + 40;
pub const InternalizedOneByteStringMap: u32 = InternalizedTwoByteStringMap + 40;
pub const ExternalInternalizedTwoByteStringMap: u32 = InternalizedOneByteStringMap + 40;
pub const ExternalInternalizedOneByteStringMap: u32 = ExternalInternalizedTwoByteStringMap + 40;
pub const UncachedExternalInternalizedTwoByteStringMap: u32 = ExternalInternalizedOneByteStringMap + 40;
pub const UncachedExternalInternalizedOneByteStringMap: u32 = UncachedExternalInternalizedTwoByteStringMap + 40;
pub const UncachedExternalTwoByteStringMap: u32 = UncachedExternalInternalizedOneByteStringMap + 40;
pub const UncachedExternalOneByteStringMap: u32 = UncachedExternalTwoByteStringMap + 40;
pub const SharedUncachedExternalTwoByteStringMap: u32 = UncachedExternalOneByteStringMap + 40;
pub const SharedUncachedExternalOneByteStringMap: u32 = SharedUncachedExternalTwoByteStringMap + 40;
pub const SharedExternalTwoByteStringMap: u32 = SharedUncachedExternalOneByteStringMap + 40;
pub const SharedExternalOneByteStringMap: u32 = SharedExternalTwoByteStringMap + 40;
pub const ExternalTwoByteStringMap: u32 = SharedExternalOneByteStringMap + 40;
pub const ExternalOneByteStringMap: u32 = ExternalTwoByteStringMap + 40;
pub const ConsTwoByteStringMap: u32 = ExternalOneByteStringMap + 40;
pub const ConsOneByteStringMap: u32 = ConsTwoByteStringMap + 40;
pub const SlicedTwoByteStringMap: u32 = ConsOneByteStringMap + 40;
pub const SlicedOneByteStringMap: u32 = SlicedTwoByteStringMap + 40;
pub const ThinTwoByteStringMap: u32 = SlicedOneByteStringMap + 40;
pub const ThinOneByteStringMap: u32 = ThinTwoByteStringMap + 40;
pub const SymbolMap: u32 = ThinOneByteStringMap + 40;
pub const MetaMap: u32 = SymbolMap + 40;
pub const UndefinedMap: u32 = MetaMap + 40;
pub const NullMap: u32 = UndefinedMap + 40;
pub const BooleanMap: u32 = NullMap + 40;
pub const HeapNumberMap: u32 = BooleanMap + 40;
pub const BigIntMap: u32 = HeapNumberMap + 40;
pub const FreeSpaceMap: u32 = BigIntMap + 40;
pub const OnePointerFillerMap: u32 = FreeSpaceMap + 40;
pub const TwoPointerFillerMap: u32 = OnePointerFillerMap + 40;
pub const FixedArrayMap: u32 = TwoPointerFillerMap + 40;
pub const TrustedFixedArrayMap: u32 = FixedArrayMap + 40;
pub const ProtectedFixedArrayMap: u32 = TrustedFixedArrayMap + 40;
pub const WeakFixedArrayMap: u32 = ProtectedFixedArrayMap + 40;
pub const WeakHomomorphicFixedArrayMap: u32 = WeakFixedArrayMap + 40;
pub const TrustedWeakFixedArrayMap: u32 = WeakHomomorphicFixedArrayMap + 40;
pub const ProtectedWeakFixedArrayMap: u32 = TrustedWeakFixedArrayMap + 40;
pub const WeakArrayListMap: u32 = ProtectedWeakFixedArrayMap + 40;
pub const FixedCOWArrayMap: u32 = WeakArrayListMap + 40;
pub const DescriptorArrayMap: u32 = FixedCOWArrayMap + 40;
pub const HoleMap: u32 = DescriptorArrayMap + 40;
pub const CallSiteInfoMap: u32 = HoleMap + 40;
pub const EnumCacheMap: u32 = CallSiteInfoMap + 40;
pub const EmptyFixedArray: u32 = EnumCacheMap + 40;
pub const EmptyWeakFixedArray: u32 = EmptyFixedArray + 8;
pub const EmptyWeakArrayList: u32 = EmptyWeakFixedArray + 8;
pub const EmptyEnumCache: u32 = EmptyWeakArrayList + 12;
pub const EmptyDescriptorArray: u32 = EmptyEnumCache + 12;
pub const ScopeInfoMap: u32 = EmptyDescriptorArray + 16;
pub const ModuleInfoMap: u32 = ScopeInfoMap + 40;
pub const ClosureFeedbackCellArrayMap: u32 = ModuleInfoMap + 40;
pub const FeedbackVectorMap: u32 = ClosureFeedbackCellArrayMap + 40;
pub const ForeignMap: u32 = FeedbackVectorMap + 40;
pub const TrustedForeignMap: u32 = ForeignMap + 40;
pub const HashSeedWrapperMap: u32 = TrustedForeignMap + 40;
pub const MegaDomHandlerMap: u32 = HashSeedWrapperMap + 40;
pub const FixedDoubleArrayMap: u32 = MegaDomHandlerMap + 40;
pub const FeedbackMetadataArrayMap: u32 = FixedDoubleArrayMap + 40;
pub const ByteArrayMap: u32 = FeedbackMetadataArrayMap + 40;
pub const TrustedByteArrayMap: u32 = ByteArrayMap + 40;
pub const BytecodeArrayMap: u32 = TrustedByteArrayMap + 40;
pub const PropertyArrayMap: u32 = BytecodeArrayMap + 40;
pub const SmallOrderedHashMapMap: u32 = PropertyArrayMap + 40;
pub const SmallOrderedHashSetMap: u32 = SmallOrderedHashMapMap + 40;
pub const SmallOrderedNameDictionaryMap: u32 = SmallOrderedHashSetMap + 40;
pub const InstructionStreamMap: u32 = SmallOrderedNameDictionaryMap + 40;
pub const CellMap: u32 = InstructionStreamMap + 40;
pub const InvalidPrototypeValidityCell: u32 = CellMap + 40;
pub const GlobalPropertyCellMap: u32 = InvalidPrototypeValidityCell + 8;
pub const ContextCellMap: u32 = GlobalPropertyCellMap + 40;
pub const NoClosuresCellMap: u32 = ContextCellMap + 40;
pub const OneClosureCellMap: u32 = NoClosuresCellMap + 40;
pub const ManyClosuresCellMap: u32 = OneClosureCellMap + 40;
pub const TransitionArrayMap: u32 = ManyClosuresCellMap + 40;
pub const HashTableMap: u32 = TransitionArrayMap + 40;
pub const OrderedNameDictionaryMap: u32 = HashTableMap + 40;
pub const NameDictionaryMap: u32 = OrderedNameDictionaryMap + 40;
pub const SwissNameDictionaryMap: u32 = NameDictionaryMap + 40;
pub const GlobalDictionaryMap: u32 = SwissNameDictionaryMap + 40;
pub const NumberDictionaryMap: u32 = GlobalDictionaryMap + 40;
pub const RegisteredSymbolTableMap: u32 = NumberDictionaryMap + 40;
pub const ArrayListMap: u32 = RegisteredSymbolTableMap + 40;
pub const AccessorInfoMap: u32 = ArrayListMap + 40;
pub const InterceptorInfoMap: u32 = AccessorInfoMap + 40;
pub const PreparseDataMap: u32 = InterceptorInfoMap + 40;
pub const SharedFunctionInfoMap: u32 = PreparseDataMap + 40;
pub const CodeMap: u32 = SharedFunctionInfoMap + 40;
pub const HashSeed: u32 = CodeMap + 40;
pub const prototype_string: u32 = HashSeed + 36;
pub const name_string: u32 = prototype_string + 24;
pub const length_string: u32 = name_string + 16;
pub const enumerable_string: u32 = length_string + 20;
pub const configurable_string: u32 = enumerable_string + 24;
pub const value_string: u32 = configurable_string + 24;
pub const writable_string: u32 = value_string + 20;
pub const not_mapped_symbol: u32 = writable_string + 20;
pub const uninitialized_symbol: u32 = not_mapped_symbol + 16;
pub const megamorphic_symbol: u32 = uninitialized_symbol + 16;
pub const elements_transition_symbol: u32 = megamorphic_symbol + 16;
pub const mega_dom_symbol: u32 = elements_transition_symbol + 16;
pub const EmptyPropertyDictionary: u32 = mega_dom_symbol + 16;
pub const EmptyOrderedPropertyDictionary: u32 = EmptyPropertyDictionary + 44;
pub const EmptyByteArray: u32 = EmptyOrderedPropertyDictionary + 24;
pub const EmptyScopeInfo: u32 = EmptyByteArray + 8;
pub const EmptyPropertyArray: u32 = EmptyScopeInfo + 24;
pub const UndefinedContextCell: u32 = EmptyPropertyArray + 8;
pub const MinusZeroValue: u32 = UndefinedContextCell + 24;
pub const NanValue: u32 = MinusZeroValue + 12;
pub const UndefinedNanValue: u32 = NanValue + 12;
pub const HoleNanValue: u32 = UndefinedNanValue + 12;
pub const InfinityValue: u32 = HoleNanValue + 12;
pub const MinusInfinityValue: u32 = InfinityValue + 12;
pub const PromiseFulfillReactionJobTaskMap: u32 = MinusInfinityValue + 12;
pub const PromiseRejectReactionJobTaskMap: u32 = PromiseFulfillReactionJobTaskMap + 40;
pub const AsyncResumeTaskMap: u32 = PromiseRejectReactionJobTaskMap + 40;
pub const CallableTaskMap: u32 = AsyncResumeTaskMap + 40;
pub const CallbackTaskMap: u32 = CallableTaskMap + 40;
pub const PromiseResolveThenableJobTaskMap: u32 = CallbackTaskMap + 40;
pub const AccessCheckInfoMap: u32 = PromiseResolveThenableJobTaskMap + 40;
pub const AccessorPairMap: u32 = AccessCheckInfoMap + 40;
pub const AliasedArgumentsEntryMap: u32 = AccessorPairMap + 40;
pub const ArrayBoilerplateDescriptionMap: u32 = AliasedArgumentsEntryMap + 40;
pub const AsyncGeneratorRequestMap: u32 = ArrayBoilerplateDescriptionMap + 40;
pub const BreakPointMap: u32 = AsyncGeneratorRequestMap + 40;
pub const BreakPointInfoMap: u32 = BreakPointMap + 40;
pub const BytecodeWrapperMap: u32 = BreakPointInfoMap + 40;
pub const ClassBoilerplateMap: u32 = BytecodeWrapperMap + 40;
pub const ClassPositionsMap: u32 = ClassBoilerplateMap + 40;
pub const CodeWrapperMap: u32 = ClassPositionsMap + 40;
pub const DebugScriptScopeInfoMap: u32 = CodeWrapperMap + 40;
pub const ErrorStackDataMap: u32 = DebugScriptScopeInfoMap + 40;
pub const ForInEnumeratorHolderMap: u32 = ErrorStackDataMap + 40;
pub const FunctionTemplateRareDataMap: u32 = ForInEnumeratorHolderMap + 40;
pub const ModuleRequestMap: u32 = FunctionTemplateRareDataMap + 40;
pub const PromiseCapabilityMap: u32 = ModuleRequestMap + 40;
pub const PromiseReactionMap: u32 = PromiseCapabilityMap + 40;
pub const PropertyDescriptorObjectMap: u32 = PromiseReactionMap + 40;
pub const PrototypeInfoMap: u32 = PropertyDescriptorObjectMap + 40;
pub const PrototypeSharedClosureInfoMap: u32 = PrototypeInfoMap + 40;
pub const RegExpBoilerplateDescriptionMap: u32 = PrototypeSharedClosureInfoMap + 40;
pub const RegExpDataWrapperMap: u32 = RegExpBoilerplateDescriptionMap + 40;
pub const ScriptMap: u32 = RegExpDataWrapperMap + 40;
pub const ScriptOrModuleMap: u32 = ScriptMap + 40;
pub const SourceTextModuleInfoEntryMap: u32 = ScriptOrModuleMap + 40;
pub const StackFrameInfoMap: u32 = SourceTextModuleInfoEntryMap + 40;
pub const StackTraceInfoMap: u32 = StackFrameInfoMap + 40;
pub const TemplateObjectDescriptionMap: u32 = StackTraceInfoMap + 40;
pub const Tuple2Map: u32 = TemplateObjectDescriptionMap + 40;
pub const WasmExceptionTagMap: u32 = Tuple2Map + 40;
pub const AllocationSiteMap: u32 = WasmExceptionTagMap + 40;
pub const LoadHandler1Map: u32 = AllocationSiteMap + 40;
pub const LoadHandler2Map: u32 = LoadHandler1Map + 40;
pub const LoadHandler3Map: u32 = LoadHandler2Map + 40;
pub const LoadHandler4Map: u32 = LoadHandler3Map + 40;
pub const LoadHandler5Map: u32 = LoadHandler4Map + 40;
pub const StoreHandler0Map: u32 = LoadHandler5Map + 40;
pub const StoreHandler1Map: u32 = StoreHandler0Map + 40;
pub const StoreHandler2Map: u32 = StoreHandler1Map + 40;
pub const StoreHandler3Map: u32 = StoreHandler2Map + 40;
pub const UninitializedHeapNumberMap: u32 = StoreHandler3Map + 40;
pub const TurboshaftWord32SetTypeMap: u32 = UninitializedHeapNumberMap + 40;
pub const TurboshaftWord64SetTypeMap: u32 = TurboshaftWord32SetTypeMap + 40;
pub const TurboshaftFloat64SetTypeMap: u32 = TurboshaftWord64SetTypeMap + 40;
pub const OnHeapBasicBlockProfilerDataMap: u32 = TurboshaftFloat64SetTypeMap + 40;
pub const TurbofanBitsetTypeMap: u32 = OnHeapBasicBlockProfilerDataMap + 40;
pub const TurbofanUnionTypeMap: u32 = TurbofanBitsetTypeMap + 40;
pub const TurbofanRangeTypeMap: u32 = TurbofanUnionTypeMap + 40;
pub const TurbofanHeapConstantTypeMap: u32 = TurbofanRangeTypeMap + 40;
pub const TurbofanOtherNumberConstantTypeMap: u32 = TurbofanHeapConstantTypeMap + 40;
pub const TurboshaftWord32RangeTypeMap: u32 = TurbofanOtherNumberConstantTypeMap + 40;
pub const TurboshaftWord64RangeTypeMap: u32 = TurboshaftWord32RangeTypeMap + 40;
pub const TurboshaftFloat64RangeTypeMap: u32 = TurboshaftWord64RangeTypeMap + 40;
pub const SortStateMap: u32 = TurboshaftFloat64RangeTypeMap + 40;
pub const WasmFastApiCallDataMap: u32 = SortStateMap + 40;
pub const WasmStringViewIterMap: u32 = WasmFastApiCallDataMap + 40;
pub const OrderedHashMapMap: u32 = WasmStringViewIterMap + 40;
pub const OrderedHashSetMap: u32 = OrderedHashMapMap + 40;
pub const SimpleNumberDictionaryMap: u32 = OrderedHashSetMap + 40;
pub const SimpleNameDictionaryMap: u32 = SimpleNumberDictionaryMap + 40;
pub const NameToIndexHashTableMap: u32 = SimpleNameDictionaryMap + 40;
pub const DoubleStringCacheMap: u32 = NameToIndexHashTableMap + 40;
pub const EmbedderDataArrayMap: u32 = DoubleStringCacheMap + 40;
pub const EphemeronHashTableMap: u32 = EmbedderDataArrayMap + 40;
pub const ScriptContextTableMap: u32 = EphemeronHashTableMap + 40;
pub const SloppyArgumentsElementsMap: u32 = ScriptContextTableMap + 40;
pub const ObjectBoilerplateDescriptionMap: u32 = SloppyArgumentsElementsMap + 40;
pub const CoverageInfoMap: u32 = ObjectBoilerplateDescriptionMap + 40;
pub const RegExpMatchInfoMap: u32 = CoverageInfoMap + 40;
pub const RegExpDataMap: u32 = RegExpMatchInfoMap + 40;
pub const AtomRegExpDataMap: u32 = RegExpDataMap + 40;
pub const IrRegExpDataMap: u32 = AtomRegExpDataMap + 40;
pub const SourceTextModuleMap: u32 = IrRegExpDataMap + 40;
pub const SyntheticModuleMap: u32 = SourceTextModuleMap + 40;
pub const WasmImportDataMap: u32 = SyntheticModuleMap + 40;
pub const WasmCapiFunctionDataMap: u32 = WasmImportDataMap + 40;
pub const WasmExportedFunctionDataMap: u32 = WasmCapiFunctionDataMap + 40;
pub const WasmInternalFunctionMap: u32 = WasmExportedFunctionDataMap + 40;
pub const WasmFuncRefMap: u32 = WasmInternalFunctionMap + 40;
pub const WasmResumeDataMap: u32 = WasmFuncRefMap + 40;
pub const WasmSuspenderObjectMap: u32 = WasmResumeDataMap + 40;
pub const WasmContinuationObjectMap: u32 = WasmSuspenderObjectMap + 40;
pub const WasmStackObjectMap: u32 = WasmContinuationObjectMap + 40;
pub const WasmTypeInfoMap: u32 = WasmStackObjectMap + 40;
pub const WasmNullMap: u32 = WasmTypeInfoMap + 40;
pub const WasmTrustedInstanceDataMap: u32 = WasmNullMap + 40;
pub const WasmDispatchTableMap: u32 = WasmTrustedInstanceDataMap + 40;
pub const WasmDispatchTableForImportsMap: u32 = WasmDispatchTableMap + 40;
pub const WeakCellMap: u32 = WasmDispatchTableForImportsMap + 40;
pub const DictionaryTemplateInfoMap: u32 = WeakCellMap + 40;
pub const FunctionTemplateInfoMap: u32 = DictionaryTemplateInfoMap + 40;
pub const ObjectTemplateInfoMap: u32 = FunctionTemplateInfoMap + 40;
pub const InterpreterDataMap: u32 = ObjectTemplateInfoMap + 40;
pub const DebugInfoMap: u32 = InterpreterDataMap + 40;
pub const UncompiledDataWithoutPreparseDataMap: u32 = DebugInfoMap + 40;
pub const UncompiledDataWithPreparseDataMap: u32 = UncompiledDataWithoutPreparseDataMap + 40;
pub const UncompiledDataWithoutPreparseDataWithJobMap: u32 = UncompiledDataWithPreparseDataMap + 40;
pub const UncompiledDataWithPreparseDataAndJobMap: u32 = UncompiledDataWithoutPreparseDataWithJobMap + 40;
pub const SharedFunctionInfoWrapperMap: u32 = UncompiledDataWithPreparseDataAndJobMap + 40;
pub const MaxSafeInteger: u32 = SharedFunctionInfoWrapperMap + 40;
pub const MaxUInt32: u32 = MaxSafeInteger + 12;
pub const SmiMinValue: u32 = MaxUInt32 + 12;
pub const SmiMaxValuePlusOne: u32 = SmiMinValue + 12;
pub const EmptyArrayList: u32 = SmiMaxValuePlusOne + 12;
pub const EmptyObjectBoilerplateDescription: u32 = EmptyArrayList + 12;
pub const EmptyArrayBoilerplateDescription: u32 = EmptyObjectBoilerplateDescription + 16;
pub const EmptyClosureFeedbackCellArray: u32 = EmptyArrayBoilerplateDescription + 12;
pub const EmptySwissPropertyDictionary: u32 = EmptyClosureFeedbackCellArray + 20;
pub const adoptText_string: u32 = EmptySwissPropertyDictionary + 32;
pub const approximatelySign_string: u32 = adoptText_string + 24;
pub const baseName_string: u32 = approximatelySign_string + 32;
pub const accounting_string: u32 = baseName_string + 20;
pub const breakType_string: u32 = accounting_string + 24;
pub const calendars_string: u32 = breakType_string + 24;
pub const cardinal_string: u32 = calendars_string + 24;
pub const caseFirst_string: u32 = cardinal_string + 20;
pub const ceil_string: u32 = caseFirst_string + 24;
pub const compare_string: u32 = ceil_string + 16;
pub const collation_string: u32 = compare_string + 20;
pub const collations_string: u32 = collation_string + 24;
pub const compact_string: u32 = collations_string + 24;
pub const compactDisplay_string: u32 = compact_string + 20;
pub const currency_string: u32 = compactDisplay_string + 28;
pub const currencyDisplay_string: u32 = currency_string + 20;
pub const currencySign_string: u32 = currencyDisplay_string + 28;
pub const dateStyle_string: u32 = currencySign_string + 24;
pub const dateTimeField_string: u32 = dateStyle_string + 24;
pub const dayPeriod_string: u32 = dateTimeField_string + 28;
pub const daysDisplay_string: u32 = dayPeriod_string + 24;
pub const decimal_string: u32 = daysDisplay_string + 24;
pub const dialect_string: u32 = decimal_string + 20;
pub const digital_string: u32 = dialect_string + 20;
pub const endRange_string: u32 = digital_string + 20;
pub const engineering_string: u32 = endRange_string + 20;
pub const exceptZero_string: u32 = engineering_string + 24;
pub const expand_string: u32 = exceptZero_string + 24;
pub const exponentInteger_string: u32 = expand_string + 20;
pub const exponentMinusSign_string: u32 = exponentInteger_string + 28;
pub const exponentSeparator_string: u32 = exponentMinusSign_string + 32;
pub const fallback_string: u32 = exponentSeparator_string + 32;
pub const first_string: u32 = fallback_string + 20;
pub const firstDay_string: u32 = first_string + 20;
pub const firstDayOfWeek_string: u32 = firstDay_string + 20;
pub const floor_string: u32 = firstDayOfWeek_string + 28;
pub const format_string: u32 = floor_string + 20;
pub const formatMatcher_string: u32 = format_string + 20;
pub const fraction_string: u32 = formatMatcher_string + 28;
pub const fractionalDigits_string: u32 = fraction_string + 20;
pub const fractionalSecond_string: u32 = fractionalDigits_string + 28;
pub const full_string: u32 = fractionalSecond_string + 28;
pub const granularity_string: u32 = full_string + 16;
pub const grapheme_string: u32 = granularity_string + 24;
pub const group_string: u32 = grapheme_string + 20;
pub const h11_string: u32 = group_string + 20;
pub const h12_string: u32 = h11_string + 16;
pub const h23_string: u32 = h12_string + 16;
pub const h24_string: u32 = h23_string + 16;
pub const halfCeil_string: u32 = h24_string + 16;
pub const halfEven_string: u32 = halfCeil_string + 20;
pub const halfExpand_string: u32 = halfEven_string + 20;
pub const halfFloor_string: u32 = halfExpand_string + 24;
pub const halfTrunc_string: u32 = halfFloor_string + 24;
pub const hour12_string: u32 = halfTrunc_string + 24;
pub const hourCycle_string: u32 = hour12_string + 20;
pub const hourCycles_string: u32 = hourCycle_string + 24;
pub const hoursDisplay_string: u32 = hourCycles_string + 24;
pub const ideo_string: u32 = hoursDisplay_string + 24;
pub const ignorePunctuation_string: u32 = ideo_string + 16;
pub const Invalid_Date_string: u32 = ignorePunctuation_string + 32;
pub const integer_string: u32 = Invalid_Date_string + 24;
pub const isWordLike_string: u32 = integer_string + 20;
pub const kana_string: u32 = isWordLike_string + 24;
pub const language_string: u32 = kana_string + 16;
pub const languageDisplay_string: u32 = language_string + 20;
pub const lessPrecision_string: u32 = languageDisplay_string + 28;
pub const letter_string: u32 = lessPrecision_string + 28;
pub const list_string: u32 = letter_string + 20;
pub const literal_string: u32 = list_string + 16;
pub const locale_string: u32 = literal_string + 20;
pub const localeMatcher_string: u32 = locale_string + 20;
pub const loose_string: u32 = localeMatcher_string + 28;
pub const lower_string: u32 = loose_string + 20;
pub const ltr_string: u32 = lower_string + 20;
pub const maximumFractionDigits_string: u32 = ltr_string + 16;
pub const maximumSignificantDigits_string: u32 = maximumFractionDigits_string + 36;
pub const microsecondsDisplay_string: u32 = maximumSignificantDigits_string + 36;
pub const millisecondsDisplay_string: u32 = microsecondsDisplay_string + 32;
pub const min2_string: u32 = millisecondsDisplay_string + 32;
pub const minimalDays_string: u32 = min2_string + 16;
pub const minimumFractionDigits_string: u32 = minimalDays_string + 24;
pub const minimumIntegerDigits_string: u32 = minimumFractionDigits_string + 36;
pub const minimumSignificantDigits_string: u32 = minimumIntegerDigits_string + 32;
pub const minus_0: u32 = minimumSignificantDigits_string + 36;
pub const minusSign_string: u32 = minus_0 + 16;
pub const minutesDisplay_string: u32 = minusSign_string + 24;
pub const monthsDisplay_string: u32 = minutesDisplay_string + 28;
pub const morePrecision_string: u32 = monthsDisplay_string + 28;
pub const nan_string: u32 = morePrecision_string + 28;
pub const nanosecondsDisplay_string: u32 = nan_string + 16;
pub const narrowSymbol_string: u32 = nanosecondsDisplay_string + 32;
pub const negative_string: u32 = narrowSymbol_string + 24;
pub const never_string: u32 = negative_string + 20;
pub const none_string: u32 = never_string + 20;
pub const notation_string: u32 = none_string + 16;
pub const normal_string: u32 = notation_string + 20;
pub const numberingSystem_string: u32 = normal_string + 20;
pub const numberingSystems_string: u32 = numberingSystem_string + 28;
pub const numeric_string: u32 = numberingSystems_string + 28;
pub const ordinal_string: u32 = numeric_string + 20;
pub const percentSign_string: u32 = ordinal_string + 20;
pub const plusSign_string: u32 = percentSign_string + 24;
pub const quarter_string: u32 = plusSign_string + 20;
pub const region_string: u32 = quarter_string + 20;
pub const relatedYear_string: u32 = region_string + 20;
pub const roundingPriority_string: u32 = relatedYear_string + 24;
pub const rtl_string: u32 = roundingPriority_string + 28;
pub const scientific_string: u32 = rtl_string + 16;
pub const secondsDisplay_string: u32 = scientific_string + 24;
pub const segment_string: u32 = secondsDisplay_string + 28;
pub const SegmentIterator_string: u32 = segment_string + 20;
pub const Segments_string: u32 = SegmentIterator_string + 28;
pub const sensitivity_string: u32 = Segments_string + 20;
pub const sep_string: u32 = sensitivity_string + 24;
pub const shared_string: u32 = sep_string + 16;
pub const signDisplay_string: u32 = shared_string + 20;
pub const standard_string: u32 = signDisplay_string + 24;
pub const startRange_string: u32 = standard_string + 20;
pub const strict_string: u32 = startRange_string + 24;
pub const stripIfInteger_string: u32 = strict_string + 20;
pub const style_string: u32 = stripIfInteger_string + 28;
pub const term_string: u32 = style_string + 20;
pub const textInfo_string: u32 = term_string + 16;
pub const timeStyle_string: u32 = textInfo_string + 20;
pub const timeZones_string: u32 = timeStyle_string + 24;
pub const trailingZeroDisplay_string: u32 = timeZones_string + 24;
pub const trunc_string: u32 = trailingZeroDisplay_string + 32;
pub const two_digit_string: u32 = trunc_string + 20;
pub const type_string: u32 = two_digit_string + 20;
pub const unknown_string: u32 = type_string + 16;
pub const upper_string: u32 = unknown_string + 20;
pub const usage_string: u32 = upper_string + 20;
pub const useGrouping_string: u32 = usage_string + 20;
pub const unitDisplay_string: u32 = useGrouping_string + 24;
pub const variants_string: u32 = unitDisplay_string + 24;
pub const weekday_string: u32 = variants_string + 20;
pub const weekend_string: u32 = weekday_string + 20;
pub const weeksDisplay_string: u32 = weekend_string + 20;
pub const weekInfo_string: u32 = weeksDisplay_string + 24;
pub const yearName_string: u32 = weekInfo_string + 20;
pub const yearsDisplay_string: u32 = yearName_string + 20;
pub const ascii_nul_string: u32 = yearsDisplay_string + 24;
pub const ascii_soh_string: u32 = ascii_nul_string + 16;
pub const ascii_stx_string: u32 = ascii_soh_string + 16;
pub const ascii_etx_string: u32 = ascii_stx_string + 16;
pub const ascii_eot_string: u32 = ascii_etx_string + 16;
pub const ascii_enq_string: u32 = ascii_eot_string + 16;
pub const ascii_ack_string: u32 = ascii_enq_string + 16;
pub const ascii_bel_string: u32 = ascii_ack_string + 16;
pub const ascii_bs_string: u32 = ascii_bel_string + 16;
pub const ascii_ht_string: u32 = ascii_bs_string + 16;
pub const ascii_lf_string: u32 = ascii_ht_string + 16;
pub const ascii_vt_string: u32 = ascii_lf_string + 16;
pub const ascii_ff_string: u32 = ascii_vt_string + 16;
pub const ascii_cr_string: u32 = ascii_ff_string + 16;
pub const ascii_so_string: u32 = ascii_cr_string + 16;
pub const ascii_si_string: u32 = ascii_so_string + 16;
pub const ascii_dle_string: u32 = ascii_si_string + 16;
pub const ascii_dc1_string: u32 = ascii_dle_string + 16;
pub const ascii_dc2_string: u32 = ascii_dc1_string + 16;
pub const ascii_dc3_string: u32 = ascii_dc2_string + 16;
pub const ascii_dc4_string: u32 = ascii_dc3_string + 16;
pub const ascii_nak_string: u32 = ascii_dc4_string + 16;
pub const ascii_syn_string: u32 = ascii_nak_string + 16;
pub const ascii_etb_string: u32 = ascii_syn_string + 16;
pub const ascii_can_string: u32 = ascii_etb_string + 16;
pub const ascii_em_string: u32 = ascii_can_string + 16;
pub const ascii_sub_string: u32 = ascii_em_string + 16;
pub const ascii_esc_string: u32 = ascii_sub_string + 16;
pub const ascii_fs_string: u32 = ascii_esc_string + 16;
pub const ascii_gs_string: u32 = ascii_fs_string + 16;
pub const ascii_rs_string: u32 = ascii_gs_string + 16;
pub const ascii_us_string: u32 = ascii_rs_string + 16;
pub const space_string: u32 = ascii_us_string + 16;
pub const exclamation_mark_string: u32 = space_string + 16;
pub const double_quotes_string: u32 = exclamation_mark_string + 16;
pub const hash_string: u32 = double_quotes_string + 16;
pub const dollar_string: u32 = hash_string + 16;
pub const percent_sign_string: u32 = dollar_string + 16;
pub const ampersand_string: u32 = percent_sign_string + 16;
pub const single_quote_string: u32 = ampersand_string + 16;
pub const open_parenthesis_string: u32 = single_quote_string + 16;
pub const close_parenthesis_string: u32 = open_parenthesis_string + 16;
pub const asterisk_string: u32 = close_parenthesis_string + 16;
pub const plus_string: u32 = asterisk_string + 16;
pub const comma_string: u32 = plus_string + 16;
pub const minus_string: u32 = comma_string + 16;
pub const dot_string: u32 = minus_string + 16;
pub const slash_string: u32 = dot_string + 16;
pub const zero_string: u32 = slash_string + 16;
pub const one_string: u32 = zero_string + 16;
pub const two_string: u32 = one_string + 16;
pub const three_string: u32 = two_string + 16;
pub const four_string: u32 = three_string + 16;
pub const five_string: u32 = four_string + 16;
pub const six_string: u32 = five_string + 16;
pub const seven_string: u32 = six_string + 16;
pub const eight_string: u32 = seven_string + 16;
pub const nine_string: u32 = eight_string + 16;
pub const colon_string: u32 = nine_string + 16;
pub const semicolon_string: u32 = colon_string + 16;
pub const less_than_string: u32 = semicolon_string + 16;
pub const equals_string: u32 = less_than_string + 16;
pub const greater_than_string: u32 = equals_string + 16;
pub const question_mark_string: u32 = greater_than_string + 16;
pub const at_sign_string: u32 = question_mark_string + 16;
pub const A_string: u32 = at_sign_string + 16;
pub const B_string: u32 = A_string + 16;
pub const C_string: u32 = B_string + 16;
pub const D_string: u32 = C_string + 16;
pub const E_string: u32 = D_string + 16;
pub const F_string: u32 = E_string + 16;
pub const G_string: u32 = F_string + 16;
pub const H_string: u32 = G_string + 16;
pub const I_string: u32 = H_string + 16;
pub const J_string: u32 = I_string + 16;
pub const K_string: u32 = J_string + 16;
pub const L_string: u32 = K_string + 16;
pub const M_string: u32 = L_string + 16;
pub const N_string: u32 = M_string + 16;
pub const O_string: u32 = N_string + 16;
pub const P_string: u32 = O_string + 16;
pub const Q_string: u32 = P_string + 16;
pub const R_string: u32 = Q_string + 16;
pub const S_string: u32 = R_string + 16;
pub const T_string: u32 = S_string + 16;
pub const U_string: u32 = T_string + 16;
pub const V_string: u32 = U_string + 16;
pub const W_string: u32 = V_string + 16;
pub const X_string: u32 = W_string + 16;
pub const Y_string: u32 = X_string + 16;
pub const Z_string: u32 = Y_string + 16;
pub const open_bracket_string: u32 = Z_string + 16;
pub const backslash_string: u32 = open_bracket_string + 16;
pub const close_bracket_string: u32 = backslash_string + 16;
pub const caret_string: u32 = close_bracket_string + 16;
pub const underscore_string: u32 = caret_string + 16;
pub const backtick_string: u32 = underscore_string + 16;
pub const a_string: u32 = backtick_string + 16;
pub const b_string: u32 = a_string + 16;
pub const c_string: u32 = b_string + 16;
pub const d_string: u32 = c_string + 16;
pub const e_string: u32 = d_string + 16;
pub const f_string: u32 = e_string + 16;
pub const g_string: u32 = f_string + 16;
pub const h_string: u32 = g_string + 16;
pub const i_string: u32 = h_string + 16;
pub const j_string: u32 = i_string + 16;
pub const k_string: u32 = j_string + 16;
pub const l_string: u32 = k_string + 16;
pub const m_string: u32 = l_string + 16;
pub const n_string: u32 = m_string + 16;
pub const o_string: u32 = n_string + 16;
pub const p_string: u32 = o_string + 16;
pub const q_string: u32 = p_string + 16;
pub const r_string: u32 = q_string + 16;
pub const s_string: u32 = r_string + 16;
pub const t_string: u32 = s_string + 16;
pub const u_string: u32 = t_string + 16;
pub const v_string: u32 = u_string + 16;
pub const w_string: u32 = v_string + 16;
pub const x_string: u32 = w_string + 16;
pub const y_string: u32 = x_string + 16;
pub const z_string: u32 = y_string + 16;
pub const open_brace_string: u32 = z_string + 16;
pub const pipe_string: u32 = open_brace_string + 16;
pub const close_brace_string: u32 = pipe_string + 16;
pub const tilde_string: u32 = close_brace_string + 16;
pub const ascii_del_string: u32 = tilde_string + 16;
pub const latin1_80_string: u32 = ascii_del_string + 16;
pub const latin1_81_string: u32 = latin1_80_string + 16;
pub const latin1_82_string: u32 = latin1_81_string + 16;
pub const latin1_83_string: u32 = latin1_82_string + 16;
pub const latin1_84_string: u32 = latin1_83_string + 16;
pub const latin1_85_string: u32 = latin1_84_string + 16;
pub const latin1_86_string: u32 = latin1_85_string + 16;
pub const latin1_87_string: u32 = latin1_86_string + 16;
pub const latin1_88_string: u32 = latin1_87_string + 16;
pub const latin1_89_string: u32 = latin1_88_string + 16;
pub const latin1_8a_string: u32 = latin1_89_string + 16;
pub const latin1_8b_string: u32 = latin1_8a_string + 16;
pub const latin1_8c_string: u32 = latin1_8b_string + 16;
pub const latin1_8d_string: u32 = latin1_8c_string + 16;
pub const latin1_8e_string: u32 = latin1_8d_string + 16;
pub const latin1_8f_string: u32 = latin1_8e_string + 16;
pub const latin1_90_string: u32 = latin1_8f_string + 16;
pub const latin1_91_string: u32 = latin1_90_string + 16;
pub const latin1_92_string: u32 = latin1_91_string + 16;
pub const latin1_93_string: u32 = latin1_92_string + 16;
pub const latin1_94_string: u32 = latin1_93_string + 16;
pub const latin1_95_string: u32 = latin1_94_string + 16;
pub const latin1_96_string: u32 = latin1_95_string + 16;
pub const latin1_97_string: u32 = latin1_96_string + 16;
pub const latin1_98_string: u32 = latin1_97_string + 16;
pub const latin1_99_string: u32 = latin1_98_string + 16;
pub const latin1_9a_string: u32 = latin1_99_string + 16;
pub const latin1_9b_string: u32 = latin1_9a_string + 16;
pub const latin1_9c_string: u32 = latin1_9b_string + 16;
pub const latin1_9d_string: u32 = latin1_9c_string + 16;
pub const latin1_9e_string: u32 = latin1_9d_string + 16;
pub const latin1_9f_string: u32 = latin1_9e_string + 16;
pub const latin1_a0_string: u32 = latin1_9f_string + 16;
pub const latin1_a1_string: u32 = latin1_a0_string + 16;
pub const latin1_a2_string: u32 = latin1_a1_string + 16;
pub const latin1_a3_string: u32 = latin1_a2_string + 16;
pub const latin1_a4_string: u32 = latin1_a3_string + 16;
pub const latin1_a5_string: u32 = latin1_a4_string + 16;
pub const latin1_a6_string: u32 = latin1_a5_string + 16;
pub const latin1_a7_string: u32 = latin1_a6_string + 16;
pub const latin1_a8_string: u32 = latin1_a7_string + 16;
pub const latin1_a9_string: u32 = latin1_a8_string + 16;
pub const latin1_aa_string: u32 = latin1_a9_string + 16;
pub const latin1_ab_string: u32 = latin1_aa_string + 16;
pub const latin1_ac_string: u32 = latin1_ab_string + 16;
pub const latin1_ad_string: u32 = latin1_ac_string + 16;
pub const latin1_ae_string: u32 = latin1_ad_string + 16;
pub const latin1_af_string: u32 = latin1_ae_string + 16;
pub const latin1_b0_string: u32 = latin1_af_string + 16;
pub const latin1_b1_string: u32 = latin1_b0_string + 16;
pub const latin1_b2_string: u32 = latin1_b1_string + 16;
pub const latin1_b3_string: u32 = latin1_b2_string + 16;
pub const latin1_b4_string: u32 = latin1_b3_string + 16;
pub const latin1_b5_string: u32 = latin1_b4_string + 16;
pub const latin1_b6_string: u32 = latin1_b5_string + 16;
pub const latin1_b7_string: u32 = latin1_b6_string + 16;
pub const latin1_b8_string: u32 = latin1_b7_string + 16;
pub const latin1_b9_string: u32 = latin1_b8_string + 16;
pub const latin1_ba_string: u32 = latin1_b9_string + 16;
pub const latin1_bb_string: u32 = latin1_ba_string + 16;
pub const latin1_bc_string: u32 = latin1_bb_string + 16;
pub const latin1_bd_string: u32 = latin1_bc_string + 16;
pub const latin1_be_string: u32 = latin1_bd_string + 16;
pub const latin1_bf_string: u32 = latin1_be_string + 16;
pub const latin1_c0_string: u32 = latin1_bf_string + 16;
pub const latin1_c1_string: u32 = latin1_c0_string + 16;
pub const latin1_c2_string: u32 = latin1_c1_string + 16;
pub const latin1_c3_string: u32 = latin1_c2_string + 16;
pub const latin1_c4_string: u32 = latin1_c3_string + 16;
pub const latin1_c5_string: u32 = latin1_c4_string + 16;
pub const latin1_c6_string: u32 = latin1_c5_string + 16;
pub const latin1_c7_string: u32 = latin1_c6_string + 16;
pub const latin1_c8_string: u32 = latin1_c7_string + 16;
pub const latin1_c9_string: u32 = latin1_c8_string + 16;
pub const latin1_ca_string: u32 = latin1_c9_string + 16;
pub const latin1_cb_string: u32 = latin1_ca_string + 16;
pub const latin1_cc_string: u32 = latin1_cb_string + 16;
pub const latin1_cd_string: u32 = latin1_cc_string + 16;
pub const latin1_ce_string: u32 = latin1_cd_string + 16;
pub const latin1_cf_string: u32 = latin1_ce_string + 16;
pub const latin1_d0_string: u32 = latin1_cf_string + 16;
pub const latin1_d1_string: u32 = latin1_d0_string + 16;
pub const latin1_d2_string: u32 = latin1_d1_string + 16;
pub const latin1_d3_string: u32 = latin1_d2_string + 16;
pub const latin1_d4_string: u32 = latin1_d3_string + 16;
pub const latin1_d5_string: u32 = latin1_d4_string + 16;
pub const latin1_d6_string: u32 = latin1_d5_string + 16;
pub const latin1_d7_string: u32 = latin1_d6_string + 16;
pub const latin1_d8_string: u32 = latin1_d7_string + 16;
pub const latin1_d9_string: u32 = latin1_d8_string + 16;
pub const latin1_da_string: u32 = latin1_d9_string + 16;
pub const latin1_db_string: u32 = latin1_da_string + 16;
pub const latin1_dc_string: u32 = latin1_db_string + 16;
pub const latin1_dd_string: u32 = latin1_dc_string + 16;
pub const latin1_de_string: u32 = latin1_dd_string + 16;
pub const latin1_df_string: u32 = latin1_de_string + 16;
pub const latin1_e0_string: u32 = latin1_df_string + 16;
pub const latin1_e1_string: u32 = latin1_e0_string + 16;
pub const latin1_e2_string: u32 = latin1_e1_string + 16;
pub const latin1_e3_string: u32 = latin1_e2_string + 16;
pub const latin1_e4_string: u32 = latin1_e3_string + 16;
pub const latin1_e5_string: u32 = latin1_e4_string + 16;
pub const latin1_e6_string: u32 = latin1_e5_string + 16;
pub const latin1_e7_string: u32 = latin1_e6_string + 16;
pub const latin1_e8_string: u32 = latin1_e7_string + 16;
pub const latin1_e9_string: u32 = latin1_e8_string + 16;
pub const latin1_ea_string: u32 = latin1_e9_string + 16;
pub const latin1_eb_string: u32 = latin1_ea_string + 16;
pub const latin1_ec_string: u32 = latin1_eb_string + 16;
pub const latin1_ed_string: u32 = latin1_ec_string + 16;
pub const latin1_ee_string: u32 = latin1_ed_string + 16;
pub const latin1_ef_string: u32 = latin1_ee_string + 16;
pub const latin1_f0_string: u32 = latin1_ef_string + 16;
pub const latin1_f1_string: u32 = latin1_f0_string + 16;
pub const latin1_f2_string: u32 = latin1_f1_string + 16;
pub const latin1_f3_string: u32 = latin1_f2_string + 16;
pub const latin1_f4_string: u32 = latin1_f3_string + 16;
pub const latin1_f5_string: u32 = latin1_f4_string + 16;
pub const latin1_f6_string: u32 = latin1_f5_string + 16;
pub const latin1_f7_string: u32 = latin1_f6_string + 16;
pub const latin1_f8_string: u32 = latin1_f7_string + 16;
pub const latin1_f9_string: u32 = latin1_f8_string + 16;
pub const latin1_fa_string: u32 = latin1_f9_string + 16;
pub const latin1_fb_string: u32 = latin1_fa_string + 16;
pub const latin1_fc_string: u32 = latin1_fb_string + 16;
pub const latin1_fd_string: u32 = latin1_fc_string + 16;
pub const latin1_fe_string: u32 = latin1_fd_string + 16;
pub const latin1_ff_string: u32 = latin1_fe_string + 16;
pub const add_string: u32 = latin1_ff_string + 16;
pub const AggregateError_string: u32 = add_string + 16;
pub const alphabet_string: u32 = AggregateError_string + 28;
pub const always_string: u32 = alphabet_string + 20;
pub const anonymous_string: u32 = always_string + 20;
pub const apply_string: u32 = anonymous_string + 24;
pub const Arguments_string: u32 = apply_string + 20;
pub const arguments_string: u32 = Arguments_string + 24;
pub const arguments_to_string: u32 = arguments_string + 24;
pub const Array_string: u32 = arguments_to_string + 32;
pub const array_to_string: u32 = Array_string + 20;
pub const ArrayBuffer_string: u32 = array_to_string + 28;
pub const ArrayIterator_string: u32 = ArrayBuffer_string + 24;
pub const as_string: u32 = ArrayIterator_string + 28;
pub const assert_string: u32 = as_string + 16;
pub const async_string: u32 = assert_string + 20;
pub const auto_string: u32 = async_string + 20;
pub const BigInt64Array_string: u32 = auto_string + 16;
pub const BigInt_string: u32 = BigInt64Array_string + 28;
pub const bigint_string: u32 = BigInt_string + 20;
pub const BigUint64Array_string: u32 = bigint_string + 20;
pub const bind_string: u32 = BigUint64Array_string + 28;
pub const blank_string: u32 = bind_string + 16;
pub const Boolean_string: u32 = blank_string + 20;
pub const boolean_string: u32 = Boolean_string + 20;
pub const boolean_to_string: u32 = boolean_string + 20;
pub const bound__string: u32 = boolean_to_string + 28;
pub const buffer_string: u32 = bound__string + 20;
pub const byte_length_string: u32 = buffer_string + 20;
pub const byte_offset_string: u32 = byte_length_string + 24;
pub const calendar_string: u32 = byte_offset_string + 24;
pub const calendarId_string: u32 = calendar_string + 20;
pub const calendarName_string: u32 = calendarId_string + 24;
pub const callee_string: u32 = calendarName_string + 24;
pub const caller_string: u32 = callee_string + 20;
pub const cause_string: u32 = caller_string + 20;
pub const character_string: u32 = cause_string + 20;
pub const code_string: u32 = character_string + 24;
pub const column_string: u32 = code_string + 16;
pub const CompileError_string: u32 = column_string + 20;
pub const computed_string: u32 = CompileError_string + 24;
pub const conjunction_string: u32 = computed_string + 24;
pub const console_string: u32 = conjunction_string + 24;
pub const constrain_string: u32 = console_string + 20;
pub const construct_string: u32 = constrain_string + 24;
pub const current_string: u32 = construct_string + 24;
pub const Date_string: u32 = current_string + 20;
pub const date_to_string: u32 = Date_string + 16;
pub const dateAdd_string: u32 = date_to_string + 28;
pub const dateFromFields_string: u32 = dateAdd_string + 20;
pub const dateUntil_string: u32 = dateFromFields_string + 28;
pub const day_string: u32 = dateUntil_string + 24;
pub const dayOfWeek_string: u32 = day_string + 16;
pub const dayOfYear_string: u32 = dayOfWeek_string + 24;
pub const days_string: u32 = dayOfYear_string + 24;
pub const daysInMonth_string: u32 = days_string + 16;
pub const daysInWeek_string: u32 = daysInMonth_string + 24;
pub const daysInYear_string: u32 = daysInWeek_string + 24;
pub const default_string: u32 = daysInYear_string + 24;
pub const defer_string: u32 = default_string + 20;
pub const Deferred_Module_string: u32 = defer_string + 20;
pub const defineProperty_string: u32 = Deferred_Module_string + 28;
pub const deleteProperty_string: u32 = defineProperty_string + 28;
pub const detached_string: u32 = deleteProperty_string + 28;
pub const direction_string: u32 = detached_string + 20;
pub const disambiguation_string: u32 = direction_string + 24;
pub const disjunction_string: u32 = disambiguation_string + 28;
pub const disposed_string: u32 = disjunction_string + 24;
pub const done_string: u32 = disposed_string + 20;
pub const dot_brand_string: u32 = done_string + 16;
pub const dot_catch_string: u32 = dot_brand_string + 20;
pub const dot_default_string: u32 = dot_catch_string + 20;
pub const dot_for_string: u32 = dot_default_string + 20;
pub const dot_generator_object_string: u32 = dot_for_string + 16;
pub const dot_home_object_string: u32 = dot_generator_object_string + 32;
pub const dot_new_target_string: u32 = dot_home_object_string + 24;
pub const dot_repl_result_string: u32 = dot_new_target_string + 24;
pub const dot_result_string: u32 = dot_repl_result_string + 24;
pub const dot_static_home_object_string: u32 = dot_result_string + 20;
pub const dot_switch_tag_string: u32 = dot_static_home_object_string + 32;
pub const dot_this_function_string: u32 = dot_switch_tag_string + 24;
pub const dotAll_string: u32 = dot_this_function_string + 28;
pub const element_string: u32 = dotAll_string + 20;
pub const epochMilliseconds_string: u32 = element_string + 20;
pub const epochNanoseconds_string: u32 = epochMilliseconds_string + 32;
pub const era_string: u32 = epochNanoseconds_string + 28;
pub const eraYear_string: u32 = era_string + 16;
pub const Error_string: u32 = eraYear_string + 20;
pub const error_string: u32 = Error_string + 20;
pub const error_to_string: u32 = error_string + 20;
pub const errors_string: u32 = error_to_string + 28;
pub const eval_string: u32 = errors_string + 20;
pub const EvalError_string: u32 = eval_string + 16;
pub const exception_string: u32 = EvalError_string + 24;
pub const exec_string: u32 = exception_string + 24;
pub const false_string: u32 = exec_string + 16;
pub const fields_string: u32 = false_string + 20;
pub const FinalizationRegistry_string: u32 = fields_string + 20;
pub const flags_string: u32 = FinalizationRegistry_string + 32;
pub const Float16Array_string: u32 = flags_string + 20;
pub const Float32Array_string: u32 = Float16Array_string + 24;
pub const Float64Array_string: u32 = Float32Array_string + 24;
pub const fractionalSecondDigits_string: u32 = Float64Array_string + 24;
pub const from_string: u32 = fractionalSecondDigits_string + 36;
pub const function_native_code_string: u32 = from_string + 16;
pub const Function_prototype_apply_string: u32 = function_native_code_string + 44;
pub const Function_prototype_call_string: u32 = Function_prototype_apply_string + 36;
pub const Function_string: u32 = Function_prototype_call_string + 36;
pub const function_string: u32 = Function_string + 20;
pub const function_to_string: u32 = function_string + 20;
pub const Generator_string: u32 = function_to_string + 32;
pub const get_space_string: u32 = Generator_string + 24;
pub const get_string: u32 = get_space_string + 16;
pub const getOffsetNanosecondsFor_string: u32 = get_string + 16;
pub const getOwnPropertyDescriptor_string: u32 = getOffsetNanosecondsFor_string + 36;
pub const getPossibleInstantsFor_string: u32 = getOwnPropertyDescriptor_string + 36;
pub const getPrototypeOf_string: u32 = getPossibleInstantsFor_string + 36;
pub const getTimeZoneTransition_string: u32 = getPrototypeOf_string + 28;
pub const global_string: u32 = getTimeZoneTransition_string + 36;
pub const globalThis_string: u32 = global_string + 20;
pub const groups_string: u32 = globalThis_string + 24;
pub const growable_string: u32 = groups_string + 20;
pub const has_string: u32 = growable_string + 20;
pub const hasIndices_string: u32 = has_string + 16;
pub const hour_string: u32 = hasIndices_string + 24;
pub const hours_string: u32 = hour_string + 16;
pub const hoursInDay_string: u32 = hours_string + 20;
pub const id_string: u32 = hoursInDay_string + 24;
pub const ignoreCase_string: u32 = id_string + 16;
pub const illegal_access_string: u32 = ignoreCase_string + 24;
pub const illegal_argument_string: u32 = illegal_access_string + 28;
pub const immutable_string: u32 = illegal_argument_string + 28;
pub const index_string: u32 = immutable_string + 24;
pub const indices_string: u32 = index_string + 20;
pub const Infinity_string: u32 = indices_string + 20;
pub const infinity_string: u32 = Infinity_string + 20;
pub const inLeapYear_string: u32 = infinity_string + 20;
pub const input_string: u32 = inLeapYear_string + 24;
pub const instance_members_initializer_string: u32 = input_string + 20;
pub const Int16Array_string: u32 = instance_members_initializer_string + 44;
pub const Int32Array_string: u32 = Int16Array_string + 24;
pub const Int8Array_string: u32 = Int32Array_string + 24;
pub const isExtensible_string: u32 = Int8Array_string + 24;
pub const iso8601_string: u32 = isExtensible_string + 24;
pub const isoDay_string: u32 = iso8601_string + 20;
pub const isoHour_string: u32 = isoDay_string + 20;
pub const isoMicrosecond_string: u32 = isoHour_string + 20;
pub const isoMillisecond_string: u32 = isoMicrosecond_string + 28;
pub const isoMinute_string: u32 = isoMillisecond_string + 28;
pub const isoMonth_string: u32 = isoMinute_string + 24;
pub const isoNanosecond_string: u32 = isoMonth_string + 20;
pub const isoSecond_string: u32 = isoNanosecond_string + 28;
pub const isoYear_string: u32 = isoSecond_string + 24;
pub const Iterator_string: u32 = isoYear_string + 20;
pub const jsMemoryEstimate_string: u32 = Iterator_string + 20;
pub const jsMemoryRange_string: u32 = jsMemoryEstimate_string + 28;
pub const keys_string: u32 = jsMemoryRange_string + 28;
pub const largestUnit_string: u32 = keys_string + 16;
pub const last_chunk_handling_string: u32 = largestUnit_string + 24;
pub const lastIndex_string: u32 = last_chunk_handling_string + 32;
pub const let_string: u32 = lastIndex_string + 24;
pub const line_string: u32 = let_string + 16;
pub const linear_string: u32 = line_string + 16;
pub const LinkError_string: u32 = linear_string + 20;
pub const long_string: u32 = LinkError_string + 24;
pub const Map_string: u32 = long_string + 16;
pub const MapIterator_string: u32 = Map_string + 16;
pub const max_byte_length_string: u32 = MapIterator_string + 24;
pub const medium_string: u32 = max_byte_length_string + 28;
pub const mergeFields_string: u32 = medium_string + 20;
pub const message_string: u32 = mergeFields_string + 24;
pub const meta_string: u32 = message_string + 20;
pub const microsecond_string: u32 = meta_string + 16;
pub const microseconds_string: u32 = microsecond_string + 24;
pub const millisecond_string: u32 = microseconds_string + 24;
pub const milliseconds_string: u32 = millisecond_string + 24;
pub const minus_Infinity_string: u32 = milliseconds_string + 24;
pub const minute_string: u32 = minus_Infinity_string + 24;
pub const minutes_string: u32 = minute_string + 20;
pub const Module_string: u32 = minutes_string + 20;
pub const month_string: u32 = Module_string + 20;
pub const monthCode_string: u32 = month_string + 20;
pub const monthDayFromFields_string: u32 = monthCode_string + 24;
pub const months_string: u32 = monthDayFromFields_string + 32;
pub const monthsInYear_string: u32 = months_string + 20;
pub const multiline_string: u32 = monthsInYear_string + 24;
pub const NaN_string: u32 = multiline_string + 24;
pub const nanosecond_string: u32 = NaN_string + 16;
pub const nanoseconds_string: u32 = nanosecond_string + 24;
pub const narrow_string: u32 = nanoseconds_string + 24;
pub const native_string: u32 = narrow_string + 20;
pub const NFC_string: u32 = native_string + 20;
pub const NFD_string: u32 = NFC_string + 16;
pub const NFKC_string: u32 = NFD_string + 16;
pub const NFKD_string: u32 = NFKC_string + 16;
pub const not_equal_string: u32 = NFKD_string + 16;
pub const null_string: u32 = not_equal_string + 24;
pub const null_to_string: u32 = null_string + 16;
pub const Number_string: u32 = null_to_string + 28;
pub const number_string: u32 = Number_string + 20;
pub const number_to_string: u32 = number_string + 20;
pub const Object_prototype_string: u32 = number_to_string + 28;
pub const Object_string: u32 = Object_prototype_string + 28;
pub const object_string: u32 = Object_string + 20;
pub const object_to_string: u32 = object_string + 20;
pub const offset_string: u32 = object_to_string + 28;
pub const offsetNanoseconds_string: u32 = offset_string + 20;
pub const ok_string: u32 = offsetNanoseconds_string + 32;
pub const other_string: u32 = ok_string + 16;
pub const overflow_string: u32 = other_string + 20;
pub const ownKeys_string: u32 = overflow_string + 20;
pub const percent_string: u32 = ownKeys_string + 20;
pub const plainDate_string: u32 = percent_string + 20;
pub const plainTime_string: u32 = plainDate_string + 24;
pub const position_string: u32 = plainTime_string + 24;
pub const preventExtensions_string: u32 = position_string + 20;
pub const private_constructor_string: u32 = preventExtensions_string + 32;
pub const Promise_string: u32 = private_constructor_string + 24;
pub const promise_string: u32 = Promise_string + 20;
pub const proto_string: u32 = promise_string + 20;
pub const proxy_string: u32 = proto_string + 24;
pub const Proxy_string: u32 = proxy_string + 20;
pub const query_colon_string: u32 = Proxy_string + 20;
pub const RangeError_string: u32 = query_colon_string + 16;
pub const raw_json_string: u32 = RangeError_string + 24;
pub const raw_string: u32 = raw_json_string + 20;
pub const read_string: u32 = raw_string + 16;
pub const ReferenceError_string: u32 = read_string + 16;
pub const ReflectGet_string: u32 = ReferenceError_string + 28;
pub const ReflectHas_string: u32 = ReflectGet_string + 24;
pub const RegExp_string: u32 = ReflectHas_string + 24;
pub const regexp_to_string: u32 = RegExp_string + 20;
pub const reject_string: u32 = regexp_to_string + 28;
pub const relativeTo_string: u32 = reject_string + 20;
pub const resizable_string: u32 = relativeTo_string + 24;
pub const ResizableArrayBuffer_string: u32 = resizable_string + 24;
pub const return_string: u32 = ResizableArrayBuffer_string + 32;
pub const revoke_string: u32 = return_string + 20;
pub const roundingIncrement_string: u32 = revoke_string + 20;
pub const roundingMode_string: u32 = roundingIncrement_string + 32;
pub const RuntimeError_string: u32 = roundingMode_string + 24;
pub const Script_string: u32 = RuntimeError_string + 24;
pub const script_string: u32 = Script_string + 20;
pub const second_string: u32 = script_string + 20;
pub const seconds_string: u32 = second_string + 20;
pub const sentence_string: u32 = seconds_string + 20;
pub const set_space_string: u32 = sentence_string + 20;
pub const Set_string: u32 = set_space_string + 16;
pub const set_string: u32 = Set_string + 16;
pub const SetIterator_string: u32 = set_string + 16;
pub const setPrototypeOf_string: u32 = SetIterator_string + 24;
pub const ShadowRealm_string: u32 = setPrototypeOf_string + 28;
pub const SharedArrayBuffer_string: u32 = ShadowRealm_string + 24;
pub const short_string: u32 = SharedArrayBuffer_string + 32;
pub const sign_string: u32 = short_string + 20;
pub const size_string: u32 = sign_string + 16;
pub const smallestUnit_string: u32 = size_string + 16;
pub const source_string: u32 = smallestUnit_string + 24;
pub const sourceText_string: u32 = source_string + 20;
pub const stack_string: u32 = sourceText_string + 24;
pub const stackTraceLimit_string: u32 = stack_string + 20;
pub const static_initializer_string: u32 = stackTraceLimit_string + 28;
pub const sticky_string: u32 = static_initializer_string + 32;
pub const String_string: u32 = sticky_string + 20;
pub const string_string: u32 = String_string + 20;
pub const string_to_string: u32 = string_string + 20;
pub const suppressed_string: u32 = string_to_string + 28;
pub const SuppressedError_string: u32 = suppressed_string + 24;
pub const SuspendError_string: u32 = SuppressedError_string + 28;
pub const Symbol_iterator_string: u32 = SuspendError_string + 24;
pub const Symbol_match_all_string: u32 = Symbol_iterator_string + 28;
pub const Symbol_replace_string: u32 = Symbol_match_all_string + 28;
pub const symbol_species_string: u32 = Symbol_replace_string + 28;
pub const Symbol_species_string: u32 = symbol_species_string + 28;
pub const Symbol_split_string: u32 = Symbol_species_string + 28;
pub const Symbol_string: u32 = Symbol_split_string + 24;
pub const symbol_string: u32 = Symbol_string + 20;
pub const SyntaxError_string: u32 = symbol_string + 20;
pub const target_string: u32 = SyntaxError_string + 24;
pub const this_string: u32 = target_string + 20;
pub const throw_string: u32 = this_string + 16;
pub const timed_out_string: u32 = throw_string + 20;
pub const timeZone_string: u32 = timed_out_string + 24;
pub const timeZoneId_string: u32 = timeZone_string + 20;
pub const timeZoneName_string: u32 = timeZoneId_string + 24;
pub const toJSON_string: u32 = timeZoneName_string + 24;
pub const toString_string: u32 = toJSON_string + 20;
pub const total_string: u32 = toString_string + 20;
pub const true_string: u32 = total_string + 20;
pub const TypedArrayLength_string: u32 = true_string + 16;
pub const TypeError_string: u32 = TypedArrayLength_string + 44;
pub const Uint16Array_string: u32 = TypeError_string + 24;
pub const Uint32Array_string: u32 = Uint16Array_string + 24;
pub const Uint8Array_string: u32 = Uint32Array_string + 24;
pub const Uint8ClampedArray_string: u32 = Uint8Array_string + 24;
pub const undefined_string: u32 = Uint8ClampedArray_string + 32;
pub const undefined_to_string: u32 = undefined_string + 24;
pub const unicode_string: u32 = undefined_to_string + 32;
pub const unicodeSets_string: u32 = unicode_string + 20;
pub const unit_string: u32 = unicodeSets_string + 24;
pub const URIError_string: u32 = unit_string + 16;
pub const UTC_string: u32 = URIError_string + 20;
pub const WeakMap_string: u32 = UTC_string + 16;
pub const WeakRef_string: u32 = WeakMap_string + 20;
pub const WeakSet_string: u32 = WeakRef_string + 20;
pub const WebAssemblyException_string: u32 = WeakSet_string + 20;
pub const WebAssemblyModule_string: u32 = WebAssemblyException_string + 36;
pub const week_string: u32 = WebAssemblyModule_string + 32;
pub const weekOfYear_string: u32 = week_string + 16;
pub const weeks_string: u32 = weekOfYear_string + 24;
pub const with_string: u32 = weeks_string + 20;
pub const word_string: u32 = with_string + 16;
pub const written_string: u32 = word_string + 16;
pub const year_string: u32 = written_string + 20;
pub const yearMonthFromFields_string: u32 = year_string + 16;
pub const yearOfWeek_string: u32 = yearMonthFromFields_string + 32;
pub const years_string: u32 = yearOfWeek_string + 24;
pub const array_buffer_wasm_memory_symbol: u32 = years_string + 20;
pub const call_site_info_symbol: u32 = array_buffer_wasm_memory_symbol + 16;
pub const class_fields_symbol: u32 = call_site_info_symbol + 16;
pub const class_positions_symbol: u32 = class_fields_symbol + 16;
pub const detached_symbol: u32 = class_positions_symbol + 16;
pub const error_end_pos_symbol: u32 = detached_symbol + 16;
pub const error_message_symbol: u32 = error_end_pos_symbol + 16;
pub const error_script_symbol: u32 = error_message_symbol + 16;
pub const error_stack_symbol: u32 = error_script_symbol + 16;
pub const error_start_pos_symbol: u32 = error_stack_symbol + 16;
pub const frozen_symbol: u32 = error_start_pos_symbol + 16;
pub const interpreter_trampoline_symbol: u32 = frozen_symbol + 16;
pub const native_context_index_symbol: u32 = interpreter_trampoline_symbol + 16;
pub const nonextensible_symbol: u32 = native_context_index_symbol + 16;
pub const promise_debug_message_symbol: u32 = nonextensible_symbol + 16;
pub const promise_forwarding_handler_symbol: u32 = promise_debug_message_symbol + 16;
pub const promise_handled_by_symbol: u32 = promise_forwarding_handler_symbol + 16;
pub const promise_awaited_by_symbol: u32 = promise_handled_by_symbol + 16;
pub const regexp_result_regexp_input_symbol: u32 = promise_awaited_by_symbol + 16;
pub const regexp_result_regexp_last_index_symbol: u32 = regexp_result_regexp_input_symbol + 16;
pub const sealed_symbol: u32 = regexp_result_regexp_last_index_symbol + 16;
pub const template_literal_function_literal_id_symbol: u32 = sealed_symbol + 16;
pub const template_literal_slot_id_symbol: u32 = template_literal_function_literal_id_symbol + 16;
pub const wasm_cross_instance_call_symbol: u32 = template_literal_slot_id_symbol + 16;
pub const wasm_exception_tag_symbol: u32 = wasm_cross_instance_call_symbol + 16;
pub const wasm_exception_values_symbol: u32 = wasm_exception_tag_symbol + 16;
pub const wasm_uncatchable_symbol: u32 = wasm_exception_values_symbol + 16;
pub const wasm_debug_proxy_cache_symbol: u32 = wasm_uncatchable_symbol + 16;
pub const wasm_debug_proxy_names_symbol: u32 = wasm_debug_proxy_cache_symbol + 16;
pub const async_iterator_symbol: u32 = wasm_debug_proxy_names_symbol + 16;
pub const intl_fallback_symbol: u32 = async_iterator_symbol + 48;
pub const match_symbol: u32 = intl_fallback_symbol + 56;
pub const search_symbol: u32 = match_symbol + 40;
pub const unscopables_symbol: u32 = search_symbol + 44;
pub const dispose_symbol: u32 = unscopables_symbol + 48;
pub const async_dispose_symbol: u32 = dispose_symbol + 44;
pub const has_instance_symbol: u32 = async_dispose_symbol + 48;
pub const to_string_tag_symbol: u32 = has_instance_symbol + 48;
pub const constructor_string: u32 = to_string_tag_symbol + 120;
pub const next_string: u32 = constructor_string + 24;
pub const resolve_string: u32 = next_string + 16;
pub const then_string: u32 = resolve_string + 20;
pub const valueOf_string: u32 = then_string + 16;
pub const iterator_symbol: u32 = valueOf_string + 20;
pub const match_all_symbol: u32 = iterator_symbol + 16;
pub const replace_symbol: u32 = match_all_symbol + 16;
pub const species_symbol: u32 = replace_symbol + 16;
pub const split_symbol: u32 = species_symbol + 16;
pub const to_primitive_symbol: u32 = split_symbol + 16;
pub const is_concat_spreadable_symbol: u32 = to_primitive_symbol + 16;
pub const EmptySlowElementDictionary: u32 = is_concat_spreadable_symbol + 16;
pub const EmptySymbolTable: u32 = EmptySlowElementDictionary + 36;
pub const EmptyOrderedHashMap: u32 = EmptySymbolTable + 28;
pub const EmptyOrderedHashSet: u32 = EmptyOrderedHashMap + 20;
pub const EmptyFeedbackMetadata: u32 = EmptyOrderedHashSet + 20;
pub const GlobalThisBindingScopeInfo: u32 = EmptyFeedbackMetadata + 12;
pub const EmptyFunctionScopeInfo: u32 = GlobalThisBindingScopeInfo + 32;
pub const NativeScopeInfo: u32 = EmptyFunctionScopeInfo + 40;
pub const ShadowRealmScopeInfo: u32 = NativeScopeInfo + 24;
pub const ManyClosuresCell: u32 = ShadowRealmScopeInfo + 24;
pub const PreallocatedNumberStringTable: u32 = ManyClosuresCell + 16;
pub const TheHoleValue: u32 = 0xfffd;
pub const PropertyCellHoleValue: u32 = 0x2fffd;
// -- End of page 0 --
pub const HashTableHoleValue: u32 = 0x4fffd;
pub const PromiseHoleValue: u32 = 0x6fffd;
// -- End of page 1 --
pub const TdzHoleValue: u32 = 0x8fffd;
pub const UninitializedValue: u32 = 0xafffd;
// -- End of page 2 --
pub const ArgumentsMarker: u32 = 0xcfffd;
pub const TerminationException: u32 = 0xefffd;
// -- End of page 3 --
pub const Exception: u32 = 0x10fffd;
pub const OptimizedOut: u32 = 0x12fffd;
// -- End of page 4 --
pub const StaleRegister: u32 = 0x14fffd;
pub const SelfReferenceMarker: u32 = 0x16fffd;
// -- End of page 5 --
pub const BasicBlockCountersMarker: u32 = 0x18fffd;
pub const WasmNull: u32 = 0x1a0001;
pub const JSMessageObjectMap: u32 = 0x1b0001;
pub const ExternalMap: u32 = 0x1b0029;
pub const CppHeapExternalMap: u32 = 0x1b0051;
pub const CppGCManagedBaseMap: u32 = 0x1b0079;
pub const NoOpNamedInterceptorInfo: u32 = 0x1b00a1;
pub const NoOpIndexedInterceptorInfo: u32 = 0x1b00f5;

pub const FirstAllocatedRoot: u32 = UndefinedValue;
pub const LastAllocatedRoot: u32 = NoOpIndexedInterceptorInfo;
/// All holes lie between these two.
pub const FirstHole: u32 = TheHoleValue;
pub const LastHole: u32 = BasicBlockCountersMarker;
/// The maps of JavaScript's objects lie behind this address, all other maps before it. An immediate of arm64.
pub const NonJsReceiverMapLimit: u32 = JSMessageObjectMap & !0xfff;

static TABLE: [u32; 1032] = [
    UndefinedValue,
    TheHoleValue,
    NullValue,
    TrueValue,
    FalseValue,
    empty_string,
    prototype_string,
    name_string,
    length_string,
    ByteArrayMap,
    FixedArrayMap,
    FixedCOWArrayMap,
    FixedDoubleArrayMap,
    HashTableMap,
    SymbolMap,
    SeqOneByteStringMap,
    InternalizedOneByteStringMap,
    SharedFunctionInfoMap,
    CellMap,
    GlobalPropertyCellMap,
    HeapNumberMap,
    TransitionArrayMap,
    PropertyArrayMap,
    WeakFixedArrayMap,
    EmptyEnumCache,
    EmptyScopeInfo,
    EmptyPropertyArray,
    EmptyFixedArray,
    EmptyDescriptorArray,
    EmptyWeakArrayList,
    InvalidPrototypeValidityCell,
    ManyClosuresCell,
    ArgumentsMarker,
    Exception,
    HashTableHoleValue,
    OptimizedOut,
    PromiseHoleValue,
    PropertyCellHoleValue,
    StaleRegister,
    TerminationException,
    TdzHoleValue,
    UninitializedValue,
    MetaMap,
    WeakHomomorphicFixedArrayMap,
    FreeSpaceMap,
    OnePointerFillerMap,
    TwoPointerFillerMap,
    AccessorInfoMap,
    ArrayListMap,
    BigIntMap,
    ClosureFeedbackCellArrayMap,
    ContextCellMap,
    CoverageInfoMap,
    DictionaryTemplateInfoMap,
    DoubleStringCacheMap,
    FeedbackMetadataArrayMap,
    FeedbackVectorMap,
    ForeignMap,
    HashSeedWrapperMap,
    FunctionTemplateInfoMap,
    GlobalDictionaryMap,
    InterceptorInfoMap,
    ManyClosuresCellMap,
    MegaDomHandlerMap,
    ModuleInfoMap,
    NameDictionaryMap,
    NameToIndexHashTableMap,
    NoClosuresCellMap,
    NumberDictionaryMap,
    ObjectBoilerplateDescriptionMap,
    ObjectTemplateInfoMap,
    OneClosureCellMap,
    OrderedHashMapMap,
    OrderedHashSetMap,
    OrderedNameDictionaryMap,
    PreparseDataMap,
    RegExpMatchInfoMap,
    RegisteredSymbolTableMap,
    ScopeInfoMap,
    ScriptContextTableMap,
    SloppyArgumentsElementsMap,
    SimpleNameDictionaryMap,
    SimpleNumberDictionaryMap,
    SmallOrderedHashMapMap,
    SmallOrderedHashSetMap,
    SmallOrderedNameDictionaryMap,
    SourceTextModuleMap,
    SwissNameDictionaryMap,
    SyntheticModuleMap,
    WasmFuncRefMap,
    WasmNullMap,
    WasmResumeDataMap,
    WasmContinuationObjectMap,
    WasmStackObjectMap,
    WasmTypeInfoMap,
    WeakArrayListMap,
    EphemeronHashTableMap,
    EmbedderDataArrayMap,
    WeakCellMap,
    UninitializedHeapNumberMap,
    AtomRegExpDataMap,
    CodeMap,
    DebugInfoMap,
    InstructionStreamMap,
    InterpreterDataMap,
    IrRegExpDataMap,
    ProtectedFixedArrayMap,
    ProtectedWeakFixedArrayMap,
    RegExpDataMap,
    SharedFunctionInfoWrapperMap,
    TrustedForeignMap,
    TrustedWeakFixedArrayMap,
    WasmCapiFunctionDataMap,
    WasmDispatchTableMap,
    WasmDispatchTableForImportsMap,
    WasmExportedFunctionDataMap,
    WasmImportDataMap,
    WasmInternalFunctionMap,
    WasmSuspenderObjectMap,
    WasmTrustedInstanceDataMap,
    BytecodeArrayMap,
    TrustedByteArrayMap,
    TrustedFixedArrayMap,
    UncompiledDataWithoutPreparseDataMap,
    UncompiledDataWithPreparseDataMap,
    UncompiledDataWithoutPreparseDataWithJobMap,
    UncompiledDataWithPreparseDataAndJobMap,
    SeqTwoByteStringMap,
    ConsTwoByteStringMap,
    ConsOneByteStringMap,
    ThinTwoByteStringMap,
    ThinOneByteStringMap,
    SlicedTwoByteStringMap,
    SlicedOneByteStringMap,
    ExternalTwoByteStringMap,
    ExternalOneByteStringMap,
    InternalizedTwoByteStringMap,
    ExternalInternalizedTwoByteStringMap,
    ExternalInternalizedOneByteStringMap,
    UncachedExternalInternalizedTwoByteStringMap,
    UncachedExternalInternalizedOneByteStringMap,
    UncachedExternalTwoByteStringMap,
    UncachedExternalOneByteStringMap,
    SharedSeqOneByteStringMap,
    SharedSeqTwoByteStringMap,
    SharedExternalOneByteStringMap,
    SharedExternalTwoByteStringMap,
    SharedUncachedExternalOneByteStringMap,
    SharedUncachedExternalTwoByteStringMap,
    UndefinedMap,
    NullMap,
    BooleanMap,
    HoleMap,
    DescriptorArrayMap,
    OnHeapBasicBlockProfilerDataMap,
    TurbofanBitsetTypeMap,
    TurbofanUnionTypeMap,
    TurbofanRangeTypeMap,
    TurbofanHeapConstantTypeMap,
    TurbofanOtherNumberConstantTypeMap,
    TurboshaftWord32RangeTypeMap,
    TurboshaftWord32SetTypeMap,
    TurboshaftWord64RangeTypeMap,
    TurboshaftWord64SetTypeMap,
    TurboshaftFloat64RangeTypeMap,
    TurboshaftFloat64SetTypeMap,
    SortStateMap,
    WasmFastApiCallDataMap,
    WasmStringViewIterMap,
    EmptyByteArray,
    EmptyObjectBoilerplateDescription,
    EmptyArrayBoilerplateDescription,
    EmptyClosureFeedbackCellArray,
    EmptySlowElementDictionary,
    EmptyOrderedHashMap,
    EmptyOrderedHashSet,
    EmptyFeedbackMetadata,
    EmptyPropertyDictionary,
    EmptyOrderedPropertyDictionary,
    EmptySwissPropertyDictionary,
    NoOpNamedInterceptorInfo,
    NoOpIndexedInterceptorInfo,
    EmptyArrayList,
    EmptyWeakFixedArray,
    NanValue,
    UndefinedNanValue,
    HoleNanValue,
    InfinityValue,
    MinusZeroValue,
    MinusInfinityValue,
    MaxSafeInteger,
    MaxUInt32,
    SmiMinValue,
    SmiMaxValuePlusOne,
    SelfReferenceMarker,
    BasicBlockCountersMarker,
    GlobalThisBindingScopeInfo,
    EmptyFunctionScopeInfo,
    NativeScopeInfo,
    ShadowRealmScopeInfo,
    EmptySymbolTable,
    UndefinedContextCell,
    HashSeed,
    PreallocatedNumberStringTable,
    WasmNull,
    enumerable_string,
    configurable_string,
    value_string,
    writable_string,
    adoptText_string,
    approximatelySign_string,
    baseName_string,
    accounting_string,
    breakType_string,
    calendars_string,
    cardinal_string,
    caseFirst_string,
    ceil_string,
    compare_string,
    collation_string,
    collations_string,
    compact_string,
    compactDisplay_string,
    currency_string,
    currencyDisplay_string,
    currencySign_string,
    dateStyle_string,
    dateTimeField_string,
    dayPeriod_string,
    daysDisplay_string,
    decimal_string,
    dialect_string,
    digital_string,
    endRange_string,
    engineering_string,
    exceptZero_string,
    expand_string,
    exponentInteger_string,
    exponentMinusSign_string,
    exponentSeparator_string,
    fallback_string,
    first_string,
    firstDay_string,
    firstDayOfWeek_string,
    floor_string,
    format_string,
    formatMatcher_string,
    fraction_string,
    fractionalDigits_string,
    fractionalSecond_string,
    full_string,
    granularity_string,
    grapheme_string,
    group_string,
    h11_string,
    h12_string,
    h23_string,
    h24_string,
    halfCeil_string,
    halfEven_string,
    halfExpand_string,
    halfFloor_string,
    halfTrunc_string,
    hour12_string,
    hourCycle_string,
    hourCycles_string,
    hoursDisplay_string,
    ideo_string,
    ignorePunctuation_string,
    Invalid_Date_string,
    integer_string,
    isWordLike_string,
    kana_string,
    language_string,
    languageDisplay_string,
    lessPrecision_string,
    letter_string,
    list_string,
    literal_string,
    locale_string,
    localeMatcher_string,
    loose_string,
    lower_string,
    ltr_string,
    maximumFractionDigits_string,
    maximumSignificantDigits_string,
    microsecondsDisplay_string,
    millisecondsDisplay_string,
    min2_string,
    minimalDays_string,
    minimumFractionDigits_string,
    minimumIntegerDigits_string,
    minimumSignificantDigits_string,
    minus_0,
    minusSign_string,
    minutesDisplay_string,
    monthsDisplay_string,
    morePrecision_string,
    nan_string,
    nanosecondsDisplay_string,
    narrowSymbol_string,
    negative_string,
    never_string,
    none_string,
    notation_string,
    normal_string,
    numberingSystem_string,
    numberingSystems_string,
    numeric_string,
    ordinal_string,
    percentSign_string,
    plusSign_string,
    quarter_string,
    region_string,
    relatedYear_string,
    roundingPriority_string,
    rtl_string,
    scientific_string,
    secondsDisplay_string,
    segment_string,
    SegmentIterator_string,
    Segments_string,
    sensitivity_string,
    sep_string,
    shared_string,
    signDisplay_string,
    standard_string,
    startRange_string,
    strict_string,
    stripIfInteger_string,
    style_string,
    term_string,
    textInfo_string,
    timeStyle_string,
    timeZones_string,
    trailingZeroDisplay_string,
    trunc_string,
    two_digit_string,
    type_string,
    unknown_string,
    upper_string,
    usage_string,
    useGrouping_string,
    unitDisplay_string,
    variants_string,
    weekday_string,
    weekend_string,
    weeksDisplay_string,
    weekInfo_string,
    yearName_string,
    yearsDisplay_string,
    ascii_nul_string,
    ascii_soh_string,
    ascii_stx_string,
    ascii_etx_string,
    ascii_eot_string,
    ascii_enq_string,
    ascii_ack_string,
    ascii_bel_string,
    ascii_bs_string,
    ascii_ht_string,
    ascii_lf_string,
    ascii_vt_string,
    ascii_ff_string,
    ascii_cr_string,
    ascii_so_string,
    ascii_si_string,
    ascii_dle_string,
    ascii_dc1_string,
    ascii_dc2_string,
    ascii_dc3_string,
    ascii_dc4_string,
    ascii_nak_string,
    ascii_syn_string,
    ascii_etb_string,
    ascii_can_string,
    ascii_em_string,
    ascii_sub_string,
    ascii_esc_string,
    ascii_fs_string,
    ascii_gs_string,
    ascii_rs_string,
    ascii_us_string,
    space_string,
    exclamation_mark_string,
    double_quotes_string,
    hash_string,
    dollar_string,
    percent_sign_string,
    ampersand_string,
    single_quote_string,
    open_parenthesis_string,
    close_parenthesis_string,
    asterisk_string,
    plus_string,
    comma_string,
    minus_string,
    dot_string,
    slash_string,
    zero_string,
    one_string,
    two_string,
    three_string,
    four_string,
    five_string,
    six_string,
    seven_string,
    eight_string,
    nine_string,
    colon_string,
    semicolon_string,
    less_than_string,
    equals_string,
    greater_than_string,
    question_mark_string,
    at_sign_string,
    A_string,
    B_string,
    C_string,
    D_string,
    E_string,
    F_string,
    G_string,
    H_string,
    I_string,
    J_string,
    K_string,
    L_string,
    M_string,
    N_string,
    O_string,
    P_string,
    Q_string,
    R_string,
    S_string,
    T_string,
    U_string,
    V_string,
    W_string,
    X_string,
    Y_string,
    Z_string,
    open_bracket_string,
    backslash_string,
    close_bracket_string,
    caret_string,
    underscore_string,
    backtick_string,
    a_string,
    b_string,
    c_string,
    d_string,
    e_string,
    f_string,
    g_string,
    h_string,
    i_string,
    j_string,
    k_string,
    l_string,
    m_string,
    n_string,
    o_string,
    p_string,
    q_string,
    r_string,
    s_string,
    t_string,
    u_string,
    v_string,
    w_string,
    x_string,
    y_string,
    z_string,
    open_brace_string,
    pipe_string,
    close_brace_string,
    tilde_string,
    ascii_del_string,
    latin1_80_string,
    latin1_81_string,
    latin1_82_string,
    latin1_83_string,
    latin1_84_string,
    latin1_85_string,
    latin1_86_string,
    latin1_87_string,
    latin1_88_string,
    latin1_89_string,
    latin1_8a_string,
    latin1_8b_string,
    latin1_8c_string,
    latin1_8d_string,
    latin1_8e_string,
    latin1_8f_string,
    latin1_90_string,
    latin1_91_string,
    latin1_92_string,
    latin1_93_string,
    latin1_94_string,
    latin1_95_string,
    latin1_96_string,
    latin1_97_string,
    latin1_98_string,
    latin1_99_string,
    latin1_9a_string,
    latin1_9b_string,
    latin1_9c_string,
    latin1_9d_string,
    latin1_9e_string,
    latin1_9f_string,
    latin1_a0_string,
    latin1_a1_string,
    latin1_a2_string,
    latin1_a3_string,
    latin1_a4_string,
    latin1_a5_string,
    latin1_a6_string,
    latin1_a7_string,
    latin1_a8_string,
    latin1_a9_string,
    latin1_aa_string,
    latin1_ab_string,
    latin1_ac_string,
    latin1_ad_string,
    latin1_ae_string,
    latin1_af_string,
    latin1_b0_string,
    latin1_b1_string,
    latin1_b2_string,
    latin1_b3_string,
    latin1_b4_string,
    latin1_b5_string,
    latin1_b6_string,
    latin1_b7_string,
    latin1_b8_string,
    latin1_b9_string,
    latin1_ba_string,
    latin1_bb_string,
    latin1_bc_string,
    latin1_bd_string,
    latin1_be_string,
    latin1_bf_string,
    latin1_c0_string,
    latin1_c1_string,
    latin1_c2_string,
    latin1_c3_string,
    latin1_c4_string,
    latin1_c5_string,
    latin1_c6_string,
    latin1_c7_string,
    latin1_c8_string,
    latin1_c9_string,
    latin1_ca_string,
    latin1_cb_string,
    latin1_cc_string,
    latin1_cd_string,
    latin1_ce_string,
    latin1_cf_string,
    latin1_d0_string,
    latin1_d1_string,
    latin1_d2_string,
    latin1_d3_string,
    latin1_d4_string,
    latin1_d5_string,
    latin1_d6_string,
    latin1_d7_string,
    latin1_d8_string,
    latin1_d9_string,
    latin1_da_string,
    latin1_db_string,
    latin1_dc_string,
    latin1_dd_string,
    latin1_de_string,
    latin1_df_string,
    latin1_e0_string,
    latin1_e1_string,
    latin1_e2_string,
    latin1_e3_string,
    latin1_e4_string,
    latin1_e5_string,
    latin1_e6_string,
    latin1_e7_string,
    latin1_e8_string,
    latin1_e9_string,
    latin1_ea_string,
    latin1_eb_string,
    latin1_ec_string,
    latin1_ed_string,
    latin1_ee_string,
    latin1_ef_string,
    latin1_f0_string,
    latin1_f1_string,
    latin1_f2_string,
    latin1_f3_string,
    latin1_f4_string,
    latin1_f5_string,
    latin1_f6_string,
    latin1_f7_string,
    latin1_f8_string,
    latin1_f9_string,
    latin1_fa_string,
    latin1_fb_string,
    latin1_fc_string,
    latin1_fd_string,
    latin1_fe_string,
    latin1_ff_string,
    add_string,
    AggregateError_string,
    alphabet_string,
    always_string,
    anonymous_string,
    apply_string,
    Arguments_string,
    arguments_string,
    arguments_to_string,
    Array_string,
    array_to_string,
    ArrayBuffer_string,
    ArrayIterator_string,
    as_string,
    assert_string,
    async_string,
    auto_string,
    BigInt64Array_string,
    BigInt_string,
    bigint_string,
    BigUint64Array_string,
    bind_string,
    blank_string,
    Boolean_string,
    boolean_string,
    boolean_to_string,
    bound__string,
    buffer_string,
    byte_length_string,
    byte_offset_string,
    calendar_string,
    calendarId_string,
    calendarName_string,
    callee_string,
    caller_string,
    cause_string,
    character_string,
    code_string,
    column_string,
    CompileError_string,
    computed_string,
    conjunction_string,
    console_string,
    constrain_string,
    construct_string,
    current_string,
    Date_string,
    date_to_string,
    dateAdd_string,
    dateFromFields_string,
    dateUntil_string,
    day_string,
    dayOfWeek_string,
    dayOfYear_string,
    days_string,
    daysInMonth_string,
    daysInWeek_string,
    daysInYear_string,
    default_string,
    defer_string,
    Deferred_Module_string,
    defineProperty_string,
    deleteProperty_string,
    detached_string,
    direction_string,
    disambiguation_string,
    disjunction_string,
    disposed_string,
    done_string,
    dot_brand_string,
    dot_catch_string,
    dot_default_string,
    dot_for_string,
    dot_generator_object_string,
    dot_home_object_string,
    dot_new_target_string,
    dot_repl_result_string,
    dot_result_string,
    dot_static_home_object_string,
    dot_switch_tag_string,
    dot_this_function_string,
    dotAll_string,
    element_string,
    epochMilliseconds_string,
    epochNanoseconds_string,
    era_string,
    eraYear_string,
    Error_string,
    error_string,
    error_to_string,
    errors_string,
    eval_string,
    EvalError_string,
    exception_string,
    exec_string,
    false_string,
    fields_string,
    FinalizationRegistry_string,
    flags_string,
    Float16Array_string,
    Float32Array_string,
    Float64Array_string,
    fractionalSecondDigits_string,
    from_string,
    function_native_code_string,
    Function_prototype_apply_string,
    Function_prototype_call_string,
    Function_string,
    function_string,
    function_to_string,
    Generator_string,
    get_space_string,
    get_string,
    getOffsetNanosecondsFor_string,
    getOwnPropertyDescriptor_string,
    getPossibleInstantsFor_string,
    getPrototypeOf_string,
    getTimeZoneTransition_string,
    global_string,
    globalThis_string,
    groups_string,
    growable_string,
    has_string,
    hasIndices_string,
    hour_string,
    hours_string,
    hoursInDay_string,
    id_string,
    ignoreCase_string,
    illegal_access_string,
    illegal_argument_string,
    immutable_string,
    index_string,
    indices_string,
    Infinity_string,
    infinity_string,
    inLeapYear_string,
    input_string,
    instance_members_initializer_string,
    Int16Array_string,
    Int32Array_string,
    Int8Array_string,
    isExtensible_string,
    iso8601_string,
    isoDay_string,
    isoHour_string,
    isoMicrosecond_string,
    isoMillisecond_string,
    isoMinute_string,
    isoMonth_string,
    isoNanosecond_string,
    isoSecond_string,
    isoYear_string,
    Iterator_string,
    jsMemoryEstimate_string,
    jsMemoryRange_string,
    keys_string,
    largestUnit_string,
    last_chunk_handling_string,
    lastIndex_string,
    let_string,
    line_string,
    linear_string,
    LinkError_string,
    long_string,
    Map_string,
    MapIterator_string,
    max_byte_length_string,
    medium_string,
    mergeFields_string,
    message_string,
    meta_string,
    microsecond_string,
    microseconds_string,
    millisecond_string,
    milliseconds_string,
    minus_Infinity_string,
    minute_string,
    minutes_string,
    Module_string,
    month_string,
    monthCode_string,
    monthDayFromFields_string,
    months_string,
    monthsInYear_string,
    multiline_string,
    NaN_string,
    nanosecond_string,
    nanoseconds_string,
    narrow_string,
    native_string,
    NFC_string,
    NFD_string,
    NFKC_string,
    NFKD_string,
    not_equal_string,
    null_string,
    null_to_string,
    Number_string,
    number_string,
    number_to_string,
    Object_prototype_string,
    Object_string,
    object_string,
    object_to_string,
    offset_string,
    offsetNanoseconds_string,
    ok_string,
    other_string,
    overflow_string,
    ownKeys_string,
    percent_string,
    plainDate_string,
    plainTime_string,
    position_string,
    preventExtensions_string,
    private_constructor_string,
    Promise_string,
    promise_string,
    proto_string,
    proxy_string,
    Proxy_string,
    query_colon_string,
    RangeError_string,
    raw_json_string,
    raw_string,
    read_string,
    ReferenceError_string,
    ReflectGet_string,
    ReflectHas_string,
    RegExp_string,
    regexp_to_string,
    reject_string,
    relativeTo_string,
    resizable_string,
    ResizableArrayBuffer_string,
    return_string,
    revoke_string,
    roundingIncrement_string,
    roundingMode_string,
    RuntimeError_string,
    Script_string,
    script_string,
    second_string,
    seconds_string,
    sentence_string,
    set_space_string,
    Set_string,
    set_string,
    SetIterator_string,
    setPrototypeOf_string,
    ShadowRealm_string,
    SharedArrayBuffer_string,
    short_string,
    sign_string,
    size_string,
    smallestUnit_string,
    source_string,
    sourceText_string,
    stack_string,
    stackTraceLimit_string,
    static_initializer_string,
    sticky_string,
    String_string,
    string_string,
    string_to_string,
    suppressed_string,
    SuppressedError_string,
    SuspendError_string,
    Symbol_iterator_string,
    Symbol_match_all_string,
    Symbol_replace_string,
    symbol_species_string,
    Symbol_species_string,
    Symbol_split_string,
    Symbol_string,
    symbol_string,
    SyntaxError_string,
    target_string,
    this_string,
    throw_string,
    timed_out_string,
    timeZone_string,
    timeZoneId_string,
    timeZoneName_string,
    toJSON_string,
    toString_string,
    total_string,
    true_string,
    TypedArrayLength_string,
    TypeError_string,
    Uint16Array_string,
    Uint32Array_string,
    Uint8Array_string,
    Uint8ClampedArray_string,
    undefined_string,
    undefined_to_string,
    unicode_string,
    unicodeSets_string,
    unit_string,
    URIError_string,
    UTC_string,
    WeakMap_string,
    WeakRef_string,
    WeakSet_string,
    WebAssemblyException_string,
    WebAssemblyModule_string,
    week_string,
    weekOfYear_string,
    weeks_string,
    with_string,
    word_string,
    written_string,
    year_string,
    yearMonthFromFields_string,
    yearOfWeek_string,
    years_string,
    not_mapped_symbol,
    uninitialized_symbol,
    megamorphic_symbol,
    elements_transition_symbol,
    mega_dom_symbol,
    array_buffer_wasm_memory_symbol,
    call_site_info_symbol,
    class_fields_symbol,
    class_positions_symbol,
    detached_symbol,
    error_end_pos_symbol,
    error_message_symbol,
    error_script_symbol,
    error_stack_symbol,
    error_start_pos_symbol,
    frozen_symbol,
    interpreter_trampoline_symbol,
    native_context_index_symbol,
    nonextensible_symbol,
    promise_debug_message_symbol,
    promise_forwarding_handler_symbol,
    promise_handled_by_symbol,
    promise_awaited_by_symbol,
    regexp_result_regexp_input_symbol,
    regexp_result_regexp_last_index_symbol,
    sealed_symbol,
    template_literal_function_literal_id_symbol,
    template_literal_slot_id_symbol,
    wasm_cross_instance_call_symbol,
    wasm_exception_tag_symbol,
    wasm_exception_values_symbol,
    wasm_uncatchable_symbol,
    wasm_debug_proxy_cache_symbol,
    wasm_debug_proxy_names_symbol,
    async_iterator_symbol,
    intl_fallback_symbol,
    match_symbol,
    search_symbol,
    unscopables_symbol,
    dispose_symbol,
    async_dispose_symbol,
    has_instance_symbol,
    to_string_tag_symbol,
    PromiseFulfillReactionJobTaskMap,
    PromiseRejectReactionJobTaskMap,
    AsyncResumeTaskMap,
    CallableTaskMap,
    CallbackTaskMap,
    PromiseResolveThenableJobTaskMap,
    AccessCheckInfoMap,
    AccessorPairMap,
    AliasedArgumentsEntryMap,
    ArrayBoilerplateDescriptionMap,
    AsyncGeneratorRequestMap,
    BreakPointMap,
    BreakPointInfoMap,
    BytecodeWrapperMap,
    CallSiteInfoMap,
    ClassBoilerplateMap,
    ClassPositionsMap,
    CodeWrapperMap,
    DebugScriptScopeInfoMap,
    EnumCacheMap,
    ErrorStackDataMap,
    ForInEnumeratorHolderMap,
    FunctionTemplateRareDataMap,
    ModuleRequestMap,
    PromiseCapabilityMap,
    PromiseReactionMap,
    PropertyDescriptorObjectMap,
    PrototypeInfoMap,
    PrototypeSharedClosureInfoMap,
    RegExpBoilerplateDescriptionMap,
    RegExpDataWrapperMap,
    ScriptMap,
    ScriptOrModuleMap,
    SourceTextModuleInfoEntryMap,
    StackFrameInfoMap,
    StackTraceInfoMap,
    TemplateObjectDescriptionMap,
    Tuple2Map,
    WasmExceptionTagMap,
    AllocationSiteMap,
    constructor_string,
    next_string,
    resolve_string,
    then_string,
    valueOf_string,
    iterator_symbol,
    match_all_symbol,
    replace_symbol,
    species_symbol,
    split_symbol,
    to_primitive_symbol,
    is_concat_spreadable_symbol,
    LoadHandler1Map,
    LoadHandler2Map,
    LoadHandler3Map,
    LoadHandler4Map,
    LoadHandler5Map,
    StoreHandler0Map,
    StoreHandler1Map,
    StoreHandler2Map,
    StoreHandler3Map,
    ExternalMap,
    JSMessageObjectMap,
    CppHeapExternalMap,
    CppGCManagedBaseMap,
];

pub unsafe fn AddressOf(index: RootIndex) -> u32 {
    if IS_OUT_OF_DATE {
        *(&raw const *Isolate::roots_table(rt::this(Isolate::Current())) as *const usize).add(index as usize) as u32
    } else {
        TABLE[index as usize]
    }
}

pub unsafe fn AreOutOfDate() -> bool { IS_OUT_OF_DATE }
