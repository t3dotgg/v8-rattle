// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/roots/roots-inl.h, src/roots/roots.cc, src/roots/roots.h

use crate::include::v8_internal::Internals;
use crate::lib::functional::LtWithA;
use crate::src::base::bounds::is_in_range_usize;
use crate::src::base::logging::{check, cmp_eq_impl_ptr_5, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::{cast, unchecked_cast};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::ContextCell;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::wasm::wasm_objects::WasmNull;

/// Declare all the root indices.  This defines the root list order.
/// clang-format off
#[repr(u16)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RootIndex {
    UndefinedValue,
    TheHoleValue,
    NullValue,
    TrueValue,
    FalseValue,
    KemptyString,
    KprototypeString,
    KnameString,
    KlengthString,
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
    KenumerableString,
    KconfigurableString,
    KvalueString,
    KwritableString,
    KadoptTextString,
    KapproximatelySignString,
    KbaseNameString,
    KaccountingString,
    KbreakTypeString,
    KcalendarsString,
    KcardinalString,
    KcaseFirstString,
    KceilString,
    KcompareString,
    KcollationString,
    KcollationsString,
    KcompactString,
    KcompactDisplayString,
    KcurrencyString,
    KcurrencyDisplayString,
    KcurrencySignString,
    KdateStyleString,
    KdateTimeFieldString,
    KdayPeriodString,
    KdaysDisplayString,
    KdecimalString,
    KdialectString,
    KdigitalString,
    KendRangeString,
    KengineeringString,
    KexceptZeroString,
    KexpandString,
    KexponentIntegerString,
    KexponentMinusSignString,
    KexponentSeparatorString,
    KfallbackString,
    KfirstString,
    KfirstDayString,
    KfirstDayOfWeekString,
    KfloorString,
    KformatString,
    KformatMatcherString,
    KfractionString,
    KfractionalDigitsString,
    KfractionalSecondString,
    KfullString,
    KgranularityString,
    KgraphemeString,
    KgroupString,
    Kh11String,
    Kh12String,
    Kh23String,
    Kh24String,
    KhalfCeilString,
    KhalfEvenString,
    KhalfExpandString,
    KhalfFloorString,
    KhalfTruncString,
    Khour12String,
    KhourCycleString,
    KhourCyclesString,
    KhoursDisplayString,
    KideoString,
    KignorePunctuationString,
    Invalid_Date_string,
    KintegerString,
    KisWordLikeString,
    KkanaString,
    KlanguageString,
    KlanguageDisplayString,
    KlessPrecisionString,
    KletterString,
    KlistString,
    KliteralString,
    KlocaleString,
    KlocaleMatcherString,
    KlooseString,
    KlowerString,
    KltrString,
    KmaximumFractionDigitsString,
    KmaximumSignificantDigitsString,
    KmicrosecondsDisplayString,
    KmillisecondsDisplayString,
    Kmin2String,
    KminimalDaysString,
    KminimumFractionDigitsString,
    KminimumIntegerDigitsString,
    KminimumSignificantDigitsString,
    Kminus0,
    KminusSignString,
    KminutesDisplayString,
    KmonthsDisplayString,
    KmorePrecisionString,
    KnanString,
    KnanosecondsDisplayString,
    KnarrowSymbolString,
    KnegativeString,
    KneverString,
    KnoneString,
    KnotationString,
    KnormalString,
    KnumberingSystemString,
    KnumberingSystemsString,
    KnumericString,
    KordinalString,
    KpercentSignString,
    KplusSignString,
    KquarterString,
    KregionString,
    KrelatedYearString,
    KroundingPriorityString,
    KrtlString,
    KscientificString,
    KsecondsDisplayString,
    KsegmentString,
    SegmentIterator_string,
    Segments_string,
    KsensitivityString,
    KsepString,
    KsharedString,
    KsignDisplayString,
    KstandardString,
    KstartRangeString,
    KstrictString,
    KstripIfIntegerString,
    KstyleString,
    KtermString,
    KtextInfoString,
    KtimeStyleString,
    KtimeZonesString,
    KtrailingZeroDisplayString,
    KtruncString,
    KtwoDigitString,
    KtypeString,
    KunknownString,
    KupperString,
    KusageString,
    KuseGroupingString,
    KunitDisplayString,
    KvariantsString,
    KweekdayString,
    KweekendString,
    KweeksDisplayString,
    KweekInfoString,
    KyearNameString,
    KyearsDisplayString,
    KasciiNulString,
    KasciiSohString,
    KasciiStxString,
    KasciiEtxString,
    KasciiEotString,
    KasciiEnqString,
    KasciiAckString,
    KasciiBelString,
    KasciiBsString,
    KasciiHtString,
    KasciiLfString,
    KasciiVtString,
    KasciiFfString,
    KasciiCrString,
    KasciiSoString,
    KasciiSiString,
    KasciiDleString,
    KasciiDc1String,
    KasciiDc2String,
    KasciiDc3String,
    KasciiDc4String,
    KasciiNakString,
    KasciiSynString,
    KasciiEtbString,
    KasciiCanString,
    KasciiEmString,
    KasciiSubString,
    KasciiEscString,
    KasciiFsString,
    KasciiGsString,
    KasciiRsString,
    KasciiUsString,
    KspaceString,
    KexclamationMarkString,
    KdoubleQuotesString,
    KhashString,
    KdollarString,
    KpercentSignString_,
    KampersandString,
    KsingleQuoteString,
    KopenParenthesisString,
    KcloseParenthesisString,
    KasteriskString,
    KplusString,
    KcommaString,
    KminusString,
    KdotString,
    KslashString,
    KzeroString,
    KoneString,
    KtwoString,
    KthreeString,
    KfourString,
    KfiveString,
    KsixString,
    KsevenString,
    KeightString,
    KnineString,
    KcolonString,
    KsemicolonString,
    KlessThanString,
    KequalsString,
    KgreaterThanString,
    KquestionMarkString,
    KatSignString,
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
    KopenBracketString,
    KbackslashString,
    KcloseBracketString,
    KcaretString,
    KunderscoreString,
    KbacktickString,
    KaString,
    KbString,
    KcString,
    KdString,
    KeString,
    KfString,
    KgString,
    KhString,
    KiString,
    KjString,
    KkString,
    KlString,
    KmString,
    KnString,
    KoString,
    KpString,
    KqString,
    KrString,
    KsString,
    KtString,
    KuString,
    KvString,
    KwString,
    KxString,
    KyString,
    KzString,
    KopenBraceString,
    KpipeString,
    KcloseBraceString,
    KtildeString,
    KasciiDelString,
    Klatin1_80String,
    Klatin1_81String,
    Klatin1_82String,
    Klatin1_83String,
    Klatin1_84String,
    Klatin1_85String,
    Klatin1_86String,
    Klatin1_87String,
    Klatin1_88String,
    Klatin1_89String,
    Klatin1_8aString,
    Klatin1_8bString,
    Klatin1_8cString,
    Klatin1_8dString,
    Klatin1_8eString,
    Klatin1_8fString,
    Klatin1_90String,
    Klatin1_91String,
    Klatin1_92String,
    Klatin1_93String,
    Klatin1_94String,
    Klatin1_95String,
    Klatin1_96String,
    Klatin1_97String,
    Klatin1_98String,
    Klatin1_99String,
    Klatin1_9aString,
    Klatin1_9bString,
    Klatin1_9cString,
    Klatin1_9dString,
    Klatin1_9eString,
    Klatin1_9fString,
    Klatin1A0String,
    Klatin1A1String,
    Klatin1A2String,
    Klatin1A3String,
    Klatin1A4String,
    Klatin1A5String,
    Klatin1A6String,
    Klatin1A7String,
    Klatin1A8String,
    Klatin1A9String,
    Klatin1AaString,
    Klatin1AbString,
    Klatin1AcString,
    Klatin1AdString,
    Klatin1AeString,
    Klatin1AfString,
    Klatin1B0String,
    Klatin1B1String,
    Klatin1B2String,
    Klatin1B3String,
    Klatin1B4String,
    Klatin1B5String,
    Klatin1B6String,
    Klatin1B7String,
    Klatin1B8String,
    Klatin1B9String,
    Klatin1BaString,
    Klatin1BbString,
    Klatin1BcString,
    Klatin1BdString,
    Klatin1BeString,
    Klatin1BfString,
    Klatin1C0String,
    Klatin1C1String,
    Klatin1C2String,
    Klatin1C3String,
    Klatin1C4String,
    Klatin1C5String,
    Klatin1C6String,
    Klatin1C7String,
    Klatin1C8String,
    Klatin1C9String,
    Klatin1CaString,
    Klatin1CbString,
    Klatin1CcString,
    Klatin1CdString,
    Klatin1CeString,
    Klatin1CfString,
    Klatin1D0String,
    Klatin1D1String,
    Klatin1D2String,
    Klatin1D3String,
    Klatin1D4String,
    Klatin1D5String,
    Klatin1D6String,
    Klatin1D7String,
    Klatin1D8String,
    Klatin1D9String,
    Klatin1DaString,
    Klatin1DbString,
    Klatin1DcString,
    Klatin1DdString,
    Klatin1DeString,
    Klatin1DfString,
    Klatin1E0String,
    Klatin1E1String,
    Klatin1E2String,
    Klatin1E3String,
    Klatin1E4String,
    Klatin1E5String,
    Klatin1E6String,
    Klatin1E7String,
    Klatin1E8String,
    Klatin1E9String,
    Klatin1EaString,
    Klatin1EbString,
    Klatin1EcString,
    Klatin1EdString,
    Klatin1EeString,
    Klatin1EfString,
    Klatin1F0String,
    Klatin1F1String,
    Klatin1F2String,
    Klatin1F3String,
    Klatin1F4String,
    Klatin1F5String,
    Klatin1F6String,
    Klatin1F7String,
    Klatin1F8String,
    Klatin1F9String,
    Klatin1FaString,
    Klatin1FbString,
    Klatin1FcString,
    Klatin1FdString,
    Klatin1FeString,
    Klatin1FfString,
    KaddString,
    AggregateError_string,
    KalphabetString,
    KalwaysString,
    KanonymousString,
    KapplyString,
    Arguments_string,
    KargumentsString,
    KargumentsToString,
    Array_string,
    KarrayToString,
    ArrayBuffer_string,
    ArrayIterator_string,
    KasString,
    KassertString,
    KasyncString,
    KautoString,
    BigInt64Array_string,
    BigInt_string,
    KbigintString,
    BigUint64Array_string,
    KbindString,
    KblankString,
    Boolean_string,
    KbooleanString,
    KbooleanToString,
    KboundString,
    KbufferString,
    KbyteLengthString,
    KbyteOffsetString,
    KcalendarString,
    KcalendarIdString,
    KcalendarNameString,
    KcalleeString,
    KcallerString,
    KcauseString,
    KcharacterString,
    KcodeString,
    KcolumnString,
    CompileError_string,
    KcomputedString,
    KconjunctionString,
    KconsoleString,
    KconstrainString,
    KconstructString,
    KcurrentString,
    Date_string,
    KdateToString,
    KdateAddString,
    KdateFromFieldsString,
    KdateUntilString,
    KdayString,
    KdayOfWeekString,
    KdayOfYearString,
    KdaysString,
    KdaysInMonthString,
    KdaysInWeekString,
    KdaysInYearString,
    KdefaultString,
    KdeferString,
    Deferred_Module_string,
    KdefinePropertyString,
    KdeletePropertyString,
    KdetachedString,
    KdirectionString,
    KdisambiguationString,
    KdisjunctionString,
    KdisposedString,
    KdoneString,
    KdotBrandString,
    KdotCatchString,
    KdotDefaultString,
    KdotForString,
    KdotGeneratorObjectString,
    KdotHomeObjectString,
    KdotNewTargetString,
    KdotReplResultString,
    KdotResultString,
    KdotStaticHomeObjectString,
    KdotSwitchTagString,
    KdotThisFunctionString,
    KdotAllString,
    KelementString,
    KepochMillisecondsString,
    KepochNanosecondsString,
    KeraString,
    KeraYearString,
    Error_string,
    KerrorString,
    KerrorToString,
    KerrorsString,
    KevalString,
    EvalError_string,
    KexceptionString,
    KexecString,
    KfalseString,
    KfieldsString,
    FinalizationRegistry_string,
    KflagsString,
    Float16Array_string,
    Float32Array_string,
    Float64Array_string,
    KfractionalSecondDigitsString,
    KfromString,
    KfunctionNativeCodeString,
    Function_prototype_apply_string,
    Function_prototype_call_string,
    Function_string,
    KfunctionString,
    KfunctionToString,
    Generator_string,
    KgetSpaceString,
    KgetString,
    KgetOffsetNanosecondsForString,
    KgetOwnPropertyDescriptorString,
    KgetPossibleInstantsForString,
    KgetPrototypeOfString,
    KgetTimeZoneTransitionString,
    KglobalString,
    KglobalThisString,
    KgroupsString,
    KgrowableString,
    KhasString,
    KhasIndicesString,
    KhourString,
    KhoursString,
    KhoursInDayString,
    KidString,
    KignoreCaseString,
    KillegalAccessString,
    KillegalArgumentString,
    KimmutableString,
    KindexString,
    KindicesString,
    Infinity_string,
    KinfinityString,
    KinLeapYearString,
    KinputString,
    KinstanceMembersInitializerString,
    Int16Array_string,
    Int32Array_string,
    Int8Array_string,
    KisExtensibleString,
    Kiso8601String,
    KisoDayString,
    KisoHourString,
    KisoMicrosecondString,
    KisoMillisecondString,
    KisoMinuteString,
    KisoMonthString,
    KisoNanosecondString,
    KisoSecondString,
    KisoYearString,
    Iterator_string,
    KjsMemoryEstimateString,
    KjsMemoryRangeString,
    KkeysString,
    KlargestUnitString,
    KlastChunkHandlingString,
    KlastIndexString,
    KletString,
    KlineString,
    KlinearString,
    LinkError_string,
    KlongString,
    Map_string,
    MapIterator_string,
    KmaxByteLengthString,
    KmediumString,
    KmergeFieldsString,
    KmessageString,
    KmetaString,
    KmicrosecondString,
    KmicrosecondsString,
    KmillisecondString,
    KmillisecondsString,
    KminusInfinityString,
    KminuteString,
    KminutesString,
    Module_string,
    KmonthString,
    KmonthCodeString,
    KmonthDayFromFieldsString,
    KmonthsString,
    KmonthsInYearString,
    KmultilineString,
    NaN_string,
    KnanosecondString,
    KnanosecondsString,
    KnarrowString,
    KnativeString,
    NFC_string,
    NFD_string,
    NFKC_string,
    NFKD_string,
    KnotEqualString,
    KnullString,
    KnullToString,
    Number_string,
    KnumberString,
    KnumberToString,
    Object_prototype_string,
    Object_string,
    KobjectString,
    KobjectToString,
    KoffsetString,
    KoffsetNanosecondsString,
    KokString,
    KotherString,
    KoverflowString,
    KownKeysString,
    KpercentString,
    KplainDateString,
    KplainTimeString,
    KpositionString,
    KpreventExtensionsString,
    KprivateConstructorString,
    Promise_string,
    KpromiseString,
    KprotoString,
    KproxyString,
    Proxy_string,
    KqueryColonString,
    RangeError_string,
    KrawJsonString,
    KrawString,
    KreadString,
    ReferenceError_string,
    ReflectGet_string,
    ReflectHas_string,
    RegExp_string,
    KregexpToString,
    KrejectString,
    KrelativeToString,
    KresizableString,
    ResizableArrayBuffer_string,
    KreturnString,
    KrevokeString,
    KroundingIncrementString,
    KroundingModeString,
    RuntimeError_string,
    Script_string,
    KscriptString,
    KsecondString,
    KsecondsString,
    KsentenceString,
    KsetSpaceString,
    Set_string,
    KsetString,
    SetIterator_string,
    KsetPrototypeOfString,
    ShadowRealm_string,
    SharedArrayBuffer_string,
    KshortString,
    KsignString,
    KsizeString,
    KsmallestUnitString,
    KsourceString,
    KsourceTextString,
    KstackString,
    KstackTraceLimitString,
    KstaticInitializerString,
    KstickyString,
    String_string,
    KstringString,
    KstringToString,
    KsuppressedString,
    SuppressedError_string,
    SuspendError_string,
    Symbol_iterator_string,
    Symbol_match_all_string,
    Symbol_replace_string,
    KsymbolSpeciesString,
    Symbol_species_string,
    Symbol_split_string,
    Symbol_string,
    KsymbolString,
    SyntaxError_string,
    KtargetString,
    KthisString,
    KthrowString,
    KtimedOutString,
    KtimeZoneString,
    KtimeZoneIdString,
    KtimeZoneNameString,
    KtoJSONString,
    KtoStringString,
    KtotalString,
    KtrueString,
    TypedArrayLength_string,
    TypeError_string,
    Uint16Array_string,
    Uint32Array_string,
    Uint8Array_string,
    Uint8ClampedArray_string,
    KundefinedString,
    KundefinedToString,
    KunicodeString,
    KunicodeSetsString,
    KunitString,
    URIError_string,
    UTC_string,
    WeakMap_string,
    WeakRef_string,
    WeakSet_string,
    WebAssemblyException_string,
    WebAssemblyModule_string,
    KweekString,
    KweekOfYearString,
    KweeksString,
    KwithString,
    KwordString,
    KwrittenString,
    KyearString,
    KyearMonthFromFieldsString,
    KyearOfWeekString,
    KyearsString,
    KnotMappedSymbol,
    KuninitializedSymbol,
    KmegamorphicSymbol,
    KelementsTransitionSymbol,
    KmegaDomSymbol,
    KarrayBufferWasmMemorySymbol,
    KcallSiteInfoSymbol,
    KclassFieldsSymbol,
    KclassPositionsSymbol,
    KdetachedSymbol,
    KerrorEndPosSymbol,
    KerrorMessageSymbol,
    KerrorScriptSymbol,
    KerrorStackSymbol,
    KerrorStartPosSymbol,
    KfrozenSymbol,
    KinterpreterTrampolineSymbol,
    KnativeContextIndexSymbol,
    KnonextensibleSymbol,
    KpromiseDebugMessageSymbol,
    KpromiseForwardingHandlerSymbol,
    KpromiseHandledBySymbol,
    KpromiseAwaitedBySymbol,
    KregexpResultRegexpInputSymbol,
    KregexpResultRegexpLastIndexSymbol,
    KsealedSymbol,
    KtemplateLiteralFunctionLiteralIdSymbol,
    KtemplateLiteralSlotIdSymbol,
    KwasmCrossInstanceCallSymbol,
    KwasmExceptionTagSymbol,
    KwasmExceptionValuesSymbol,
    KwasmUncatchableSymbol,
    KwasmDebugProxyCacheSymbol,
    KwasmDebugProxyNamesSymbol,
    KasyncIteratorSymbol,
    KintlFallbackSymbol,
    KmatchSymbol,
    KsearchSymbol,
    KunscopablesSymbol,
    KdisposeSymbol,
    KasyncDisposeSymbol,
    KhasInstanceSymbol,
    KtoStringTagSymbol,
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
    KconstructorString,
    KnextString,
    KresolveString,
    KthenString,
    KvalueOfString,
    KiteratorSymbol,
    KmatchAllSymbol,
    KreplaceSymbol,
    KspeciesSymbol,
    KsplitSymbol,
    KtoPrimitiveSymbol,
    KisConcatSpreadableSymbol,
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
    ArgumentsIteratorAccessor,
    ArrayLengthAccessor,
    BoundFunctionLengthAccessor,
    BoundFunctionNameAccessor,
    FunctionNameAccessor,
    FunctionLengthAccessor,
    FunctionPrototypeAccessor,
    ModuleNamespaceEntryAccessor,
    StringLengthAccessor,
    ValueUnavailableAccessor,
    WrappedFunctionLengthAccessor,
    WrappedFunctionNameAccessor,
    InstantiateLazyClosureAccessor,
    EmptyScript,
    NoElementsProtector,
    MegaDOMProtector,
    NoProfilingProtector,
    NoUndetectableObjectsProtector,
    IsConcatSpreadableProtector,
    ArraySpeciesProtector,
    TypedArraySpeciesProtector,
    NoDateTimeConfigurationChangeProtector,
    PromiseSpeciesProtector,
    RegExpSpeciesProtector,
    StringLengthProtector,
    ArrayIteratorProtector,
    ArrayBufferDetachingProtector,
    ArrayBufferMutableProtector,
    PromiseHookProtector,
    PromiseResolveProtector,
    MapIteratorProtector,
    PromiseThenProtector,
    SetIteratorProtector,
    StringIteratorProtector,
    StringWrapperToPrimitiveProtector,
    NumberStringNotRegexpLikeProtector,
    StringSplitCache,
    RegExpMultipleCache,
    RegExpMatchGlobalAtomCache,
    BuiltinsConstantsTable,
    SourceTextModuleExecuteAsyncModuleFulfilledSFI,
    SourceTextModuleExecuteAsyncModuleRejectedSFI,
    AsyncDisposableStackOnFulfilledSharedFun,
    AsyncDisposableStackOnRejectedSharedFun,
    AsyncDisposeFromSyncDisposeSharedFun,
    ProxyRevokeSharedFun,
    AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
    AsyncFunctionAwaitRejectClosureSharedFun,
    AsyncFunctionAwaitResolveClosureSharedFun,
    AsyncGeneratorAwaitRejectClosureSharedFun,
    AsyncGeneratorAwaitResolveClosureSharedFun,
    AsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
    AsyncGeneratorReturnClosedResolveClosureSharedFun,
    AsyncGeneratorReturnClosedRejectClosureSharedFun,
    AsyncGeneratorReturnResolveClosureSharedFun,
    AsyncIteratorValueUnwrapSharedFun,
    ArrayFromAsyncArrayLikeOnFulfilledSharedFun,
    ArrayFromAsyncArrayLikeOnRejectedSharedFun,
    ArrayFromAsyncIterableOnFulfilledSharedFun,
    ArrayFromAsyncIterableOnRejectedSharedFun,
    PromiseCapabilityDefaultResolveSharedFun,
    PromiseCapabilityDefaultRejectSharedFun,
    PromiseGetCapabilitiesExecutorSharedFun,
    PromiseAllSettledResolveElementClosureSharedFun,
    PromiseAllSettledRejectElementClosureSharedFun,
    PromiseAllResolveElementClosureSharedFun,
    PromiseAnyRejectElementClosureSharedFun,
    PromiseThrowerFinallySharedFun,
    PromiseValueThunkFinallySharedFun,
    PromiseThenFinallySharedFun,
    PromiseCatchFinallySharedFun,
    ShadowRealmImportValueFulfilledSharedFun,
    AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun,
    EmptyTrustedByteArray,
    EmptyTrustedFixedArray,
    EmptyTrustedWeakFixedArray,
    EmptyProtectedFixedArray,
    EmptyProtectedWeakFixedArray,
    EmptyWasmDispatchTable,
    SmiStringCache,
    DoubleStringCache,
    RegExpSplitCache,
    CachedBigIntDivisor,
    NextCachedBigIntDivisor,
    PublicSymbolTable,
    ApiSymbolTable,
    ApiPrivateSymbolTable,
    ScriptList,
    MaterializedObjects,
    DetachedContexts,
    FeedbackVectorsForProfilingTools,
    SerializedObjects,
    SerializedGlobalProxySizes,
    MessageListeners,
    CurrentMicrotask,
    WeakRefsKeepDuringJob,
    FunctionsMarkedForManualOptimization,
    FunctionsMarkedForDisabledEagerInlining,
    BasicBlockProfilingData,
    SharedWasmMemories,
    DebugLocalsBlockListCache,
    JSToWasmWrappers,
    WasmCanonicalRtts,
    WasmSharedCanonicalRtts,
    ErrorStackGetterSharedFun,
    ErrorStackSetterSharedFun,
    LastScriptId,
    LastDebuggingId,
    LastStackTraceId,
    NextTemplateSerialNumber,
    ConstructStubCreateDeoptPCOffset,
    ConstructStubInvokeDeoptPCOffset,
    DeoptPCOffsetAfterAdaptShadowStack,
    InterpreterEntryReturnPCOffset,
    RootListLength,
}

impl RootIndex {
    /// Helper aliases for inclusive regions of root indices.
    pub const FIRST_ROOT: Self = Self::UndefinedValue;

    pub const LAST_ROOT: Self = Self::InterpreterEntryReturnPCOffset;

    pub const READ_ONLY_ROOTS_COUNT: Self = Self::ArgumentsIteratorAccessor;

    pub const IMMORTAL_IMMOVABLE_ROOTS_COUNT: Self = Self::SmiStringCache;

    pub const FIRST_READ_ONLY_ROOT: Self = Self::UndefinedValue;

    pub const LAST_READ_ONLY_ROOT: Self = Self::CppGCManagedBaseMap;

    pub const FIRST_HEAP_NUMBER_ROOT: Self = Self::NanValue;

    pub const LAST_HEAP_NUMBER_ROOT: Self = Self::SmiMaxValuePlusOne;

    /// Keep this in sync with the first map allocated by
    /// Heap::create_late_read_only_js_receiver_maps.
    pub const FIRST_JS_RECEIVER_MAP_ROOT: Self = Self::JSMessageObjectMap;

    pub const SINGLE_CHARACTER_STRING_ROOTS_COUNT: Self = Self::Kh23String;

    pub const FIRST_SINGLE_CHARACTER_STRING: Self = Self::KasciiNulString;

    pub const LAST_SINGLE_CHARACTER_STRING: Self = Self::Klatin1FfString;

    /// Use for fast protector update checks
    pub const FIRST_NAME_FOR_PROTECTOR: Self = Self::KconstructorString;

    pub const NAME_FOR_PROTECTOR_COUNT: Self = Self::FixedDoubleArrayMap;

    pub const LAST_NAME_FOR_PROTECTOR: Self = Self::KisConcatSpreadableSymbol;

    pub const TRUSTED_OBJECT_MAP_ROOTS_COUNT: Self = Self::EmptyFixedArray;

    pub const FIRST_TRUSTED_OBJECT_MAP: Self = Self::AtomRegExpDataMap;

    pub const LAST_TRUSTED_OBJECT_MAP: Self = Self::UncompiledDataWithPreparseDataAndJobMap;

    pub const SERIALIZABLE_TRUSTED_OBJECT_MAP_ROOTS_COUNT: Self = Self::KnameString;

    pub const FIRST_SERIALIZABLE_TRUSTED_OBJECT_MAP: Self = Self::BytecodeArrayMap;

    pub const LAST_SERIALIZABLE_TRUSTED_OBJECT_MAP: Self = Self::UncompiledDataWithPreparseDataAndJobMap;

    /// The strong roots visited by the garbage collector (not including read-only
    /// roots).
    pub const MUTABLE_ROOTS_COUNT: Self = Self::ProtectedFixedArrayMap;

    pub const FIRST_STRONG_ROOT: Self = Self::ArgumentsIteratorAccessor;

    pub const LAST_STRONG_ROOT: Self = Self::ErrorStackSetterSharedFun;

    /// All of the strong roots plus the read-only roots.
    pub const FIRST_STRONG_OR_READ_ONLY_ROOT: Self = Self::UndefinedValue;

    pub const LAST_STRONG_OR_READ_ONLY_ROOT: Self = Self::ErrorStackSetterSharedFun;

    /// All immortal immovable roots including read only ones.
    pub const FIRST_IMMORTAL_IMMOVABLE_ROOT: Self = Self::UndefinedValue;

    pub const LAST_IMMORTAL_IMMOVABLE_ROOT: Self = Self::EmptyWasmDispatchTable;

    pub const FIRST_SMI_ROOT: Self = Self::LastScriptId;

    pub const LAST_SMI_ROOT: Self = Self::InterpreterEntryReturnPCOffset;

    pub const FIRST_BUILTIN_WITH_SFI_ROOT: Self = Self::ProxyRevokeSharedFun;

    pub const LAST_BUILTIN_WITH_SFI_ROOT: Self = Self::AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun;
}

impl RootIndex {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u16) -> Self {
        if number > Self::RootListLength as u16 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

// clang-format on
const _: () = assert!(RootIndex::FIRST_SINGLE_CHARACTER_STRING as u16 == RootIndex::KasciiNulString as u16);

const _: () = assert!(RootIndex::LAST_SINGLE_CHARACTER_STRING as u16 == RootIndex::Klatin1FfString as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KconstructorString as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KisConcatSpreadableSymbol as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KiteratorSymbol as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KmatchAllSymbol as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KnextString as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KreplaceSymbol as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KresolveString as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KspeciesSymbol as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KsplitSymbol as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KthenString as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KtoPrimitiveSymbol as u16);

const _: () = assert!(RootIndex::FIRST_NAME_FOR_PROTECTOR as u16 <= RootIndex::KvalueOfString as u16);

const _: () = assert!(RootIndex::KconstructorString as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KisConcatSpreadableSymbol as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KiteratorSymbol as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KmatchAllSymbol as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KnextString as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KreplaceSymbol as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KresolveString as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KspeciesSymbol as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KsplitSymbol as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KthenString as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KtoPrimitiveSymbol as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::KvalueOfString as u16 <= RootIndex::LAST_NAME_FOR_PROTECTOR as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::AtomRegExpDataMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::BytecodeArrayMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::CodeMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::DebugInfoMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::AtomRegExpDataMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::BytecodeArrayMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::CodeMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::DebugInfoMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::InstructionStreamMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::InterpreterDataMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::IrRegExpDataMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::ProtectedFixedArrayMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::ProtectedWeakFixedArrayMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::RegExpDataMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::SharedFunctionInfoWrapperMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::TrustedByteArrayMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::TrustedFixedArrayMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::TrustedForeignMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::TrustedWeakFixedArrayMap as u16);

const _: () =
    assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::UncompiledDataWithPreparseDataAndJobMap as u16);

const _: () =
    assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::UncompiledDataWithPreparseDataMap as u16);

const _: () =
    assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::UncompiledDataWithoutPreparseDataMap as u16);

const _: () = assert!(
    RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::UncompiledDataWithoutPreparseDataWithJobMap as u16
);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::WasmCapiFunctionDataMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::WasmDispatchTableForImportsMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::WasmDispatchTableMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::WasmExportedFunctionDataMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::WasmImportDataMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::WasmInternalFunctionMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::WasmSuspenderObjectMap as u16);

const _: () = assert!(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u16 <= RootIndex::WasmTrustedInstanceDataMap as u16);

const _: () = assert!(RootIndex::InstructionStreamMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::InterpreterDataMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::IrRegExpDataMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::ProtectedFixedArrayMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::ProtectedWeakFixedArrayMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::RegExpDataMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::SharedFunctionInfoWrapperMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::TrustedByteArrayMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::TrustedFixedArrayMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::TrustedForeignMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::TrustedWeakFixedArrayMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () =
    assert!(RootIndex::UncompiledDataWithPreparseDataAndJobMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::UncompiledDataWithPreparseDataMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () =
    assert!(RootIndex::UncompiledDataWithoutPreparseDataMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () =
    assert!(RootIndex::UncompiledDataWithoutPreparseDataWithJobMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::WasmCapiFunctionDataMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::WasmDispatchTableForImportsMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::WasmDispatchTableMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::WasmExportedFunctionDataMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::WasmImportDataMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::WasmInternalFunctionMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::WasmSuspenderObjectMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::WasmTrustedInstanceDataMap as u16 <= RootIndex::LAST_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(
    RootIndex::FIRST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16 <= RootIndex::LAST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16
);

const _: () = assert!(RootIndex::BytecodeArrayMap as u16 <= RootIndex::LAST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::FIRST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16 <= RootIndex::BytecodeArrayMap as u16);

const _: () = assert!(RootIndex::FIRST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16 <= RootIndex::TrustedByteArrayMap as u16);

const _: () =
    assert!(RootIndex::FIRST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16 <= RootIndex::TrustedFixedArrayMap as u16);

const _: () = assert!(
    RootIndex::FIRST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16
        <= RootIndex::UncompiledDataWithPreparseDataAndJobMap as u16
);

const _: () = assert!(
    RootIndex::FIRST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16 <= RootIndex::UncompiledDataWithPreparseDataMap as u16
);

const _: () = assert!(
    RootIndex::FIRST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16 <= RootIndex::UncompiledDataWithoutPreparseDataMap as u16
);

const _: () = assert!(
    RootIndex::FIRST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16
        <= RootIndex::UncompiledDataWithoutPreparseDataWithJobMap as u16
);

const _: () = assert!(RootIndex::TrustedByteArrayMap as u16 <= RootIndex::LAST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(RootIndex::TrustedFixedArrayMap as u16 <= RootIndex::LAST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16);

const _: () = assert!(
    RootIndex::UncompiledDataWithPreparseDataAndJobMap as u16 <= RootIndex::LAST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16
);

const _: () = assert!(
    RootIndex::UncompiledDataWithPreparseDataMap as u16 <= RootIndex::LAST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16
);

const _: () = assert!(
    RootIndex::UncompiledDataWithoutPreparseDataMap as u16 <= RootIndex::LAST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16
);

const _: () = assert!(
    RootIndex::UncompiledDataWithoutPreparseDataWithJobMap as u16
        <= RootIndex::LAST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u16
);

/// Represents a storage of V8 heap roots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTable {
    pub roots: [usize; RootsTable::ENTRIES_COUNT],
}

impl RootsTable {
    pub const ENTRIES_COUNT: usize = RootIndex::RootListLength as usize;

    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).roots = [0; Self::ENTRIES_COUNT]; }

    #[inline]
    pub unsafe fn index(this: *const Self, root_index: RootIndex) -> *const usize {
        let index = root_index as usize;
        (&raw const (*this).roots as *const usize).add(index)
    }

    #[inline]
    pub unsafe fn slot(this: *mut Self, root_index: RootIndex) -> FullObjectSlot {
        let index = root_index as usize;
        FullObjectSlot::with_ptr_ptr((&raw mut (*this).roots as *mut usize).add(index))
    }

    #[inline]
    pub unsafe fn name(root_index: RootIndex) -> *const i8 {
        let index = root_index as usize;
        *(ROOT_NAMES.p() as *mut *const i8).add(index)
    }

    #[inline]
    pub unsafe fn offset_of(root_index: RootIndex) -> i32 { root_index as i32 * SYSTEM_POINTER_SIZE }

    /// Immortal immovable root objects are allocated in OLD space and GC never
    /// moves them and the root table entries are guaranteed to not be modified
    /// after initialization. Note, however, that contents of those root objects
    /// that are allocated in writable space can still be modified after
    /// initialization.
    /// Generated code can treat direct references to these roots as constants.
    #[inline]
    pub unsafe fn is_immortal_immovable(root_index: RootIndex) -> bool {
        const { assert!(RootIndex::FIRST_IMMORTAL_IMMOVABLE_ROOT as i32 == 0) };
        root_index as u32 <= RootIndex::LAST_IMMORTAL_IMMOVABLE_ROOT as u32
    }

    #[inline]
    pub unsafe fn is_read_only(root_index: RootIndex) -> bool {
        const { assert!(RootIndex::FIRST_READ_ONLY_ROOT as i32 == 0) };
        root_index as u32 <= RootIndex::LAST_READ_ONLY_ROOT as u32
    }

    #[inline]
    pub unsafe fn is_in_trusted_object_map_list(root_index: RootIndex) -> bool {
        (root_index as u32).wrapping_sub(RootIndex::FIRST_TRUSTED_OBJECT_MAP as u32)
            < RootIndex::TRUSTED_OBJECT_MAP_ROOTS_COUNT as u32
    }

    #[inline]
    pub unsafe fn is_in_serializable_trusted_object_map_list(root_index: RootIndex) -> bool {
        (root_index as u32).wrapping_sub(RootIndex::FIRST_SERIALIZABLE_TRUSTED_OBJECT_MAP as u32)
            < RootIndex::SERIALIZABLE_TRUSTED_OBJECT_MAP_ROOTS_COUNT as u32
    }

    #[inline]
    pub unsafe fn single_character_string_index(c: i32) -> RootIndex {
        const { assert!(RootIndex::FIRST_READ_ONLY_ROOT as i32 == 0) };
        RootIndex::from_raw((RootIndex::FIRST_SINGLE_CHARACTER_STRING as u32).wrapping_add(c as u32) as u16)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[RootIndex::FIRST_ROOT as usize])
    }

    /// The read-only, strong and Smi roots as defined by these accessors are all
    /// disjoint.
    #[inline]
    pub unsafe fn read_only_roots_begin(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[RootIndex::FIRST_READ_ONLY_ROOT as usize])
    }

    #[inline]
    pub unsafe fn strong_roots_begin(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[RootIndex::FIRST_STRONG_ROOT as usize])
    }

    #[inline]
    pub unsafe fn strong_roots_end(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[RootIndex::LAST_STRONG_ROOT as usize + 1])
    }

    #[inline]
    pub unsafe fn smi_roots_begin(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[RootIndex::FIRST_SMI_ROOT as usize])
    }

    #[inline]
    pub unsafe fn smi_roots_end(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(
            (&raw const (*this).roots as *const usize).add(RootIndex::LAST_SMI_ROOT as usize + 1),
        )
    }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, root_index: RootIndex) -> *mut usize {
        let index = root_index as usize;
        (&raw mut (*this).roots as *mut usize).add(index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyRoots {
    pub read_only_roots: *mut usize,
}

impl ReadOnlyRoots {
    pub const ENTRIES_COUNT: usize = RootIndex::READ_ONLY_ROOTS_COUNT as usize;

    #[inline(always)]
    pub unsafe fn new(ro_roots: *mut usize) -> Self { Self { read_only_roots: ro_roots } }
}

/// Subclass for RORoots loaded specifically early in the snapshot
/// deserializtion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyReadOnlyRoots {
    pub base: ReadOnlyRoots,
}

impl EarlyReadOnlyRoots {
    #[inline]
    pub unsafe fn new(roots: ReadOnlyRoots) -> Self { Self { base: roots } }
}

// Include the non-inl header before the rest of the headers.

#[inline(always)]
pub unsafe fn lt(lhs: RootIndex, rhs: RootIndex) -> bool { (lhs as i32) < rhs as i32 }

rt::forward!(RootIndex as LtWithA: lt(lhs: Self, rhs: Self) -> bool = lt);

#[inline(always)]
pub unsafe fn inc(index: *mut RootIndex) -> RootIndex {
    *index = RootIndex::from_raw((*index as i32 + 1) as u16);
    *index
}

impl RootsTable {
    #[inline]
    pub unsafe fn is_root_handle_location(
        this: *const Self,
        handle_location: *mut usize,
        index: *mut RootIndex,
    ) -> bool {
        let location = FullObjectSlot::with_ptr_ptr(handle_location);
        let first_root = FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[0]);
        let last_root =
            FullObjectSlot::with_ptr_ptr((&raw const (*this).roots as *const usize).add(Self::ENTRIES_COUNT));
        if location.base.ge(last_root.base) {
            return false;
        }
        if location.base.lt(first_root.base) {
            return false;
        }
        *index = RootIndex::from_raw(location.base.sub::<{ SLOT_DATA_SIZE_USIZE }>(first_root.base) as u16);
        true
    }

    pub unsafe fn is_root_handle(this: *const Self, handle: Handle<HeapObject>, index: *mut RootIndex) -> bool {
        // This can't use handle.location() because it is called from places
        // where handle dereferencing is disallowed. Comparing the handle's
        // location against the root handle list is safe though.
        let handle_location = handle.base.address() as *mut usize;
        Self::is_root_handle_location(this, handle_location, index)
    }

    #[inline(always)]
    pub unsafe fn a_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::A_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn aggregate_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::AggregateError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn arguments_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Arguments_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn array_buffer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ArrayBuffer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn array_iterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ArrayIterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn b_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::B_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bigint64_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::BigInt64Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bigint_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::BigInt_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn big_uint64_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::BigUint64Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn boolean_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Boolean_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn c_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::C_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn compile_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::CompileError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn d_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::D_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Date_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn deferred_module_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Deferred_Module_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn e_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::E_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Error_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn eval_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::EvalError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn f_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::F_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn finalization_registry_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::FinalizationRegistry_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn float16_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Float16Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn float32_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Float32Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn float64_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Float64Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_prototype_apply_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Function_prototype_apply_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_prototype_call_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Function_prototype_call_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Function_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn g_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::G_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn generator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Generator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::H_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn i_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::I_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn infinity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Infinity_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn int16_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Int16Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn int32_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Int32Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn int8_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Int8Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn invalid_date_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Invalid_Date_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Iterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn j_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::J_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn k_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::K_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn l_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::L_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn link_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::LinkError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn m_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::M_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn map_iterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::MapIterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn map_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Map_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn module_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Module_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nfc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::NFC_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nfd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::NFD_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nfkc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::NFKC_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nfkd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::NFKD_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn n_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::N_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nan_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::NaN_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn number_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Number_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn o_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::O_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn object_prototype_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Object_prototype_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Object_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn p_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::P_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Promise_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn proxy_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Proxy_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn q_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Q_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn r_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::R_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn range_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::RangeError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn reference_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ReferenceError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn reflect_get_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ReflectGet_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn reflect_has_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ReflectHas_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::RegExp_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn resizable_array_buffer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ResizableArrayBuffer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn runtime_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::RuntimeError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn s_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::S_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn script_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Script_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn segment_iterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::SegmentIterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn segments_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Segments_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn set_iterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::SetIterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn set_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Set_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shadow_realm_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ShadowRealm_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_array_buffer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::SharedArrayBuffer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn string_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::String_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn suppressed_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::SuppressedError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn suspend_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::SuspendError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn symbol_iterator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Symbol_iterator_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn symbol_match_all_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Symbol_match_all_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn symbol_replace_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Symbol_replace_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn symbol_species_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Symbol_species_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn symbol_split_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Symbol_split_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn symbol_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Symbol_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn syntax_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::SyntaxError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn t_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::T_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn type_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::TypeError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn typed_array_length_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::TypedArrayLength_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uri_error_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::URIError_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn utc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::UTC_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn u_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::U_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uint16_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Uint16Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uint32_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Uint32Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uint8_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Uint8Array_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uint8_clamped_array_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Uint8ClampedArray_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn v_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::V_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn w_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::W_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weak_map_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::WeakMap_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weak_ref_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::WeakRef_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weak_set_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::WeakSet_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn web_assembly_exception_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::WebAssemblyException_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn web_assembly_module_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::WebAssemblyModule_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn x_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::X_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn y_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Y_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn z_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Z_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn a_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KaString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn access_check_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::AccessCheckInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn accessor_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::AccessorInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn accessor_pair_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::AccessorPairMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn accounting_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KaccountingString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn add_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KaddString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn adopt_text_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KadoptTextString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn aliased_arguments_entry_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::AliasedArgumentsEntryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn allocation_site_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::AllocationSiteMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn alphabet_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KalphabetString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn always_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KalwaysString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ampersand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KampersandString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn anonymous_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KanonymousString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn apply_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KapplyString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn approximately_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KapproximatelySignString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn arguments_marker(this: *mut Self) -> Handle<ReadOnly<ArgumentsMarker>> {
        Handle::<ReadOnly<ArgumentsMarker>>::with_location(
            Self::handle_at(this, RootIndex::ArgumentsMarker).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn arguments_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KargumentsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn arguments_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KargumentsToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn array_boilerplate_description_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::ArrayBoilerplateDescriptionMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn array_buffer_wasm_memory_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KarrayBufferWasmMemorySymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn array_list_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ArrayListMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn array_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KarrayToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn as_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_ack_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiAckString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_bel_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiBelString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_bs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiBsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_can_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiCanString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_cr_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiCrString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiDc1String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiDc2String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiDc3String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiDc4String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_del_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiDelString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dle_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiDleString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_em_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiEmString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_enq_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiEnqString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_eot_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiEotString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_esc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiEscString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_etb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiEtbString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_etx_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiEtxString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_ff_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiFfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_fs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiFsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_gs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiGsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_ht_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiHtString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_lf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiLfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_nak_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiNakString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_nul_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiNulString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_rs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiRsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_si_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiSiString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_so_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiSoString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_soh_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiSohString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_stx_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiStxString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_sub_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiSubString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_syn_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiSynString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_us_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiUsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_vt_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasciiVtString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn assert_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KassertString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn asterisk_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasteriskString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn async_dispose_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KasyncDisposeSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn async_generator_request_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::AsyncGeneratorRequestMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn async_iterator_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KasyncIteratorSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn async_resume_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::AsyncResumeTaskMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn async_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KasyncString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn at_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KatSignString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn atom_regexp_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::AtomRegExpDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn auto_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KautoString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn b_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn backslash_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbackslashString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn backtick_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbacktickString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn base_name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbaseNameString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn basic_block_counters_marker(this: *mut Self) -> Handle<ReadOnly<BasicBlockCountersMarker>> {
        Handle::<ReadOnly<BasicBlockCountersMarker>>::with_location(
            Self::handle_at(this, RootIndex::BasicBlockCountersMarker).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bigint_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::BigIntMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn bigint_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbigintString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bind_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbindString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn blank_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KblankString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn boolean_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::BooleanMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn boolean_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbooleanString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn boolean_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbooleanToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bound__string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KboundString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn break_type_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbreakTypeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn break_point_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::BreakPointInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn break_point_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::BreakPointMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn buffer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbufferString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn byte_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ByteArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn byte_length_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbyteLengthString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn byte_offset_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KbyteOffsetString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bytecode_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::BytecodeArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn bytecode_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::BytecodeWrapperMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn c_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendar_id_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcalendarIdString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendar_name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcalendarNameString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendar_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcalendarString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendars_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcalendarsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn call_site_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CallSiteInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn call_site_info_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KcallSiteInfoSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn callable_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CallableTaskMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn callback_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CallbackTaskMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn callee_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcalleeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn caller_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcallerString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cardinal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcardinalString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn caret_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcaretString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn case_first_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcaseFirstString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cause_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcauseString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ceil_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KceilString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn character_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcharacterString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn class_boilerplate_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ClassBoilerplateMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn class_fields_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KclassFieldsSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn class_positions_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ClassPositionsMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn class_positions_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KclassPositionsSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn close_brace_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcloseBraceString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn close_bracket_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcloseBracketString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn close_parenthesis_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcloseParenthesisString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn closure_feedback_cell_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::ClosureFeedbackCellArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn code_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CodeMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn code_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcodeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn code_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CodeWrapperMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn collation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcollationString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn collations_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcollationsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn colon_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcolonString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn column_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcolumnString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn comma_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcommaString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn compact_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcompactDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn compact_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcompactString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn compare_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcompareString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn computed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcomputedString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn configurable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KconfigurableString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn conjunction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KconjunctionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cons_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ConsOneByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn cons_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ConsTwoByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn console_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KconsoleString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn constrain_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KconstrainString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn construct_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KconstructString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn constructor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KconstructorString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn context_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ContextCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn coverage_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CoverageInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn cpp_gc_managed_base_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CppGCManagedBaseMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn cpp_heap_external_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CppHeapExternalMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn currency_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcurrencyDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn currency_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcurrencySignString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn currency_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcurrencyString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn current_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KcurrentString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn d_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_add_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdateAddString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_from_fields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdateFromFieldsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_style_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdateStyleString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_time_field_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdateTimeFieldString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_until_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdateUntilString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdateToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn day_of_week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdayOfWeekString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn day_of_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdayOfYearString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn day_period_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdayPeriodString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn day_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdaysDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_in_month_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdaysInMonthString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_in_week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdaysInWeekString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_in_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdaysInYearString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdaysString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn debug_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::DebugInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn debug_script_scope_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::DebugScriptScopeInfoMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn decimal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdecimalString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn default_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdefaultString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn defer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdeferString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn define_property_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdefinePropertyString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn delete_property_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdeletePropertyString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn descriptor_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::DescriptorArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn detached_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdetachedString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn detached_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KdetachedSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn dialect_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdialectString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dictionary_template_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::DictionaryTemplateInfoMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn digital_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdigitalString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn direction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdirectionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn disambiguation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdisambiguationString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn disjunction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdisjunctionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dispose_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KdisposeSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn disposed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdisposedString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dollar_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdollarString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn done_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdoneString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_all_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotAllString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_brand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotBrandString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_catch_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotCatchString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_default_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotDefaultString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_for_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotForString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_generator_object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotGeneratorObjectString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_home_object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotHomeObjectString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_new_target_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotNewTargetString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_repl_result_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotReplResultString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_result_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotResultString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_static_home_object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotStaticHomeObjectString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_switch_tag_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotSwitchTagString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_this_function_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdotThisFunctionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn double_quotes_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KdoubleQuotesString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn double_string_cache_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::DoubleStringCacheMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn e_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn eight_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KeightString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn element_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KelementString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn elements_transition_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KelementsTransitionSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn embedder_data_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::EmbedderDataArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_array_boilerplate_description(
        this: *mut Self,
    ) -> Handle<ReadOnly<ArrayBoilerplateDescription>> {
        Handle::<ReadOnly<ArrayBoilerplateDescription>>::with_location(
            Self::handle_at(this, RootIndex::EmptyArrayBoilerplateDescription).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_array_list(this: *mut Self) -> Handle<ReadOnly<ArrayList>> {
        Handle::<ReadOnly<ArrayList>>::with_location(Self::handle_at(this, RootIndex::EmptyArrayList).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_byte_array(this: *mut Self) -> Handle<ReadOnly<ByteArray>> {
        Handle::<ReadOnly<ByteArray>>::with_location(Self::handle_at(this, RootIndex::EmptyByteArray).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_closure_feedback_cell_array(this: *mut Self) -> Handle<ReadOnly<ClosureFeedbackCellArray>> {
        Handle::<ReadOnly<ClosureFeedbackCellArray>>::with_location(
            Self::handle_at(this, RootIndex::EmptyClosureFeedbackCellArray).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_descriptor_array(this: *mut Self) -> Handle<ReadOnly<DescriptorArray>> {
        Handle::<ReadOnly<DescriptorArray>>::with_location(
            Self::handle_at(this, RootIndex::EmptyDescriptorArray).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_enum_cache(this: *mut Self) -> Handle<ReadOnly<EnumCache>> {
        Handle::<ReadOnly<EnumCache>>::with_location(Self::handle_at(this, RootIndex::EmptyEnumCache).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_feedback_metadata(this: *mut Self) -> Handle<ReadOnly<FeedbackMetadata>> {
        Handle::<ReadOnly<FeedbackMetadata>>::with_location(
            Self::handle_at(this, RootIndex::EmptyFeedbackMetadata).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_fixed_array(this: *mut Self) -> Handle<ReadOnly<FixedArray>> {
        Handle::<ReadOnly<FixedArray>>::with_location(Self::handle_at(this, RootIndex::EmptyFixedArray).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_function_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::with_location(
            Self::handle_at(this, RootIndex::EmptyFunctionScopeInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_object_boilerplate_description(
        this: *mut Self,
    ) -> Handle<ReadOnly<ObjectBoilerplateDescription>> {
        Handle::<ReadOnly<ObjectBoilerplateDescription>>::with_location(
            Self::handle_at(this, RootIndex::EmptyObjectBoilerplateDescription).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_map(this: *mut Self) -> Handle<ReadOnly<OrderedHashMap>> {
        Handle::<ReadOnly<OrderedHashMap>>::with_location(
            Self::handle_at(this, RootIndex::EmptyOrderedHashMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_set(this: *mut Self) -> Handle<ReadOnly<OrderedHashSet>> {
        Handle::<ReadOnly<OrderedHashSet>>::with_location(
            Self::handle_at(this, RootIndex::EmptyOrderedHashSet).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_property_dictionary(this: *mut Self) -> Handle<ReadOnly<OrderedNameDictionary>> {
        Handle::<ReadOnly<OrderedNameDictionary>>::with_location(
            Self::handle_at(this, RootIndex::EmptyOrderedPropertyDictionary).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_property_array(this: *mut Self) -> Handle<ReadOnly<PropertyArray>> {
        Handle::<ReadOnly<PropertyArray>>::with_location(
            Self::handle_at(this, RootIndex::EmptyPropertyArray).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_property_dictionary(this: *mut Self) -> Handle<ReadOnly<NameDictionary>> {
        Handle::<ReadOnly<NameDictionary>>::with_location(
            Self::handle_at(this, RootIndex::EmptyPropertyDictionary).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::with_location(Self::handle_at(this, RootIndex::EmptyScopeInfo).base.location())
    }

    #[inline(always)]
    pub unsafe fn empty_slow_element_dictionary(this: *mut Self) -> Handle<ReadOnly<NumberDictionary>> {
        Handle::<ReadOnly<NumberDictionary>>::with_location(
            Self::handle_at(this, RootIndex::EmptySlowElementDictionary).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KemptyString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_swiss_property_dictionary(this: *mut Self) -> Handle<ReadOnly<SwissNameDictionary>> {
        Handle::<ReadOnly<SwissNameDictionary>>::with_location(
            Self::handle_at(this, RootIndex::EmptySwissPropertyDictionary).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_symbol_table(this: *mut Self) -> Handle<ReadOnly<RegisteredSymbolTable>> {
        Handle::<ReadOnly<RegisteredSymbolTable>>::with_location(
            Self::handle_at(this, RootIndex::EmptySymbolTable).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_weak_array_list(this: *mut Self) -> Handle<ReadOnly<WeakArrayList>> {
        Handle::<ReadOnly<WeakArrayList>>::with_location(
            Self::handle_at(this, RootIndex::EmptyWeakArrayList).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn empty_weak_fixed_array(this: *mut Self) -> Handle<ReadOnly<WeakFixedArray>> {
        Handle::<ReadOnly<WeakFixedArray>>::with_location(
            Self::handle_at(this, RootIndex::EmptyWeakFixedArray).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn end_range_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KendRangeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn engineering_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KengineeringString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn enum_cache_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::EnumCacheMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn enumerable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KenumerableString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ephemeron_hash_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::EphemeronHashTableMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn epoch_milliseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KepochMillisecondsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn epoch_nanoseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KepochNanosecondsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn equals_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KequalsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn era_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KeraYearString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn era_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KeraString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_end_pos_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KerrorEndPosSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn error_message_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KerrorMessageSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn error_script_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KerrorScriptSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn error_stack_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ErrorStackDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn error_stack_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KerrorStackSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn error_start_pos_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KerrorStartPosSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KerrorString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KerrorToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn errors_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KerrorsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn eval_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KevalString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn except_zero_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KexceptZeroString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exception(this: *mut Self) -> Handle<ReadOnly<ExceptionHole>> {
        Handle::<ReadOnly<ExceptionHole>>::with_location(Self::handle_at(this, RootIndex::Exception).base.location())
    }

    #[inline(always)]
    pub unsafe fn exception_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KexceptionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exclamation_mark_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KexclamationMarkString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exec_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KexecString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn expand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KexpandString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exponent_integer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KexponentIntegerString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exponent_minus_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KexponentMinusSignString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exponent_separator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KexponentSeparatorString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn external_internalized_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::ExternalInternalizedOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn external_internalized_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::ExternalInternalizedTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn external_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ExternalMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn external_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::ExternalOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn external_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::ExternalTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn f_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fallback_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfallbackString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn false_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfalseString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn false_value(this: *mut Self) -> Handle<ReadOnly<False>> {
        Handle::<ReadOnly<False>>::with_location(Self::handle_at(this, RootIndex::FalseValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn feedback_metadata_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::FeedbackMetadataArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn feedback_vector_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::FeedbackVectorMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn fields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfieldsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn first_day_of_week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfirstDayOfWeekString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn first_day_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfirstDayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn first_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfirstString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn five_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfiveString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::FixedArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn fixed_cow_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::FixedCOWArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn fixed_double_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::FixedDoubleArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn flags_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KflagsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn floor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfloorString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn for_in_enumerator_holder_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::ForInEnumeratorHolderMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn foreign_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ForeignMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn format_matcher_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KformatMatcherString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn format_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KformatString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn four_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfourString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fraction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfractionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fractional_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfractionalDigitsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fractional_second_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfractionalSecondDigitsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fractional_second_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfractionalSecondString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn free_space_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::FreeSpaceMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn from_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfromString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn frozen_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KfrozenSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn full_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfullString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_native_code_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfunctionNativeCodeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfunctionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_template_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::FunctionTemplateInfoMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_template_rare_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::FunctionTemplateRareDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KfunctionToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn g_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_offset_nanoseconds_for_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgetOffsetNanosecondsForString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_own_property_descriptor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgetOwnPropertyDescriptorString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_possible_instants_for_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgetPossibleInstantsForString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_prototype_of_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgetPrototypeOfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_time_zone_transition_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgetTimeZoneTransitionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_space_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgetSpaceString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgetString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn global_this_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KglobalThisString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn global_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::GlobalDictionaryMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn global_property_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::GlobalPropertyCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn global_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KglobalString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn global_this_binding_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::with_location(
            Self::handle_at(this, RootIndex::GlobalThisBindingScopeInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn granularity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgranularityString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn grapheme_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgraphemeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn greater_than_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgreaterThanString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn group_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgroupString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn groups_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgroupsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn growable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KgrowableString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h11_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Kh11String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h12_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Kh12String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h23_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Kh23String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h24_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Kh24String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn half_ceil_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhalfCeilString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn half_even_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhalfEvenString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn half_expand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhalfExpandString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn half_floor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhalfFloorString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn half_trunc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhalfTruncString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn has_indices_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhasIndicesString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn has_instance_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KhasInstanceSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn has_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhasString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_seed(this: *mut Self) -> Handle<ReadOnly<HashSeedWrapper>> {
        Handle::<ReadOnly<HashSeedWrapper>>::with_location(Self::handle_at(this, RootIndex::HashSeed).base.location())
    }

    #[inline(always)]
    pub unsafe fn hash_seed_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::HashSeedWrapperMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn hash_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhashString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_table_hole_value(this: *mut Self) -> Handle<ReadOnly<HashTableHole>> {
        Handle::<ReadOnly<HashTableHole>>::with_location(
            Self::handle_at(this, RootIndex::HashTableHoleValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::HashTableMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn heap_number_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::HeapNumberMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn hole_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::HoleMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn hole_nan_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(Self::handle_at(this, RootIndex::HoleNanValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn hour12_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Khour12String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hour_cycle_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhourCycleString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hour_cycles_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhourCyclesString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hour_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhourString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hours_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhoursDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hours_in_day_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhoursInDayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hours_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KhoursString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn i_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KiString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn id_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KidString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ideo_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KideoString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ignore_case_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KignoreCaseString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ignore_punctuation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KignorePunctuationString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn illegal_access_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KillegalAccessString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn illegal_argument_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KillegalArgumentString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn immutable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KimmutableString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn in_leap_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KinLeapYearString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn index_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KindexString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn indices_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KindicesString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn infinity_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KinfinityString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn infinity_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(Self::handle_at(this, RootIndex::InfinityValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn input_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KinputString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn instance_members_initializer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KinstanceMembersInitializerString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn instruction_stream_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::InstructionStreamMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn integer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KintegerString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn interceptor_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::InterceptorInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn internalized_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::InternalizedOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn internalized_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::InternalizedTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn interpreter_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::InterpreterDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn interpreter_trampoline_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KinterpreterTrampolineSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn intl_fallback_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KintlFallbackSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn invalid_prototype_validity_cell(this: *mut Self) -> Handle<ReadOnly<Cell>> {
        Handle::<ReadOnly<Cell>>::with_location(
            Self::handle_at(this, RootIndex::InvalidPrototypeValidityCell).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ir_regexp_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::IrRegExpDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn is_extensible_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisExtensibleString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn is_word_like_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisWordLikeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn is_concat_spreadable_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KisConcatSpreadableSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso8601_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Kiso8601String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_day_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisoDayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_hour_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisoHourString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_microsecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisoMicrosecondString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_millisecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisoMillisecondString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_minute_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisoMinuteString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_month_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisoMonthString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_nanosecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisoNanosecondString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_second_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisoSecondString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KisoYearString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iterator_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KiteratorSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn j_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KjString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn js_memory_estimate_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KjsMemoryEstimateString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn js_memory_range_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KjsMemoryRangeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn k_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KkString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn kana_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KkanaString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn keys_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KkeysString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn l_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn language_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlanguageDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn language_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlanguageString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn largest_unit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlargestUnitString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn last_index_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlastIndexString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn last_chunk_handling_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlastChunkHandlingString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_80_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_80String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_81_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_81String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_82_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_82String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_83_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_83String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_84_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_84String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_85_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_85String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_86_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_86String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_87_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_87String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_88_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_88String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_89_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_89String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8a_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_8aString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8b_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_8bString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8c_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_8cString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8d_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_8dString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8e_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_8eString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8f_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_8fString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_90_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_90String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_91_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_91String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_92_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_92String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_93_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_93String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_94_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_94String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_95_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_95String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_96_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_96String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_97_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_97String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_98_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_98String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_99_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_99String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9a_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_9aString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9b_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_9bString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9c_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_9cString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9d_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_9dString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9e_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_9eString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9f_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1_9fString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1A0String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1A1String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1A2String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1A3String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1A4String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1A5String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1A6String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1A7String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1A8String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1A9String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_aa_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1AaString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ab_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1AbString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ac_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1AcString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ad_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1AdString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ae_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1AeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_af_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1AfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1B0String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1B1String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1B2String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1B3String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1B4String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1B5String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1B6String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1B7String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1B8String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1B9String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ba_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1BaString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1BbString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1BcString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1BdString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_be_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1BeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1BfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1C0String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1C1String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1C2String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1C3String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1C4String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1C5String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1C6String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1C7String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1C8String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1C9String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ca_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1CaString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1CbString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1CcString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1CdString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ce_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1CeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1CfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1D0String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1D1String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1D2String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1D3String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1D4String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1D5String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1D6String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1D7String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1D8String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1D9String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_da_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1DaString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_db_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1DbString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_dc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1DcString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_dd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1DdString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_de_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1DeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_df_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1DfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1E0String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1E1String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1E2String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1E3String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1E4String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1E5String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1E6String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1E7String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1E8String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1E9String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ea_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1EaString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_eb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1EbString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ec_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1EcString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1EdString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ee_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1EeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ef_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1EfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1F0String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1F1String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1F2String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1F3String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1F4String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1F5String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1F6String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1F7String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1F8String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1F9String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fa_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1FaString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1FbString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1FcString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1FdString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fe_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1FeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ff_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Klatin1FfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn length_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlengthString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn less_precision_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlessPrecisionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn less_than_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlessThanString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn let_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KletString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn letter_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KletterString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn line_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlineString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn linear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlinearString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn list_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlistString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn literal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KliteralString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn load_handler1_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::LoadHandler1Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn load_handler2_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::LoadHandler2Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn load_handler3_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::LoadHandler3Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn load_handler4_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::LoadHandler4Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn load_handler5_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::LoadHandler5Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn locale_matcher_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlocaleMatcherString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn locale_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlocaleString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn long_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlongString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn loose_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlooseString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn lower_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KlowerString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ltr_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KltrString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn m_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn many_closures_cell(this: *mut Self) -> Handle<ReadOnly<FeedbackCell>> {
        Handle::<ReadOnly<FeedbackCell>>::with_location(
            Self::handle_at(this, RootIndex::ManyClosuresCell).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn many_closures_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ManyClosuresCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn match_all_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KmatchAllSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn match_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KmatchSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn max_byte_length_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmaxByteLengthString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn max_safe_integer(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(Self::handle_at(this, RootIndex::MaxSafeInteger).base.location())
    }

    #[inline(always)]
    pub unsafe fn max_uint_32(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(Self::handle_at(this, RootIndex::MaxUInt32).base.location())
    }

    #[inline(always)]
    pub unsafe fn maximum_fraction_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmaximumFractionDigitsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn maximum_significant_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmaximumSignificantDigitsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn medium_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmediumString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn mega_dom_handler_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::MegaDomHandlerMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn mega_dom_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KmegaDomSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn megamorphic_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KmegamorphicSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn merge_fields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmergeFieldsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn message_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::JSMessageObjectMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn message_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmessageString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn meta_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::MetaMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn meta_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmetaString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn microsecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmicrosecondString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn microseconds_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmicrosecondsDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn microseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmicrosecondsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn millisecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmillisecondString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn milliseconds_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmillisecondsDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn milliseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmillisecondsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn min2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::Kmin2String).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimal_days_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KminimalDaysString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimum_fraction_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KminimumFractionDigitsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimum_integer_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KminimumIntegerDigitsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimum_significant_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KminimumSignificantDigitsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KminusSignString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_0(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(Self::handle_at(this, RootIndex::Kminus0).base.location())
    }

    #[inline(always)]
    pub unsafe fn minus_infinity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KminusInfinityString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_infinity_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(
            Self::handle_at(this, RootIndex::MinusInfinityValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KminusString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_zero_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(Self::handle_at(this, RootIndex::MinusZeroValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn minute_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KminuteString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minutes_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KminutesDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minutes_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KminutesString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn module_info_entry_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SourceTextModuleInfoEntryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn module_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ModuleInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn module_request_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ModuleRequestMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn month_code_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmonthCodeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn month_day_from_fields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmonthDayFromFieldsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn month_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmonthString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn months_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmonthsDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn months_in_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmonthsInYearString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn months_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmonthsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn more_precision_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmorePrecisionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn multiline_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KmultilineString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn n_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::NameDictionaryMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnameString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn name_to_index_hash_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::NameToIndexHashTableMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nan_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnanString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nan_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(Self::handle_at(this, RootIndex::NanValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn nanosecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnanosecondString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnanosecondsDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnanosecondsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn narrow_symbol_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnarrowSymbolString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn narrow_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnarrowString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn native_context_index_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KnativeContextIndexSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn native_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::with_location(Self::handle_at(this, RootIndex::NativeScopeInfo).base.location())
    }

    #[inline(always)]
    pub unsafe fn native_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnativeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn negative_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnegativeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn never_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KneverString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn next_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnextString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nine_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnineString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn no_closures_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::NoClosuresCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn none_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnoneString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nonextensible_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KnonextensibleSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn noop_indexed_interceptor_info(this: *mut Self) -> Handle<ReadOnly<InterceptorInfo>> {
        Handle::<ReadOnly<InterceptorInfo>>::with_location(
            Self::handle_at(this, RootIndex::NoOpIndexedInterceptorInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn noop_named_interceptor_info(this: *mut Self) -> Handle<ReadOnly<InterceptorInfo>> {
        Handle::<ReadOnly<InterceptorInfo>>::with_location(
            Self::handle_at(this, RootIndex::NoOpNamedInterceptorInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn normal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnormalString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn not_equal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnotEqualString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn not_mapped_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KnotMappedSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn notation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnotationString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn null_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::NullMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn null_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnullString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn null_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnullToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn null_value(this: *mut Self) -> Handle<ReadOnly<Null>> {
        Handle::<ReadOnly<Null>>::with_location(Self::handle_at(this, RootIndex::NullValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn number_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::NumberDictionaryMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn number_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnumberString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn number_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnumberToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn numbering_system_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnumberingSystemString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn numbering_systems_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnumberingSystemsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn numeric_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KnumericString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn o_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KoString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn object_boilerplate_description_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::ObjectBoilerplateDescriptionMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn object_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KobjectString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn object_template_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ObjectTemplateInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn object_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KobjectToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn offset_nanoseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KoffsetNanosecondsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn offset_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KoffsetString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ok_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KokString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn on_heap_basic_block_profiler_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::OnHeapBasicBlockProfilerDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn one_closure_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::OneClosureCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn one_pointer_filler_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::OnePointerFillerMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn one_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KoneString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn open_brace_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KopenBraceString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn open_bracket_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KopenBracketString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn open_parenthesis_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KopenParenthesisString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn optimized_out(this: *mut Self) -> Handle<ReadOnly<OptimizedOut>> {
        Handle::<ReadOnly<OptimizedOut>>::with_location(Self::handle_at(this, RootIndex::OptimizedOut).base.location())
    }

    #[inline(always)]
    pub unsafe fn ordered_hash_map_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::OrderedHashMapMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn ordered_hash_set_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::OrderedHashSetMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn ordered_name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::OrderedNameDictionaryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ordinal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KordinalString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn other_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KotherString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn overflow_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KoverflowString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn own_keys_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KownKeysString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn p_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KpString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn percent_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KpercentSignString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn percent_sign_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KpercentSignString_).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn percent_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KpercentString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn pipe_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KpipeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plain_date_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KplainDateString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plain_time_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KplainTimeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plus_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KplusSignString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plus_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KplusString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn position_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KpositionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn preallocated_number_string_table(this: *mut Self) -> Handle<ReadOnly<FixedArray>> {
        Handle::<ReadOnly<FixedArray>>::with_location(
            Self::handle_at(this, RootIndex::PreallocatedNumberStringTable).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn preparse_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::PreparseDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn prevent_extensions_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KpreventExtensionsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn private_constructor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KprivateConstructorString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_awaited_by_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KpromiseAwaitedBySymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_capability_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::PromiseCapabilityMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn promise_debug_message_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KpromiseDebugMessageSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_forwarding_handler_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KpromiseForwardingHandlerSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_fulfill_reaction_job_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::PromiseFulfillReactionJobTaskMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_handled_by_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KpromiseHandledBySymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_hole_value(this: *mut Self) -> Handle<ReadOnly<PromiseHole>> {
        Handle::<ReadOnly<PromiseHole>>::with_location(
            Self::handle_at(this, RootIndex::PromiseHoleValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_reaction_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::PromiseReactionMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn promise_reject_reaction_job_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::PromiseRejectReactionJobTaskMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_resolve_thenable_job_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::PromiseResolveThenableJobTaskMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KpromiseString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn property_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::PropertyArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn property_cell_hole_value(this: *mut Self) -> Handle<ReadOnly<PropertyCellHole>> {
        Handle::<ReadOnly<PropertyCellHole>>::with_location(
            Self::handle_at(this, RootIndex::PropertyCellHoleValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn property_descriptor_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::PropertyDescriptorObjectMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn protected_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ProtectedFixedArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn protected_weak_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::ProtectedWeakFixedArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn proto_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KprotoString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn prototype_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::PrototypeInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn prototype_shared_closure_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::PrototypeSharedClosureInfoMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn prototype_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KprototypeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn proxy_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KproxyString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn q_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KqString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn quarter_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KquarterString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn query_colon_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KqueryColonString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn question_mark_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KquestionMarkString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn r_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KrString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn raw_json_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KrawJsonString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn raw_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KrawString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn read_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KreadString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_boilerplate_description_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::RegExpBoilerplateDescriptionMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::RegExpDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn regexp_data_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::RegExpDataWrapperMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn regexp_match_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::RegExpMatchInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_input_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KregexpResultRegexpInputSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_last_index_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KregexpResultRegexpLastIndexSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KregexpToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn region_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KregionString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn registered_symbol_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::RegisteredSymbolTableMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn reject_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KrejectString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn related_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KrelatedYearString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn relative_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KrelativeToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn replace_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KreplaceSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn resizable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KresizableString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn resolve_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KresolveString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn return_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KreturnString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn revoke_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KrevokeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn rounding_increment_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KroundingIncrementString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn rounding_mode_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KroundingModeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn rounding_priority_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KroundingPriorityString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn rtl_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KrtlString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn s_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn scientific_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KscientificString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn scope_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ScopeInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn script_context_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ScriptContextTableMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn script_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ScriptMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn script_or_module_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ScriptOrModuleMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn script_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KscriptString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sealed_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KsealedSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn search_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KsearchSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn second_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsecondString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn seconds_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsecondsDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn seconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsecondsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn segment_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsegmentString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn self_reference_marker(this: *mut Self) -> Handle<ReadOnly<SelfReferenceMarker>> {
        Handle::<ReadOnly<SelfReferenceMarker>>::with_location(
            Self::handle_at(this, RootIndex::SelfReferenceMarker).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn semicolon_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsemicolonString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sensitivity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsensitivityString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sentence_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsentenceString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sep_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsepString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn seq_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SeqOneByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn seq_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SeqTwoByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn set_prototype_of_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsetPrototypeOfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn set_space_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsetSpaceString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn set_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsetString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn seven_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsevenString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shadow_realm_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::with_location(
            Self::handle_at(this, RootIndex::ShadowRealmScopeInfo).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_external_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SharedExternalOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_external_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SharedExternalTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_function_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SharedFunctionInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn shared_function_info_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SharedFunctionInfoWrapperMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_seq_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SharedSeqOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_seq_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SharedSeqTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsharedString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SharedUncachedExternalOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SharedUncachedExternalTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn short_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KshortString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sign_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsignDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsignString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn simple_name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SimpleNameDictionaryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn simple_number_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SimpleNumberDictionaryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn single_quote_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsingleQuoteString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn six_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsixString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn size_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsizeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn slash_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KslashString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sliced_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SlicedOneByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn sliced_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SlicedTwoByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn sloppy_arguments_elements_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SloppyArgumentsElementsMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_map_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SmallOrderedHashMapMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_set_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SmallOrderedHashSetMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn small_ordered_name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::SmallOrderedNameDictionaryMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn smallest_unit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsmallestUnitString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn smi_max_value_plus_one(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(
            Self::handle_at(this, RootIndex::SmiMaxValuePlusOne).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn smi_min_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(Self::handle_at(this, RootIndex::SmiMinValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn sort_state_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SortStateMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn source_text_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsourceTextString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn source_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsourceString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn source_text_module_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SourceTextModuleMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn space_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KspaceString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn species_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KspeciesSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn split_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KsplitSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn stack_trace_limit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstackTraceLimitString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn stack_frame_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::StackFrameInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn stack_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstackString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn stack_trace_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::StackTraceInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn stale_register(this: *mut Self) -> Handle<ReadOnly<StaleRegister>> {
        Handle::<ReadOnly<StaleRegister>>::with_location(
            Self::handle_at(this, RootIndex::StaleRegister).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn standard_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstandardString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn start_range_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstartRangeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn static_initializer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstaticInitializerString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sticky_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstickyString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn store_handler0_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::StoreHandler0Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn store_handler1_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::StoreHandler1Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn store_handler2_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::StoreHandler2Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn store_handler3_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::StoreHandler3Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn strict_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstrictString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn string_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstringString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn string_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstringToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn strip_if_integer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstripIfIntegerString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn style_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KstyleString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn suppressed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsuppressedString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn swiss_name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SwissNameDictionaryMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn symbol_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SymbolMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn symbol_species_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsymbolSpeciesString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn symbol_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KsymbolString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn synthetic_module_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SyntheticModuleMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn t_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn target_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtargetString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn tdz_hole_value(this: *mut Self) -> Handle<ReadOnly<TdzHole>> {
        Handle::<ReadOnly<TdzHole>>::with_location(Self::handle_at(this, RootIndex::TdzHoleValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn template_literal_function_literal_id_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KtemplateLiteralFunctionLiteralIdSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn template_literal_slot_id_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KtemplateLiteralSlotIdSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn template_object_description_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::TemplateObjectDescriptionMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn term_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtermString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn termination_exception(this: *mut Self) -> Handle<ReadOnly<TerminationException>> {
        Handle::<ReadOnly<TerminationException>>::with_location(
            Self::handle_at(this, RootIndex::TerminationException).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn text_info_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtextInfoString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn the_hole_value(this: *mut Self) -> Handle<ReadOnly<TheHole>> {
        Handle::<ReadOnly<TheHole>>::with_location(Self::handle_at(this, RootIndex::TheHoleValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn then_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KthenString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn thin_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ThinOneByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn thin_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ThinTwoByteStringMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn this_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KthisString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn three_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KthreeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn throw_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KthrowString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn tilde_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtildeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn time_style_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtimeStyleString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn time_zone_id_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtimeZoneIdString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn time_zone_name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtimeZoneNameString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn time_zone_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtimeZoneString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn time_zones_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtimeZonesString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn timed_out_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtimedOutString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn to_json_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtoJSONString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn to_string_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtoStringString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn to_primitive_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KtoPrimitiveSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn to_string_tag_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KtoStringTagSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn total_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtotalString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn trailing_zero_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtrailingZeroDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn transition_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::TransitionArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn true_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtrueString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn true_value(this: *mut Self) -> Handle<ReadOnly<True>> {
        Handle::<ReadOnly<True>>::with_location(Self::handle_at(this, RootIndex::TrueValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn trunc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtruncString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn trusted_byte_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::TrustedByteArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn trusted_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::TrustedFixedArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn trusted_foreign_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::TrustedForeignMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn trusted_weak_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::TrustedWeakFixedArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn tuple2_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::Tuple2Map).base.location())
    }

    #[inline(always)]
    pub unsafe fn turbofan_bitset_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::TurbofanBitsetTypeMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn turbofan_heap_constant_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::TurbofanHeapConstantTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turbofan_other_number_constant_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::TurbofanOtherNumberConstantTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turbofan_range_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::TurbofanRangeTypeMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn turbofan_union_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::TurbofanUnionTypeMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn turboshaft_float64range_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::TurboshaftFloat64RangeTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_float64set_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::TurboshaftFloat64SetTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32range_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::TurboshaftWord32RangeTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32set_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::TurboshaftWord32SetTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64range_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::TurboshaftWord64RangeTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64set_type_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::TurboshaftWord64SetTypeMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn two_digit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtwoDigitString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn two_pointer_filler_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::TwoPointerFillerMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn two_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtwoString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn type_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KtypeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn u_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KuString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::UncachedExternalInternalizedOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::UncachedExternalInternalizedTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncached_external_one_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::UncachedExternalOneByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncached_external_two_byte_string_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::UncachedExternalTwoByteStringMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::UncompiledDataWithPreparseDataAndJobMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::UncompiledDataWithPreparseDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::UncompiledDataWithoutPreparseDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::UncompiledDataWithoutPreparseDataWithJobMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_context_cell(this: *mut Self) -> Handle<ReadOnly<ContextCell>> {
        Handle::<ReadOnly<ContextCell>>::with_location(
            Self::handle_at(this, RootIndex::UndefinedContextCell).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::UndefinedMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn undefined_nan_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(
            Self::handle_at(this, RootIndex::UndefinedNanValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KundefinedString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KundefinedToString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_value(this: *mut Self) -> Handle<ReadOnly<Undefined>> {
        Handle::<ReadOnly<Undefined>>::with_location(Self::handle_at(this, RootIndex::UndefinedValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn underscore_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KunderscoreString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unicode_sets_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KunicodeSetsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unicode_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KunicodeString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uninitialized_heap_number_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::UninitializedHeapNumberMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uninitialized_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KuninitializedSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn uninitialized_value(this: *mut Self) -> Handle<ReadOnly<UninitializedHole>> {
        Handle::<ReadOnly<UninitializedHole>>::with_location(
            Self::handle_at(this, RootIndex::UninitializedValue).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unit_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KunitDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KunitString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unknown_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KunknownString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unscopables_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::KunscopablesSymbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn upper_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KupperString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn usage_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KusageString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn use_grouping_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KuseGroupingString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn v_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KvString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn value_of_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KvalueOfString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn value_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KvalueString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn variants_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KvariantsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn w_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KwString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_capi_function_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::WasmCapiFunctionDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_continuation_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::WasmContinuationObjectMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_cross_instance_call_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KwasmCrossInstanceCallSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_cache_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KwasmDebugProxyCacheSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_names_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KwasmDebugProxyNamesSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_for_imports_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::WasmDispatchTableForImportsMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmDispatchTableMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmExceptionTagMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KwasmExceptionTagSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_values_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KwasmExceptionValuesSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_exported_function_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::WasmExportedFunctionDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_fast_api_call_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmFastApiCallDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_func_ref_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmFuncRefMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_import_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmImportDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_internal_function_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::WasmInternalFunctionMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_null(this: *mut Self) -> Handle<ReadOnly<WasmNull>> {
        Handle::<ReadOnly<WasmNull>>::with_location(Self::handle_at(this, RootIndex::WasmNull).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_null_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmNullMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_resume_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmResumeDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_stack_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmStackObjectMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_string_view_iter_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmStringViewIterMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_suspender_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmSuspenderObjectMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_trusted_instance_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::WasmTrustedInstanceDataMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_type_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WasmTypeInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn wasm_uncatchable_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::KwasmUncatchableSymbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weak_array_list_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WeakArrayListMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn weak_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WeakCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn weak_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::WeakFixedArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn weak_homomorphic_fixed_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(
            Self::handle_at(this, RootIndex::WeakHomomorphicFixedArrayMap).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn week_info_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KweekInfoString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn week_of_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KweekOfYearString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KweekString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weekday_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KweekdayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weekend_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KweekendString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weeks_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KweeksDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weeks_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KweeksString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn with_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KwithString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn word_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KwordString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn writable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KwritableString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn written_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KwrittenString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn x_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KxString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn y_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KyString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn year_month_from_fields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KyearMonthFromFieldsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn year_name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KyearNameString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn year_of_week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KyearOfWeekString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KyearString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn years_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KyearsDisplayString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn years_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KyearsString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn z_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KzString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn zero_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::KzeroString).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn handle_at(this: *mut Self, index: RootIndex) -> Handle<Object> {
        Handle::<Object>::with_location(Self::index_mut(this, index))
    }
}

#[inline]
pub unsafe fn get_read_only_roots() -> ReadOnlyRoots {
    let shared_ro_heap = IsolateGroup::shared_read_only_heap(IsolateGroup::current());
    // If this check fails in code that runs during initialization use
    // early_get_read_only_roots instead.
    ReadOnlyRoots::new(&raw mut (*shared_ro_heap).read_only_roots as *mut usize)
}

impl ReadOnlyRoots {
    #[inline(always)]
    pub unsafe fn from_heap(heap: *mut Heap) -> Self { Self::from_isolate(Isolate::from_heap(heap)) }

    #[inline(always)]
    pub unsafe fn from_isolate(isolate: *const Isolate) -> Self {
        Self {
            read_only_roots: RootsTable::read_only_roots_begin(Isolate::roots_table_2(isolate)).base.address()
                as *mut usize,
        }
    }

    #[inline(always)]
    pub unsafe fn from_local_isolate(isolate: *mut LocalIsolate) -> Self {
        (*LocalIsolate::factory(isolate)).read_only_roots()
    }

    #[inline(always)]
    pub unsafe fn a_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_a_string()
    }

    #[inline(always)]
    pub unsafe fn aggregate_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_aggregate_error_string()
    }

    #[inline(always)]
    pub unsafe fn arguments_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_arguments_string()
    }

    #[inline(always)]
    pub unsafe fn array_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_array_buffer_string()
    }

    #[inline(always)]
    pub unsafe fn array_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_array_iterator_string()
    }

    #[inline(always)]
    pub unsafe fn array_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_array_string()
    }

    #[inline(always)]
    pub unsafe fn b_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_b_string()
    }

    #[inline(always)]
    pub unsafe fn bigint64_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_bigint64_array_string()
    }

    #[inline(always)]
    pub unsafe fn bigint_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_bigint_string()
    }

    #[inline(always)]
    pub unsafe fn big_uint64_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_big_uint64_array_string()
    }

    #[inline(always)]
    pub unsafe fn boolean_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_boolean_string()
    }

    #[inline(always)]
    pub unsafe fn c_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_c_string()
    }

    #[inline(always)]
    pub unsafe fn compile_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_compile_error_string()
    }

    #[inline(always)]
    pub unsafe fn d_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_d_string()
    }

    #[inline(always)]
    pub unsafe fn date_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_date_string()
    }

    #[inline(always)]
    pub unsafe fn deferred_module_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_deferred_module_string()
    }

    #[inline(always)]
    pub unsafe fn e_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_e_string()
    }

    #[inline(always)]
    pub unsafe fn error_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_error_string()
    }

    #[inline(always)]
    pub unsafe fn eval_error_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_eval_error_string()
    }

    #[inline(always)]
    pub unsafe fn f_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_f_string()
    }

    #[inline(always)]
    pub unsafe fn finalization_registry_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_finalization_registry_string()
    }

    #[inline(always)]
    pub unsafe fn float16_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_float16_array_string()
    }

    #[inline(always)]
    pub unsafe fn float32_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_float32_array_string()
    }

    #[inline(always)]
    pub unsafe fn float64_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_float64_array_string()
    }

    #[inline(always)]
    pub unsafe fn function_prototype_apply_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_function_prototype_apply_string()
    }

    #[inline(always)]
    pub unsafe fn function_prototype_call_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_function_prototype_call_string()
    }

    #[inline(always)]
    pub unsafe fn function_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_function_string()
    }

    #[inline(always)]
    pub unsafe fn g_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_g_string()
    }

    #[inline(always)]
    pub unsafe fn generator_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_generator_string()
    }

    #[inline(always)]
    pub unsafe fn h_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_h_string()
    }

    #[inline(always)]
    pub unsafe fn i_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_i_string()
    }

    #[inline(always)]
    pub unsafe fn infinity_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_infinity_string()
    }

    #[inline(always)]
    pub unsafe fn int16_array_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_int16_array_string()
    }

    #[inline(always)]
    pub unsafe fn int32_array_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_int32_array_string()
    }

    #[inline(always)]
    pub unsafe fn int8_array_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_int8_array_string()
    }

    #[inline(always)]
    pub unsafe fn invalid_date_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_invalid_date_string()
    }

    #[inline(always)]
    pub unsafe fn iterator_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iterator_string()
    }

    #[inline(always)]
    pub unsafe fn j_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_j_string()
    }

    #[inline(always)]
    pub unsafe fn k_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_k_string()
    }

    #[inline(always)]
    pub unsafe fn l_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_l_string()
    }

    #[inline(always)]
    pub unsafe fn link_error_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_link_error_string()
    }

    #[inline(always)]
    pub unsafe fn m_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_m_string()
    }

    #[inline(always)]
    pub unsafe fn map_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_map_iterator_string()
    }

    #[inline(always)]
    pub unsafe fn map_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_map_string()
    }

    #[inline(always)]
    pub unsafe fn module_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_module_string()
    }

    #[inline(always)]
    pub unsafe fn nfc_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_nfc_string()
    }

    #[inline(always)]
    pub unsafe fn nfd_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_nfd_string()
    }

    #[inline(always)]
    pub unsafe fn nfkc_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_nfkc_string()
    }

    #[inline(always)]
    pub unsafe fn nfkd_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_nfkd_string()
    }

    #[inline(always)]
    pub unsafe fn n_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_n_string()
    }

    #[inline(always)]
    pub unsafe fn nan_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_nan_string()
    }

    #[inline(always)]
    pub unsafe fn number_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_number_string()
    }

    #[inline(always)]
    pub unsafe fn o_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_o_string()
    }

    #[inline(always)]
    pub unsafe fn object_prototype_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_object_prototype_string()
    }

    #[inline(always)]
    pub unsafe fn object_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_object_string()
    }

    #[inline(always)]
    pub unsafe fn p_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_p_string()
    }

    #[inline(always)]
    pub unsafe fn promise_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_promise_string()
    }

    #[inline(always)]
    pub unsafe fn proxy_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_proxy_string()
    }

    #[inline(always)]
    pub unsafe fn q_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_q_string()
    }

    #[inline(always)]
    pub unsafe fn r_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_r_string()
    }

    #[inline(always)]
    pub unsafe fn range_error_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_range_error_string()
    }

    #[inline(always)]
    pub unsafe fn reference_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_reference_error_string()
    }

    #[inline(always)]
    pub unsafe fn reflect_get_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_reflect_get_string()
    }

    #[inline(always)]
    pub unsafe fn reflect_has_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_reflect_has_string()
    }

    #[inline(always)]
    pub unsafe fn regexp_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_regexp_string()
    }

    #[inline(always)]
    pub unsafe fn resizable_array_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_resizable_array_buffer_string()
    }

    #[inline(always)]
    pub unsafe fn runtime_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_runtime_error_string()
    }

    #[inline(always)]
    pub unsafe fn s_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_s_string()
    }

    #[inline(always)]
    pub unsafe fn script_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_script_string()
    }

    #[inline(always)]
    pub unsafe fn segment_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_segment_iterator_string()
    }

    #[inline(always)]
    pub unsafe fn segments_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_segments_string()
    }

    #[inline(always)]
    pub unsafe fn set_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_set_iterator_string()
    }

    #[inline(always)]
    pub unsafe fn set_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_set_string()
    }

    #[inline(always)]
    pub unsafe fn shadow_realm_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_shadow_realm_string()
    }

    #[inline(always)]
    pub unsafe fn shared_array_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_shared_array_buffer_string()
    }

    #[inline(always)]
    pub unsafe fn string_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_string_string()
    }

    #[inline(always)]
    pub unsafe fn suppressed_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_suppressed_error_string()
    }

    #[inline(always)]
    pub unsafe fn suspend_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_suspend_error_string()
    }

    #[inline(always)]
    pub unsafe fn symbol_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_symbol_iterator_string()
    }

    #[inline(always)]
    pub unsafe fn symbol_match_all_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_symbol_match_all_string()
    }

    #[inline(always)]
    pub unsafe fn symbol_replace_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_symbol_replace_string()
    }

    #[inline(always)]
    pub unsafe fn symbol_species_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_symbol_species_string()
    }

    #[inline(always)]
    pub unsafe fn symbol_split_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_symbol_split_string()
    }

    #[inline(always)]
    pub unsafe fn symbol_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_symbol_string()
    }

    #[inline(always)]
    pub unsafe fn syntax_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_syntax_error_string()
    }

    #[inline(always)]
    pub unsafe fn t_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_t_string()
    }

    #[inline(always)]
    pub unsafe fn type_error_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_type_error_string()
    }

    #[inline(always)]
    pub unsafe fn typed_array_length_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_typed_array_length_string()
    }

    #[inline(always)]
    pub unsafe fn uri_error_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_uri_error_string()
    }

    #[inline(always)]
    pub unsafe fn utc_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_utc_string()
    }

    #[inline(always)]
    pub unsafe fn u_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_u_string()
    }

    #[inline(always)]
    pub unsafe fn uint16_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_uint16_array_string()
    }

    #[inline(always)]
    pub unsafe fn uint32_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_uint32_array_string()
    }

    #[inline(always)]
    pub unsafe fn uint8_array_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_uint8_array_string()
    }

    #[inline(always)]
    pub unsafe fn uint8_clamped_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_uint8_clamped_array_string()
    }

    #[inline(always)]
    pub unsafe fn v_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_v_string()
    }

    #[inline(always)]
    pub unsafe fn w_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_w_string()
    }

    #[inline(always)]
    pub unsafe fn weak_map_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_weak_map_string()
    }

    #[inline(always)]
    pub unsafe fn weak_ref_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_weak_ref_string()
    }

    #[inline(always)]
    pub unsafe fn weak_set_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_weak_set_string()
    }

    #[inline(always)]
    pub unsafe fn web_assembly_exception_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_web_assembly_exception_string()
    }

    #[inline(always)]
    pub unsafe fn web_assembly_module_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_web_assembly_module_string()
    }

    #[inline(always)]
    pub unsafe fn x_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_x_string()
    }

    #[inline(always)]
    pub unsafe fn y_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_y_string()
    }

    #[inline(always)]
    pub unsafe fn z_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_z_string()
    }

    #[inline(always)]
    pub unsafe fn a_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_a_string_2()
    }

    #[inline(always)]
    pub unsafe fn access_check_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_access_check_info_map()
    }

    #[inline(always)]
    pub unsafe fn accessor_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_accessor_info_map()
    }

    #[inline(always)]
    pub unsafe fn accessor_pair_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_accessor_pair_map()
    }

    #[inline(always)]
    pub unsafe fn accounting_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_accounting_string()
    }

    #[inline(always)]
    pub unsafe fn add_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_add_string()
    }

    #[inline(always)]
    pub unsafe fn adopt_text_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_adopt_text_string()
    }

    #[inline(always)]
    pub unsafe fn aliased_arguments_entry_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_aliased_arguments_entry_map()
    }

    #[inline(always)]
    pub unsafe fn allocation_site_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_allocation_site_map()
    }

    #[inline(always)]
    pub unsafe fn alphabet_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_alphabet_string()
    }

    #[inline(always)]
    pub unsafe fn always_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_always_string()
    }

    #[inline(always)]
    pub unsafe fn ampersand_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ampersand_string()
    }

    #[inline(always)]
    pub unsafe fn anonymous_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_anonymous_string()
    }

    #[inline(always)]
    pub unsafe fn apply_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_apply_string()
    }

    #[inline(always)]
    pub unsafe fn approximately_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_approximately_sign_string()
    }

    #[inline(always)]
    pub unsafe fn arguments_marker(self) -> TaggedReadOnly<ReadOnly<ArgumentsMarker>, Tagged<ArgumentsMarker>> {
        self.unchecked_arguments_marker()
    }

    #[inline(always)]
    pub unsafe fn arguments_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_arguments_string_2()
    }

    #[inline(always)]
    pub unsafe fn arguments_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_arguments_to_string()
    }

    #[inline(always)]
    pub unsafe fn array_boilerplate_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_array_boilerplate_description_map()
    }

    #[inline(always)]
    pub unsafe fn array_buffer_wasm_memory_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_array_buffer_wasm_memory_symbol()
    }

    #[inline(always)]
    pub unsafe fn array_list_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_array_list_map() }

    #[inline(always)]
    pub unsafe fn array_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_array_to_string()
    }

    #[inline(always)]
    pub unsafe fn as_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_as_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_ack_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_ack_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_bel_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_bel_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_bs_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_bs_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_can_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_can_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_cr_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_cr_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_dc1_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_dc1_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_dc2_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_dc2_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_dc3_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_dc3_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_dc4_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_dc4_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_del_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_del_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_dle_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_dle_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_em_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_em_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_enq_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_enq_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_eot_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_eot_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_esc_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_esc_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_etb_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_etb_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_etx_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_etx_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_ff_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_ff_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_fs_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_fs_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_gs_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_gs_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_ht_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_ht_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_lf_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_lf_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_nak_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_nak_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_nul_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_nul_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_rs_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_rs_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_si_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_si_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_so_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_so_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_soh_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_soh_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_stx_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_stx_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_sub_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_sub_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_syn_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_syn_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_us_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_us_string()
    }

    #[inline(always)]
    pub unsafe fn ascii_vt_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ascii_vt_string()
    }

    #[inline(always)]
    pub unsafe fn assert_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_assert_string()
    }

    #[inline(always)]
    pub unsafe fn asterisk_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_asterisk_string()
    }

    #[inline(always)]
    pub unsafe fn async_dispose_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_async_dispose_symbol()
    }

    #[inline(always)]
    pub unsafe fn async_generator_request_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_async_generator_request_map()
    }

    #[inline(always)]
    pub unsafe fn async_iterator_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_async_iterator_symbol()
    }

    #[inline(always)]
    pub unsafe fn async_resume_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_async_resume_task_map()
    }

    #[inline(always)]
    pub unsafe fn async_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_async_string()
    }

    #[inline(always)]
    pub unsafe fn at_sign_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_at_sign_string()
    }

    #[inline(always)]
    pub unsafe fn atom_regexp_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_atom_regexp_data_map()
    }

    #[inline(always)]
    pub unsafe fn auto_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_auto_string()
    }

    #[inline(always)]
    pub unsafe fn b_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_b_string_2()
    }

    #[inline(always)]
    pub unsafe fn backslash_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_backslash_string()
    }

    #[inline(always)]
    pub unsafe fn backtick_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_backtick_string()
    }

    #[inline(always)]
    pub unsafe fn base_name_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_base_name_string()
    }

    #[inline(always)]
    pub unsafe fn basic_block_counters_marker(
        self,
    ) -> TaggedReadOnly<ReadOnly<BasicBlockCountersMarker>, Tagged<BasicBlockCountersMarker>> {
        self.unchecked_basic_block_counters_marker()
    }

    #[inline(always)]
    pub unsafe fn bigint_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_bigint_map() }

    #[inline(always)]
    pub unsafe fn bigint_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_bigint_string_2()
    }

    #[inline(always)]
    pub unsafe fn bind_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_bind_string()
    }

    #[inline(always)]
    pub unsafe fn blank_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_blank_string()
    }

    #[inline(always)]
    pub unsafe fn boolean_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_boolean_map() }

    #[inline(always)]
    pub unsafe fn boolean_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_boolean_string_2()
    }

    #[inline(always)]
    pub unsafe fn boolean_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_boolean_to_string()
    }

    #[inline(always)]
    pub unsafe fn bound__string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_bound__string()
    }

    #[inline(always)]
    pub unsafe fn break_type_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_break_type_string()
    }

    #[inline(always)]
    pub unsafe fn break_point_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_break_point_info_map()
    }

    #[inline(always)]
    pub unsafe fn break_point_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_break_point_map()
    }

    #[inline(always)]
    pub unsafe fn buffer_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_buffer_string()
    }

    #[inline(always)]
    pub unsafe fn byte_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_byte_array_map() }

    #[inline(always)]
    pub unsafe fn byte_length_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_byte_length_string()
    }

    #[inline(always)]
    pub unsafe fn byte_offset_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_byte_offset_string()
    }

    #[inline(always)]
    pub unsafe fn bytecode_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_bytecode_array_map()
    }

    #[inline(always)]
    pub unsafe fn bytecode_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_bytecode_wrapper_map()
    }

    #[inline(always)]
    pub unsafe fn c_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_c_string_2()
    }

    #[inline(always)]
    pub unsafe fn calendar_id_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_calendar_id_string()
    }

    #[inline(always)]
    pub unsafe fn calendar_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_calendar_name_string()
    }

    #[inline(always)]
    pub unsafe fn calendar_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_calendar_string()
    }

    #[inline(always)]
    pub unsafe fn calendars_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_calendars_string()
    }

    #[inline(always)]
    pub unsafe fn call_site_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_call_site_info_map()
    }

    #[inline(always)]
    pub unsafe fn call_site_info_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_call_site_info_symbol()
    }

    #[inline(always)]
    pub unsafe fn callable_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_callable_task_map()
    }

    #[inline(always)]
    pub unsafe fn callback_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_callback_task_map()
    }

    #[inline(always)]
    pub unsafe fn callee_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_callee_string()
    }

    #[inline(always)]
    pub unsafe fn caller_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_caller_string()
    }

    #[inline(always)]
    pub unsafe fn cardinal_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_cardinal_string()
    }

    #[inline(always)]
    pub unsafe fn caret_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_caret_string()
    }

    #[inline(always)]
    pub unsafe fn case_first_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_case_first_string()
    }

    #[inline(always)]
    pub unsafe fn cause_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_cause_string()
    }

    #[inline(always)]
    pub unsafe fn ceil_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ceil_string()
    }

    #[inline(always)]
    pub unsafe fn cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_cell_map() }

    #[inline(always)]
    pub unsafe fn character_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_character_string()
    }

    #[inline(always)]
    pub unsafe fn class_boilerplate_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_class_boilerplate_map()
    }

    #[inline(always)]
    pub unsafe fn class_fields_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_class_fields_symbol()
    }

    #[inline(always)]
    pub unsafe fn class_positions_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_class_positions_map()
    }

    #[inline(always)]
    pub unsafe fn class_positions_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_class_positions_symbol()
    }

    #[inline(always)]
    pub unsafe fn close_brace_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_close_brace_string()
    }

    #[inline(always)]
    pub unsafe fn close_bracket_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_close_bracket_string()
    }

    #[inline(always)]
    pub unsafe fn close_parenthesis_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_close_parenthesis_string()
    }

    #[inline(always)]
    pub unsafe fn closure_feedback_cell_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_closure_feedback_cell_array_map()
    }

    #[inline(always)]
    pub unsafe fn code_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_code_map() }

    #[inline(always)]
    pub unsafe fn code_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_code_string()
    }

    #[inline(always)]
    pub unsafe fn code_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_code_wrapper_map()
    }

    #[inline(always)]
    pub unsafe fn collation_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_collation_string()
    }

    #[inline(always)]
    pub unsafe fn collations_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_collations_string()
    }

    #[inline(always)]
    pub unsafe fn colon_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_colon_string()
    }

    #[inline(always)]
    pub unsafe fn column_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_column_string()
    }

    #[inline(always)]
    pub unsafe fn comma_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_comma_string()
    }

    #[inline(always)]
    pub unsafe fn compact_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_compact_display_string()
    }

    #[inline(always)]
    pub unsafe fn compact_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_compact_string()
    }

    #[inline(always)]
    pub unsafe fn compare_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_compare_string()
    }

    #[inline(always)]
    pub unsafe fn computed_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_computed_string()
    }

    #[inline(always)]
    pub unsafe fn configurable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_configurable_string()
    }

    #[inline(always)]
    pub unsafe fn conjunction_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_conjunction_string()
    }

    #[inline(always)]
    pub unsafe fn cons_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_cons_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn cons_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_cons_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn console_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_console_string()
    }

    #[inline(always)]
    pub unsafe fn constrain_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_constrain_string()
    }

    #[inline(always)]
    pub unsafe fn construct_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_construct_string()
    }

    #[inline(always)]
    pub unsafe fn constructor_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_constructor_string()
    }

    #[inline(always)]
    pub unsafe fn context_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_context_cell_map()
    }

    #[inline(always)]
    pub unsafe fn coverage_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_coverage_info_map()
    }

    #[inline(always)]
    pub unsafe fn cpp_gc_managed_base_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_cpp_gc_managed_base_map()
    }

    #[inline(always)]
    pub unsafe fn cpp_heap_external_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_cpp_heap_external_map()
    }

    #[inline(always)]
    pub unsafe fn currency_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_currency_display_string()
    }

    #[inline(always)]
    pub unsafe fn currency_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_currency_sign_string()
    }

    #[inline(always)]
    pub unsafe fn currency_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_currency_string()
    }

    #[inline(always)]
    pub unsafe fn current_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_current_string()
    }

    #[inline(always)]
    pub unsafe fn d_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_d_string_2()
    }

    #[inline(always)]
    pub unsafe fn date_add_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_date_add_string()
    }

    #[inline(always)]
    pub unsafe fn date_from_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_date_from_fields_string()
    }

    #[inline(always)]
    pub unsafe fn date_style_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_date_style_string()
    }

    #[inline(always)]
    pub unsafe fn date_time_field_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_date_time_field_string()
    }

    #[inline(always)]
    pub unsafe fn date_until_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_date_until_string()
    }

    #[inline(always)]
    pub unsafe fn date_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_date_to_string()
    }

    #[inline(always)]
    pub unsafe fn day_of_week_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_day_of_week_string()
    }

    #[inline(always)]
    pub unsafe fn day_of_year_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_day_of_year_string()
    }

    #[inline(always)]
    pub unsafe fn day_period_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_day_period_string()
    }

    #[inline(always)]
    pub unsafe fn day_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_day_string()
    }

    #[inline(always)]
    pub unsafe fn days_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_days_display_string()
    }

    #[inline(always)]
    pub unsafe fn days_in_month_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_days_in_month_string()
    }

    #[inline(always)]
    pub unsafe fn days_in_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_days_in_week_string()
    }

    #[inline(always)]
    pub unsafe fn days_in_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_days_in_year_string()
    }

    #[inline(always)]
    pub unsafe fn days_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_days_string()
    }

    #[inline(always)]
    pub unsafe fn debug_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_debug_info_map() }

    #[inline(always)]
    pub unsafe fn debug_script_scope_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_debug_script_scope_info_map()
    }

    #[inline(always)]
    pub unsafe fn decimal_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_decimal_string()
    }

    #[inline(always)]
    pub unsafe fn default_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_default_string()
    }

    #[inline(always)]
    pub unsafe fn defer_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_defer_string()
    }

    #[inline(always)]
    pub unsafe fn define_property_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_define_property_string()
    }

    #[inline(always)]
    pub unsafe fn delete_property_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_delete_property_string()
    }

    #[inline(always)]
    pub unsafe fn descriptor_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_descriptor_array_map()
    }

    #[inline(always)]
    pub unsafe fn detached_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_detached_string()
    }

    #[inline(always)]
    pub unsafe fn detached_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_detached_symbol()
    }

    #[inline(always)]
    pub unsafe fn dialect_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dialect_string()
    }

    #[inline(always)]
    pub unsafe fn dictionary_template_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_dictionary_template_info_map()
    }

    #[inline(always)]
    pub unsafe fn digital_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_digital_string()
    }

    #[inline(always)]
    pub unsafe fn direction_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_direction_string()
    }

    #[inline(always)]
    pub unsafe fn disambiguation_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_disambiguation_string()
    }

    #[inline(always)]
    pub unsafe fn disjunction_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_disjunction_string()
    }

    #[inline(always)]
    pub unsafe fn dispose_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_dispose_symbol()
    }

    #[inline(always)]
    pub unsafe fn disposed_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_disposed_string()
    }

    #[inline(always)]
    pub unsafe fn dollar_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dollar_string()
    }

    #[inline(always)]
    pub unsafe fn done_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_done_string()
    }

    #[inline(always)]
    pub unsafe fn dot_all_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_all_string()
    }

    #[inline(always)]
    pub unsafe fn dot_brand_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_brand_string()
    }

    #[inline(always)]
    pub unsafe fn dot_catch_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_catch_string()
    }

    #[inline(always)]
    pub unsafe fn dot_default_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_default_string()
    }

    #[inline(always)]
    pub unsafe fn dot_for_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_for_string()
    }

    #[inline(always)]
    pub unsafe fn dot_generator_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_generator_object_string()
    }

    #[inline(always)]
    pub unsafe fn dot_home_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_home_object_string()
    }

    #[inline(always)]
    pub unsafe fn dot_new_target_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_new_target_string()
    }

    #[inline(always)]
    pub unsafe fn dot_repl_result_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_repl_result_string()
    }

    #[inline(always)]
    pub unsafe fn dot_result_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_result_string()
    }

    #[inline(always)]
    pub unsafe fn dot_static_home_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_static_home_object_string()
    }

    #[inline(always)]
    pub unsafe fn dot_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_string()
    }

    #[inline(always)]
    pub unsafe fn dot_switch_tag_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_switch_tag_string()
    }

    #[inline(always)]
    pub unsafe fn dot_this_function_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_dot_this_function_string()
    }

    #[inline(always)]
    pub unsafe fn double_quotes_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_double_quotes_string()
    }

    #[inline(always)]
    pub unsafe fn double_string_cache_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_double_string_cache_map()
    }

    #[inline(always)]
    pub unsafe fn e_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_e_string_2()
    }

    #[inline(always)]
    pub unsafe fn eight_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_eight_string()
    }

    #[inline(always)]
    pub unsafe fn element_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_element_string()
    }

    #[inline(always)]
    pub unsafe fn elements_transition_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_elements_transition_symbol()
    }

    #[inline(always)]
    pub unsafe fn embedder_data_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_embedder_data_array_map()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_array_boilerplate_description(
        self,
    ) -> TaggedReadOnly<ReadOnly<ArrayBoilerplateDescription>, Tagged<ArrayBoilerplateDescription>> {
        self.unchecked_empty_array_boilerplate_description()
    }

    #[inline(always)]
    pub unsafe fn empty_array_list(self) -> TaggedReadOnly<ReadOnly<ArrayList>, Tagged<ArrayList>> {
        self.unchecked_empty_array_list()
    }

    #[inline(always)]
    pub unsafe fn empty_byte_array(self) -> TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> {
        self.unchecked_empty_byte_array()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_closure_feedback_cell_array(
        self,
    ) -> TaggedReadOnly<ReadOnly<ClosureFeedbackCellArray>, Tagged<ClosureFeedbackCellArray>> {
        self.unchecked_empty_closure_feedback_cell_array()
    }

    #[inline(always)]
    pub unsafe fn empty_descriptor_array(self) -> TaggedReadOnly<ReadOnly<DescriptorArray>, Tagged<DescriptorArray>> {
        self.unchecked_empty_descriptor_array()
    }

    #[inline(always)]
    pub unsafe fn empty_enum_cache(self) -> TaggedReadOnly<ReadOnly<EnumCache>, Tagged<EnumCache>> {
        self.unchecked_empty_enum_cache()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_feedback_metadata(
        self,
    ) -> TaggedReadOnly<ReadOnly<FeedbackMetadata>, Tagged<FeedbackMetadata>> {
        self.unchecked_empty_feedback_metadata()
    }

    #[inline(always)]
    pub unsafe fn empty_fixed_array(self) -> TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> {
        self.unchecked_empty_fixed_array()
    }

    #[inline(always)]
    pub unsafe fn empty_function_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        self.unchecked_empty_function_scope_info()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_object_boilerplate_description(
        self,
    ) -> TaggedReadOnly<ReadOnly<ObjectBoilerplateDescription>, Tagged<ObjectBoilerplateDescription>> {
        self.unchecked_empty_object_boilerplate_description()
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_map(self) -> TaggedReadOnly<ReadOnly<OrderedHashMap>, Tagged<OrderedHashMap>> {
        self.unchecked_empty_ordered_hash_map()
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_set(self) -> TaggedReadOnly<ReadOnly<OrderedHashSet>, Tagged<OrderedHashSet>> {
        self.unchecked_empty_ordered_hash_set()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_ordered_property_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<OrderedNameDictionary>, Tagged<OrderedNameDictionary>> {
        self.unchecked_empty_ordered_property_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_property_array(self) -> TaggedReadOnly<ReadOnly<PropertyArray>, Tagged<PropertyArray>> {
        self.unchecked_empty_property_array()
    }

    #[inline(always)]
    pub unsafe fn empty_property_dictionary(self) -> TaggedReadOnly<ReadOnly<NameDictionary>, Tagged<NameDictionary>> {
        self.unchecked_empty_property_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        self.unchecked_empty_scope_info()
    }

    #[inline(always)]
    pub unsafe fn empty_slow_element_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<NumberDictionary>, Tagged<NumberDictionary>> {
        self.unchecked_empty_slow_element_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_empty_string()
    }

    #[inline(always)]
    pub unsafe fn empty_swiss_property_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<SwissNameDictionary>, Tagged<SwissNameDictionary>> {
        self.unchecked_empty_swiss_property_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_symbol_table(
        self,
    ) -> TaggedReadOnly<ReadOnly<RegisteredSymbolTable>, Tagged<RegisteredSymbolTable>> {
        self.unchecked_empty_symbol_table()
    }

    #[inline(always)]
    pub unsafe fn empty_weak_array_list(self) -> TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>> {
        self.unchecked_empty_weak_array_list()
    }

    #[inline(always)]
    pub unsafe fn empty_weak_fixed_array(self) -> TaggedReadOnly<ReadOnly<WeakFixedArray>, Tagged<WeakFixedArray>> {
        self.unchecked_empty_weak_fixed_array()
    }

    #[inline(always)]
    pub unsafe fn end_range_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_end_range_string()
    }

    #[inline(always)]
    pub unsafe fn engineering_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_engineering_string()
    }

    #[inline(always)]
    pub unsafe fn enum_cache_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_enum_cache_map() }

    #[inline(always)]
    pub unsafe fn enumerable_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_enumerable_string()
    }

    #[inline(always)]
    pub unsafe fn ephemeron_hash_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_ephemeron_hash_table_map()
    }

    #[inline(always)]
    pub unsafe fn epoch_milliseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_epoch_milliseconds_string()
    }

    #[inline(always)]
    pub unsafe fn epoch_nanoseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_epoch_nanoseconds_string()
    }

    #[inline(always)]
    pub unsafe fn equals_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_equals_string()
    }

    #[inline(always)]
    pub unsafe fn era_year_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_era_year_string()
    }

    #[inline(always)]
    pub unsafe fn era_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_era_string()
    }

    #[inline(always)]
    pub unsafe fn error_end_pos_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_error_end_pos_symbol()
    }

    #[inline(always)]
    pub unsafe fn error_message_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_error_message_symbol()
    }

    #[inline(always)]
    pub unsafe fn error_script_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_error_script_symbol()
    }

    #[inline(always)]
    pub unsafe fn error_stack_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_error_stack_data_map()
    }

    #[inline(always)]
    pub unsafe fn error_stack_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_error_stack_symbol()
    }

    #[inline(always)]
    pub unsafe fn error_start_pos_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_error_start_pos_symbol()
    }

    #[inline(always)]
    pub unsafe fn error_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_error_string_2()
    }

    #[inline(always)]
    pub unsafe fn error_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_error_to_string()
    }

    #[inline(always)]
    pub unsafe fn errors_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_errors_string()
    }

    #[inline(always)]
    pub unsafe fn eval_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_eval_string()
    }

    #[inline(always)]
    pub unsafe fn except_zero_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_except_zero_string()
    }

    #[inline(always)]
    pub unsafe fn exception(self) -> TaggedReadOnly<ReadOnly<ExceptionHole>, Tagged<ExceptionHole>> {
        self.unchecked_exception()
    }

    #[inline(always)]
    pub unsafe fn exception_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_exception_string()
    }

    #[inline(always)]
    pub unsafe fn exclamation_mark_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_exclamation_mark_string()
    }

    #[inline(always)]
    pub unsafe fn exec_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_exec_string()
    }

    #[inline(always)]
    pub unsafe fn expand_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_expand_string()
    }

    #[inline(always)]
    pub unsafe fn exponent_integer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_exponent_integer_string()
    }

    #[inline(always)]
    pub unsafe fn exponent_minus_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_exponent_minus_sign_string()
    }

    #[inline(always)]
    pub unsafe fn exponent_separator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_exponent_separator_string()
    }

    #[inline(always)]
    pub unsafe fn external_internalized_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_external_internalized_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn external_internalized_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_external_internalized_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn external_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_external_map() }

    #[inline(always)]
    pub unsafe fn external_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn external_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn f_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_f_string_2()
    }

    #[inline(always)]
    pub unsafe fn fallback_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_fallback_string()
    }

    #[inline(always)]
    pub unsafe fn false_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_false_string()
    }

    #[inline(always)]
    pub unsafe fn false_value(self) -> TaggedReadOnly<ReadOnly<False>, Tagged<False>> { self.unchecked_false_value() }

    #[inline(always)]
    pub unsafe fn feedback_metadata_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_feedback_metadata_map()
    }

    #[inline(always)]
    pub unsafe fn feedback_vector_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_feedback_vector_map()
    }

    #[inline(always)]
    pub unsafe fn fields_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_fields_string()
    }

    #[inline(always)]
    pub unsafe fn first_day_of_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_first_day_of_week_string()
    }

    #[inline(always)]
    pub unsafe fn first_day_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_first_day_string()
    }

    #[inline(always)]
    pub unsafe fn first_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_first_string()
    }

    #[inline(always)]
    pub unsafe fn five_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_five_string()
    }

    #[inline(always)]
    pub unsafe fn fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn fixed_cow_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_fixed_cow_array_map()
    }

    #[inline(always)]
    pub unsafe fn fixed_double_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_fixed_double_array_map()
    }

    #[inline(always)]
    pub unsafe fn flags_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_flags_string()
    }

    #[inline(always)]
    pub unsafe fn floor_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_floor_string()
    }

    #[inline(always)]
    pub unsafe fn for_in_enumerator_holder_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_for_in_enumerator_holder_map()
    }

    #[inline(always)]
    pub unsafe fn foreign_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_foreign_map() }

    #[inline(always)]
    pub unsafe fn format_matcher_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_format_matcher_string()
    }

    #[inline(always)]
    pub unsafe fn format_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_format_string()
    }

    #[inline(always)]
    pub unsafe fn four_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_four_string()
    }

    #[inline(always)]
    pub unsafe fn fraction_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_fraction_string()
    }

    #[inline(always)]
    pub unsafe fn fractional_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_fractional_digits_string()
    }

    #[inline(always)]
    pub unsafe fn fractional_second_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_fractional_second_digits_string()
    }

    #[inline(always)]
    pub unsafe fn fractional_second_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_fractional_second_string()
    }

    #[inline(always)]
    pub unsafe fn free_space_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_free_space_map() }

    #[inline(always)]
    pub unsafe fn from_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_from_string()
    }

    #[inline(always)]
    pub unsafe fn frozen_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_frozen_symbol()
    }

    #[inline(always)]
    pub unsafe fn full_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_full_string()
    }

    #[inline(always)]
    pub unsafe fn function_native_code_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_function_native_code_string()
    }

    #[inline(always)]
    pub unsafe fn function_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_function_string_2()
    }

    #[inline(always)]
    pub unsafe fn function_template_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_function_template_info_map()
    }

    #[inline(always)]
    pub unsafe fn function_template_rare_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_function_template_rare_data_map()
    }

    #[inline(always)]
    pub unsafe fn function_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_function_to_string()
    }

    #[inline(always)]
    pub unsafe fn g_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_g_string_2()
    }

    #[inline(always)]
    pub unsafe fn get_offset_nanoseconds_for_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_get_offset_nanoseconds_for_string()
    }

    #[inline(always)]
    pub unsafe fn get_own_property_descriptor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_get_own_property_descriptor_string()
    }

    #[inline(always)]
    pub unsafe fn get_possible_instants_for_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_get_possible_instants_for_string()
    }

    #[inline(always)]
    pub unsafe fn get_prototype_of_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_get_prototype_of_string()
    }

    #[inline(always)]
    pub unsafe fn get_time_zone_transition_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_get_time_zone_transition_string()
    }

    #[inline(always)]
    pub unsafe fn get_space_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_get_space_string()
    }

    #[inline(always)]
    pub unsafe fn get_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_get_string()
    }

    #[inline(always)]
    pub unsafe fn global_this_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_global_this_string()
    }

    #[inline(always)]
    pub unsafe fn global_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_global_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn global_property_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_global_property_cell_map()
    }

    #[inline(always)]
    pub unsafe fn global_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_global_string()
    }

    #[inline(always)]
    pub unsafe fn global_this_binding_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        self.unchecked_global_this_binding_scope_info()
    }

    #[inline(always)]
    pub unsafe fn granularity_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_granularity_string()
    }

    #[inline(always)]
    pub unsafe fn grapheme_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_grapheme_string()
    }

    #[inline(always)]
    pub unsafe fn greater_than_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_greater_than_string()
    }

    #[inline(always)]
    pub unsafe fn group_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_group_string()
    }

    #[inline(always)]
    pub unsafe fn groups_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_groups_string()
    }

    #[inline(always)]
    pub unsafe fn growable_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_growable_string()
    }

    #[inline(always)]
    pub unsafe fn h11_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_h11_string()
    }

    #[inline(always)]
    pub unsafe fn h12_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_h12_string()
    }

    #[inline(always)]
    pub unsafe fn h23_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_h23_string()
    }

    #[inline(always)]
    pub unsafe fn h24_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_h24_string()
    }

    #[inline(always)]
    pub unsafe fn h_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_h_string_2()
    }

    #[inline(always)]
    pub unsafe fn half_ceil_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_half_ceil_string()
    }

    #[inline(always)]
    pub unsafe fn half_even_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_half_even_string()
    }

    #[inline(always)]
    pub unsafe fn half_expand_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_half_expand_string()
    }

    #[inline(always)]
    pub unsafe fn half_floor_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_half_floor_string()
    }

    #[inline(always)]
    pub unsafe fn half_trunc_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_half_trunc_string()
    }

    #[inline(always)]
    pub unsafe fn has_indices_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_has_indices_string()
    }

    #[inline(always)]
    pub unsafe fn has_instance_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_has_instance_symbol()
    }

    #[inline(always)]
    pub unsafe fn has_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_has_string()
    }

    #[inline(always)]
    pub unsafe fn hash_seed(self) -> TaggedReadOnly<ReadOnly<HashSeedWrapper>, Tagged<HashSeedWrapper>> {
        self.unchecked_hash_seed()
    }

    #[inline(always)]
    pub unsafe fn hash_seed_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_hash_seed_wrapper_map()
    }

    #[inline(always)]
    pub unsafe fn hash_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_hash_string()
    }

    #[inline(always)]
    pub unsafe fn hash_table_hole_value(self) -> TaggedReadOnly<ReadOnly<HashTableHole>, Tagged<HashTableHole>> {
        self.unchecked_hash_table_hole_value()
    }

    #[inline(always)]
    pub unsafe fn hash_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_hash_table_map() }

    #[inline(always)]
    pub unsafe fn heap_number_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_heap_number_map()
    }

    #[inline(always)]
    pub unsafe fn hole_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_hole_map() }

    #[inline(always)]
    pub unsafe fn hole_nan_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        self.unchecked_hole_nan_value()
    }

    #[inline(always)]
    pub unsafe fn hour12_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_hour12_string()
    }

    #[inline(always)]
    pub unsafe fn hour_cycle_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_hour_cycle_string()
    }

    #[inline(always)]
    pub unsafe fn hour_cycles_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_hour_cycles_string()
    }

    #[inline(always)]
    pub unsafe fn hour_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_hour_string()
    }

    #[inline(always)]
    pub unsafe fn hours_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_hours_display_string()
    }

    #[inline(always)]
    pub unsafe fn hours_in_day_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_hours_in_day_string()
    }

    #[inline(always)]
    pub unsafe fn hours_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_hours_string()
    }

    #[inline(always)]
    pub unsafe fn i_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_i_string_2()
    }

    #[inline(always)]
    pub unsafe fn id_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_id_string()
    }

    #[inline(always)]
    pub unsafe fn ideo_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ideo_string()
    }

    #[inline(always)]
    pub unsafe fn ignore_case_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ignore_case_string()
    }

    #[inline(always)]
    pub unsafe fn ignore_punctuation_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ignore_punctuation_string()
    }

    #[inline(always)]
    pub unsafe fn illegal_access_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_illegal_access_string()
    }

    #[inline(always)]
    pub unsafe fn illegal_argument_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_illegal_argument_string()
    }

    #[inline(always)]
    pub unsafe fn immutable_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_immutable_string()
    }

    #[inline(always)]
    pub unsafe fn in_leap_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_in_leap_year_string()
    }

    #[inline(always)]
    pub unsafe fn index_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_index_string()
    }

    #[inline(always)]
    pub unsafe fn indices_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_indices_string()
    }

    #[inline(always)]
    pub unsafe fn infinity_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_infinity_string_2()
    }

    #[inline(always)]
    pub unsafe fn infinity_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        self.unchecked_infinity_value()
    }

    #[inline(always)]
    pub unsafe fn input_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_input_string()
    }

    #[inline(always)]
    pub unsafe fn instance_members_initializer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_instance_members_initializer_string()
    }

    #[inline(always)]
    pub unsafe fn instruction_stream_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_instruction_stream_map()
    }

    #[inline(always)]
    pub unsafe fn integer_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_integer_string()
    }

    #[inline(always)]
    pub unsafe fn interceptor_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_interceptor_info_map()
    }

    #[inline(always)]
    pub unsafe fn internalized_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_internalized_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn internalized_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_internalized_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn interpreter_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_interpreter_data_map()
    }

    #[inline(always)]
    pub unsafe fn interpreter_trampoline_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_interpreter_trampoline_symbol()
    }

    #[inline(always)]
    pub unsafe fn intl_fallback_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_intl_fallback_symbol()
    }

    #[inline(always)]
    pub unsafe fn invalid_prototype_validity_cell(self) -> TaggedReadOnly<ReadOnly<Cell>, Tagged<Cell>> {
        self.unchecked_invalid_prototype_validity_cell()
    }

    #[inline(always)]
    pub unsafe fn ir_regexp_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_ir_regexp_data_map()
    }

    #[inline(always)]
    pub unsafe fn is_extensible_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_is_extensible_string()
    }

    #[inline(always)]
    pub unsafe fn is_word_like_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_is_word_like_string()
    }

    #[inline(always)]
    pub unsafe fn is_concat_spreadable_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_is_concat_spreadable_symbol()
    }

    #[inline(always)]
    pub unsafe fn iso8601_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iso8601_string()
    }

    #[inline(always)]
    pub unsafe fn iso_day_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iso_day_string()
    }

    #[inline(always)]
    pub unsafe fn iso_hour_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iso_hour_string()
    }

    #[inline(always)]
    pub unsafe fn iso_microsecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iso_microsecond_string()
    }

    #[inline(always)]
    pub unsafe fn iso_millisecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iso_millisecond_string()
    }

    #[inline(always)]
    pub unsafe fn iso_minute_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iso_minute_string()
    }

    #[inline(always)]
    pub unsafe fn iso_month_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iso_month_string()
    }

    #[inline(always)]
    pub unsafe fn iso_nanosecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iso_nanosecond_string()
    }

    #[inline(always)]
    pub unsafe fn iso_second_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iso_second_string()
    }

    #[inline(always)]
    pub unsafe fn iso_year_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_iso_year_string()
    }

    #[inline(always)]
    pub unsafe fn iterator_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_iterator_symbol()
    }

    #[inline(always)]
    pub unsafe fn j_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_j_string_2()
    }

    #[inline(always)]
    pub unsafe fn js_memory_estimate_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_js_memory_estimate_string()
    }

    #[inline(always)]
    pub unsafe fn js_memory_range_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_js_memory_range_string()
    }

    #[inline(always)]
    pub unsafe fn k_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_k_string_2()
    }

    #[inline(always)]
    pub unsafe fn kana_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_kana_string()
    }

    #[inline(always)]
    pub unsafe fn keys_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_keys_string()
    }

    #[inline(always)]
    pub unsafe fn l_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_l_string_2()
    }

    #[inline(always)]
    pub unsafe fn language_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_language_display_string()
    }

    #[inline(always)]
    pub unsafe fn language_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_language_string()
    }

    #[inline(always)]
    pub unsafe fn largest_unit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_largest_unit_string()
    }

    #[inline(always)]
    pub unsafe fn last_index_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_last_index_string()
    }

    #[inline(always)]
    pub unsafe fn last_chunk_handling_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_last_chunk_handling_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_80_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_80_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_81_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_81_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_82_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_82_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_83_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_83_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_84_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_84_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_85_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_85_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_86_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_86_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_87_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_87_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_88_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_88_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_89_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_89_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_8a_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_8a_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_8b_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_8b_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_8c_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_8c_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_8d_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_8d_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_8e_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_8e_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_8f_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_8f_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_90_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_90_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_91_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_91_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_92_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_92_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_93_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_93_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_94_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_94_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_95_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_95_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_96_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_96_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_97_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_97_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_98_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_98_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_99_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_99_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_9a_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_9a_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_9b_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_9b_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_9c_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_9c_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_9d_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_9d_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_9e_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_9e_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_9f_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_9f_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_a0_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_a0_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_a1_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_a1_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_a2_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_a2_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_a3_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_a3_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_a4_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_a4_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_a5_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_a5_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_a6_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_a6_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_a7_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_a7_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_a8_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_a8_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_a9_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_a9_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_aa_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_aa_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ab_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ab_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ac_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ac_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ad_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ad_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ae_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ae_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_af_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_af_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_b0_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_b0_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_b1_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_b1_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_b2_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_b2_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_b3_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_b3_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_b4_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_b4_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_b5_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_b5_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_b6_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_b6_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_b7_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_b7_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_b8_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_b8_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_b9_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_b9_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ba_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ba_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_bb_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_bb_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_bc_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_bc_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_bd_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_bd_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_be_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_be_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_bf_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_bf_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_c0_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_c0_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_c1_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_c1_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_c2_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_c2_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_c3_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_c3_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_c4_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_c4_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_c5_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_c5_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_c6_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_c6_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_c7_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_c7_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_c8_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_c8_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_c9_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_c9_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ca_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ca_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_cb_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_cb_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_cc_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_cc_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_cd_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_cd_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ce_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ce_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_cf_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_cf_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_d0_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_d0_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_d1_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_d1_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_d2_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_d2_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_d3_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_d3_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_d4_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_d4_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_d5_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_d5_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_d6_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_d6_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_d7_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_d7_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_d8_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_d8_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_d9_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_d9_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_da_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_da_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_db_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_db_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_dc_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_dc_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_dd_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_dd_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_de_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_de_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_df_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_df_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_e0_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_e0_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_e1_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_e1_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_e2_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_e2_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_e3_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_e3_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_e4_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_e4_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_e5_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_e5_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_e6_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_e6_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_e7_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_e7_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_e8_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_e8_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_e9_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_e9_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ea_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ea_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_eb_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_eb_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ec_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ec_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ed_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ed_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ee_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ee_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ef_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ef_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_f0_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_f0_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_f1_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_f1_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_f2_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_f2_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_f3_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_f3_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_f4_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_f4_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_f5_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_f5_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_f6_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_f6_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_f7_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_f7_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_f8_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_f8_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_f9_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_f9_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_fa_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_fa_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_fb_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_fb_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_fc_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_fc_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_fd_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_fd_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_fe_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_fe_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_ff_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_latin1_ff_string()
    }

    #[inline(always)]
    pub unsafe fn length_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_length_string()
    }

    #[inline(always)]
    pub unsafe fn less_precision_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_less_precision_string()
    }

    #[inline(always)]
    pub unsafe fn less_than_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_less_than_string()
    }

    #[inline(always)]
    pub unsafe fn let_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_let_string()
    }

    #[inline(always)]
    pub unsafe fn letter_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_letter_string()
    }

    #[inline(always)]
    pub unsafe fn line_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_line_string()
    }

    #[inline(always)]
    pub unsafe fn linear_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_linear_string()
    }

    #[inline(always)]
    pub unsafe fn list_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_list_string()
    }

    #[inline(always)]
    pub unsafe fn literal_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_literal_string()
    }

    #[inline(always)]
    pub unsafe fn load_handler1_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_load_handler1_map()
    }

    #[inline(always)]
    pub unsafe fn load_handler2_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_load_handler2_map()
    }

    #[inline(always)]
    pub unsafe fn load_handler3_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_load_handler3_map()
    }

    #[inline(always)]
    pub unsafe fn load_handler4_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_load_handler4_map()
    }

    #[inline(always)]
    pub unsafe fn load_handler5_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_load_handler5_map()
    }

    #[inline(always)]
    pub unsafe fn locale_matcher_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_locale_matcher_string()
    }

    #[inline(always)]
    pub unsafe fn locale_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_locale_string()
    }

    #[inline(always)]
    pub unsafe fn long_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_long_string()
    }

    #[inline(always)]
    pub unsafe fn loose_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_loose_string()
    }

    #[inline(always)]
    pub unsafe fn lower_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_lower_string()
    }

    #[inline(always)]
    pub unsafe fn ltr_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ltr_string()
    }

    #[inline(always)]
    pub unsafe fn m_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_m_string_2()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn many_closures_cell(self) -> TaggedReadOnly<ReadOnly<FeedbackCell>, Tagged<FeedbackCell>> {
        self.unchecked_many_closures_cell()
    }

    #[inline(always)]
    pub unsafe fn many_closures_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_many_closures_cell_map()
    }

    #[inline(always)]
    pub unsafe fn match_all_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_match_all_symbol()
    }

    #[inline(always)]
    pub unsafe fn match_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_match_symbol()
    }

    #[inline(always)]
    pub unsafe fn max_byte_length_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_max_byte_length_string()
    }

    #[inline(always)]
    pub unsafe fn max_safe_integer(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        self.unchecked_max_safe_integer()
    }

    #[inline(always)]
    pub unsafe fn max_uint_32(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        self.unchecked_max_uint_32()
    }

    #[inline(always)]
    pub unsafe fn maximum_fraction_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_maximum_fraction_digits_string()
    }

    #[inline(always)]
    pub unsafe fn maximum_significant_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_maximum_significant_digits_string()
    }

    #[inline(always)]
    pub unsafe fn medium_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_medium_string()
    }

    #[inline(always)]
    pub unsafe fn mega_dom_handler_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_mega_dom_handler_map()
    }

    #[inline(always)]
    pub unsafe fn mega_dom_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_mega_dom_symbol()
    }

    #[inline(always)]
    pub unsafe fn megamorphic_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_megamorphic_symbol()
    }

    #[inline(always)]
    pub unsafe fn merge_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_merge_fields_string()
    }

    #[inline(always)]
    pub unsafe fn message_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_message_object_map()
    }

    #[inline(always)]
    pub unsafe fn message_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_message_string()
    }

    #[inline(always)]
    pub unsafe fn meta_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_meta_map() }

    #[inline(always)]
    pub unsafe fn meta_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_meta_string()
    }

    #[inline(always)]
    pub unsafe fn microsecond_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_microsecond_string()
    }

    #[inline(always)]
    pub unsafe fn microseconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_microseconds_display_string()
    }

    #[inline(always)]
    pub unsafe fn microseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_microseconds_string()
    }

    #[inline(always)]
    pub unsafe fn millisecond_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_millisecond_string()
    }

    #[inline(always)]
    pub unsafe fn milliseconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_milliseconds_display_string()
    }

    #[inline(always)]
    pub unsafe fn milliseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_milliseconds_string()
    }

    #[inline(always)]
    pub unsafe fn min2_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_min2_string()
    }

    #[inline(always)]
    pub unsafe fn minimal_days_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minimal_days_string()
    }

    #[inline(always)]
    pub unsafe fn minimum_fraction_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minimum_fraction_digits_string()
    }

    #[inline(always)]
    pub unsafe fn minimum_integer_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minimum_integer_digits_string()
    }

    #[inline(always)]
    pub unsafe fn minimum_significant_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minimum_significant_digits_string()
    }

    #[inline(always)]
    pub unsafe fn minus_sign_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minus_sign_string()
    }

    #[inline(always)]
    pub unsafe fn minus_0(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minus_0()
    }

    #[inline(always)]
    pub unsafe fn minus_infinity_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minus_infinity_string()
    }

    #[inline(always)]
    pub unsafe fn minus_infinity_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        self.unchecked_minus_infinity_value()
    }

    #[inline(always)]
    pub unsafe fn minus_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minus_string()
    }

    #[inline(always)]
    pub unsafe fn minus_zero_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        self.unchecked_minus_zero_value()
    }

    #[inline(always)]
    pub unsafe fn minute_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minute_string()
    }

    #[inline(always)]
    pub unsafe fn minutes_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minutes_display_string()
    }

    #[inline(always)]
    pub unsafe fn minutes_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_minutes_string()
    }

    #[inline(always)]
    pub unsafe fn module_info_entry_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_module_info_entry_map()
    }

    #[inline(always)]
    pub unsafe fn module_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_module_info_map()
    }

    #[inline(always)]
    pub unsafe fn module_request_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_module_request_map()
    }

    #[inline(always)]
    pub unsafe fn month_code_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_month_code_string()
    }

    #[inline(always)]
    pub unsafe fn month_day_from_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_month_day_from_fields_string()
    }

    #[inline(always)]
    pub unsafe fn month_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_month_string()
    }

    #[inline(always)]
    pub unsafe fn months_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_months_display_string()
    }

    #[inline(always)]
    pub unsafe fn months_in_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_months_in_year_string()
    }

    #[inline(always)]
    pub unsafe fn months_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_months_string()
    }

    #[inline(always)]
    pub unsafe fn more_precision_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_more_precision_string()
    }

    #[inline(always)]
    pub unsafe fn multiline_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_multiline_string()
    }

    #[inline(always)]
    pub unsafe fn n_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_n_string_2()
    }

    #[inline(always)]
    pub unsafe fn name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_name_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn name_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_name_string()
    }

    #[inline(always)]
    pub unsafe fn name_to_index_hash_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_name_to_index_hash_table_map()
    }

    #[inline(always)]
    pub unsafe fn nan_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_nan_string_2()
    }

    #[inline(always)]
    pub unsafe fn nan_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        self.unchecked_nan_value()
    }

    #[inline(always)]
    pub unsafe fn nanosecond_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_nanosecond_string()
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_nanoseconds_display_string()
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_nanoseconds_string()
    }

    #[inline(always)]
    pub unsafe fn narrow_symbol_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_narrow_symbol_string()
    }

    #[inline(always)]
    pub unsafe fn narrow_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_narrow_string()
    }

    #[inline(always)]
    pub unsafe fn native_context_index_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_native_context_index_symbol()
    }

    #[inline(always)]
    pub unsafe fn native_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        self.unchecked_native_scope_info()
    }

    #[inline(always)]
    pub unsafe fn native_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_native_string()
    }

    #[inline(always)]
    pub unsafe fn negative_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_negative_string()
    }

    #[inline(always)]
    pub unsafe fn never_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_never_string()
    }

    #[inline(always)]
    pub unsafe fn next_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_next_string()
    }

    #[inline(always)]
    pub unsafe fn nine_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_nine_string()
    }

    #[inline(always)]
    pub unsafe fn no_closures_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_no_closures_cell_map()
    }

    #[inline(always)]
    pub unsafe fn none_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_none_string()
    }

    #[inline(always)]
    pub unsafe fn nonextensible_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_nonextensible_symbol()
    }

    #[inline(always)]
    pub unsafe fn noop_indexed_interceptor_info(
        self,
    ) -> TaggedReadOnly<ReadOnly<InterceptorInfo>, Tagged<InterceptorInfo>> {
        self.unchecked_noop_indexed_interceptor_info()
    }

    #[inline(always)]
    pub unsafe fn noop_named_interceptor_info(
        self,
    ) -> TaggedReadOnly<ReadOnly<InterceptorInfo>, Tagged<InterceptorInfo>> {
        self.unchecked_noop_named_interceptor_info()
    }

    #[inline(always)]
    pub unsafe fn normal_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_normal_string()
    }

    #[inline(always)]
    pub unsafe fn not_equal_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_not_equal_string()
    }

    #[inline(always)]
    pub unsafe fn not_mapped_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_not_mapped_symbol()
    }

    #[inline(always)]
    pub unsafe fn notation_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_notation_string()
    }

    #[inline(always)]
    pub unsafe fn null_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_null_map() }

    #[inline(always)]
    pub unsafe fn null_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_null_string()
    }

    #[inline(always)]
    pub unsafe fn null_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_null_to_string()
    }

    #[inline(always)]
    pub unsafe fn null_value(self) -> TaggedReadOnly<ReadOnly<Null>, Tagged<Null>> { self.unchecked_null_value() }

    #[inline(always)]
    pub unsafe fn number_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_number_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn number_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_number_string_2()
    }

    #[inline(always)]
    pub unsafe fn number_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_number_to_string()
    }

    #[inline(always)]
    pub unsafe fn numbering_system_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_numbering_system_string()
    }

    #[inline(always)]
    pub unsafe fn numbering_systems_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_numbering_systems_string()
    }

    #[inline(always)]
    pub unsafe fn numeric_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_numeric_string()
    }

    #[inline(always)]
    pub unsafe fn o_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_o_string_2()
    }

    #[inline(always)]
    pub unsafe fn object_boilerplate_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_object_boilerplate_description_map()
    }

    #[inline(always)]
    pub unsafe fn object_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_object_string_2()
    }

    #[inline(always)]
    pub unsafe fn object_template_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_object_template_info_map()
    }

    #[inline(always)]
    pub unsafe fn object_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_object_to_string()
    }

    #[inline(always)]
    pub unsafe fn offset_nanoseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_offset_nanoseconds_string()
    }

    #[inline(always)]
    pub unsafe fn offset_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_offset_string()
    }

    #[inline(always)]
    pub unsafe fn ok_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ok_string()
    }

    #[inline(always)]
    pub unsafe fn on_heap_basic_block_profiler_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_on_heap_basic_block_profiler_data_map()
    }

    #[inline(always)]
    pub unsafe fn one_closure_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_one_closure_cell_map()
    }

    #[inline(always)]
    pub unsafe fn one_pointer_filler_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_one_pointer_filler_map()
    }

    #[inline(always)]
    pub unsafe fn one_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_one_string()
    }

    #[inline(always)]
    pub unsafe fn open_brace_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_open_brace_string()
    }

    #[inline(always)]
    pub unsafe fn open_bracket_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_open_bracket_string()
    }

    #[inline(always)]
    pub unsafe fn open_parenthesis_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_open_parenthesis_string()
    }

    #[inline(always)]
    pub unsafe fn optimized_out(self) -> TaggedReadOnly<ReadOnly<OptimizedOut>, Tagged<OptimizedOut>> {
        self.unchecked_optimized_out()
    }

    #[inline(always)]
    pub unsafe fn ordered_hash_map_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_ordered_hash_map_map()
    }

    #[inline(always)]
    pub unsafe fn ordered_hash_set_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_ordered_hash_set_map()
    }

    #[inline(always)]
    pub unsafe fn ordered_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_ordered_name_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn ordinal_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_ordinal_string()
    }

    #[inline(always)]
    pub unsafe fn other_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_other_string()
    }

    #[inline(always)]
    pub unsafe fn overflow_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_overflow_string()
    }

    #[inline(always)]
    pub unsafe fn own_keys_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_own_keys_string()
    }

    #[inline(always)]
    pub unsafe fn p_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_p_string_2()
    }

    #[inline(always)]
    pub unsafe fn percent_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_percent_sign_string()
    }

    #[inline(always)]
    pub unsafe fn percent_sign_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_percent_sign_string_2()
    }

    #[inline(always)]
    pub unsafe fn percent_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_percent_string()
    }

    #[inline(always)]
    pub unsafe fn pipe_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_pipe_string()
    }

    #[inline(always)]
    pub unsafe fn plain_date_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_plain_date_string()
    }

    #[inline(always)]
    pub unsafe fn plain_time_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_plain_time_string()
    }

    #[inline(always)]
    pub unsafe fn plus_sign_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_plus_sign_string()
    }

    #[inline(always)]
    pub unsafe fn plus_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_plus_string()
    }

    #[inline(always)]
    pub unsafe fn position_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_position_string()
    }

    #[inline(always)]
    pub unsafe fn preallocated_number_string_table(self) -> TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> {
        self.unchecked_preallocated_number_string_table()
    }

    #[inline(always)]
    pub unsafe fn preparse_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_preparse_data_map()
    }

    #[inline(always)]
    pub unsafe fn prevent_extensions_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_prevent_extensions_string()
    }

    #[inline(always)]
    pub unsafe fn private_constructor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_private_constructor_string()
    }

    #[inline(always)]
    pub unsafe fn promise_awaited_by_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_promise_awaited_by_symbol()
    }

    #[inline(always)]
    pub unsafe fn promise_capability_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_promise_capability_map()
    }

    #[inline(always)]
    pub unsafe fn promise_debug_message_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_promise_debug_message_symbol()
    }

    #[inline(always)]
    pub unsafe fn promise_forwarding_handler_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_promise_forwarding_handler_symbol()
    }

    #[inline(always)]
    pub unsafe fn promise_fulfill_reaction_job_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_promise_fulfill_reaction_job_task_map()
    }

    #[inline(always)]
    pub unsafe fn promise_handled_by_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_promise_handled_by_symbol()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn promise_hole_value(self) -> TaggedReadOnly<ReadOnly<PromiseHole>, Tagged<PromiseHole>> {
        self.unchecked_promise_hole_value()
    }

    #[inline(always)]
    pub unsafe fn promise_reaction_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_promise_reaction_map()
    }

    #[inline(always)]
    pub unsafe fn promise_reject_reaction_job_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_promise_reject_reaction_job_task_map()
    }

    #[inline(always)]
    pub unsafe fn promise_resolve_thenable_job_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_promise_resolve_thenable_job_task_map()
    }

    #[inline(always)]
    pub unsafe fn promise_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_promise_string_2()
    }

    #[inline(always)]
    pub unsafe fn property_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_property_array_map()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn property_cell_hole_value(
        self,
    ) -> TaggedReadOnly<ReadOnly<PropertyCellHole>, Tagged<PropertyCellHole>> {
        self.unchecked_property_cell_hole_value()
    }

    #[inline(always)]
    pub unsafe fn property_descriptor_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_property_descriptor_object_map()
    }

    #[inline(always)]
    pub unsafe fn protected_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_protected_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn protected_weak_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_protected_weak_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn proto_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_proto_string()
    }

    #[inline(always)]
    pub unsafe fn prototype_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_prototype_info_map()
    }

    #[inline(always)]
    pub unsafe fn prototype_shared_closure_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_prototype_shared_closure_info_map()
    }

    #[inline(always)]
    pub unsafe fn prototype_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_prototype_string()
    }

    #[inline(always)]
    pub unsafe fn proxy_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_proxy_string_2()
    }

    #[inline(always)]
    pub unsafe fn q_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_q_string_2()
    }

    #[inline(always)]
    pub unsafe fn quarter_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_quarter_string()
    }

    #[inline(always)]
    pub unsafe fn query_colon_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_query_colon_string()
    }

    #[inline(always)]
    pub unsafe fn question_mark_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_question_mark_string()
    }

    #[inline(always)]
    pub unsafe fn r_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_r_string_2()
    }

    #[inline(always)]
    pub unsafe fn raw_json_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_raw_json_string()
    }

    #[inline(always)]
    pub unsafe fn raw_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_raw_string()
    }

    #[inline(always)]
    pub unsafe fn read_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_read_string()
    }

    #[inline(always)]
    pub unsafe fn regexp_boilerplate_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_regexp_boilerplate_description_map()
    }

    #[inline(always)]
    pub unsafe fn regexp_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_regexp_data_map()
    }

    #[inline(always)]
    pub unsafe fn regexp_data_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_regexp_data_wrapper_map()
    }

    #[inline(always)]
    pub unsafe fn regexp_match_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_regexp_match_info_map()
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_input_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_regexp_result_regexp_input_symbol()
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_last_index_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_regexp_result_regexp_last_index_symbol()
    }

    #[inline(always)]
    pub unsafe fn regexp_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_regexp_to_string()
    }

    #[inline(always)]
    pub unsafe fn region_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_region_string()
    }

    #[inline(always)]
    pub unsafe fn registered_symbol_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_registered_symbol_table_map()
    }

    #[inline(always)]
    pub unsafe fn reject_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_reject_string()
    }

    #[inline(always)]
    pub unsafe fn related_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_related_year_string()
    }

    #[inline(always)]
    pub unsafe fn relative_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_relative_to_string()
    }

    #[inline(always)]
    pub unsafe fn replace_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_replace_symbol()
    }

    #[inline(always)]
    pub unsafe fn resizable_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_resizable_string()
    }

    #[inline(always)]
    pub unsafe fn resolve_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_resolve_string()
    }

    #[inline(always)]
    pub unsafe fn return_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_return_string()
    }

    #[inline(always)]
    pub unsafe fn revoke_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_revoke_string()
    }

    #[inline(always)]
    pub unsafe fn rounding_increment_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_rounding_increment_string()
    }

    #[inline(always)]
    pub unsafe fn rounding_mode_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_rounding_mode_string()
    }

    #[inline(always)]
    pub unsafe fn rounding_priority_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_rounding_priority_string()
    }

    #[inline(always)]
    pub unsafe fn rtl_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_rtl_string()
    }

    #[inline(always)]
    pub unsafe fn s_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_s_string_2()
    }

    #[inline(always)]
    pub unsafe fn scientific_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_scientific_string()
    }

    #[inline(always)]
    pub unsafe fn scope_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_scope_info_map() }

    #[inline(always)]
    pub unsafe fn script_context_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_script_context_table_map()
    }

    #[inline(always)]
    pub unsafe fn script_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_script_map() }

    #[inline(always)]
    pub unsafe fn script_or_module_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_script_or_module_map()
    }

    #[inline(always)]
    pub unsafe fn script_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_script_string_2()
    }

    #[inline(always)]
    pub unsafe fn sealed_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_sealed_symbol()
    }

    #[inline(always)]
    pub unsafe fn search_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_search_symbol()
    }

    #[inline(always)]
    pub unsafe fn second_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_second_string()
    }

    #[inline(always)]
    pub unsafe fn seconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_seconds_display_string()
    }

    #[inline(always)]
    pub unsafe fn seconds_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_seconds_string()
    }

    #[inline(always)]
    pub unsafe fn segment_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_segment_string()
    }

    #[inline(always)]
    pub unsafe fn self_reference_marker(
        self,
    ) -> TaggedReadOnly<ReadOnly<SelfReferenceMarker>, Tagged<SelfReferenceMarker>> {
        self.unchecked_self_reference_marker()
    }

    #[inline(always)]
    pub unsafe fn semicolon_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_semicolon_string()
    }

    #[inline(always)]
    pub unsafe fn sensitivity_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_sensitivity_string()
    }

    #[inline(always)]
    pub unsafe fn sentence_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_sentence_string()
    }

    #[inline(always)]
    pub unsafe fn sep_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_sep_string()
    }

    #[inline(always)]
    pub unsafe fn seq_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_seq_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn seq_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_seq_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn set_prototype_of_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_set_prototype_of_string()
    }

    #[inline(always)]
    pub unsafe fn set_space_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_set_space_string()
    }

    #[inline(always)]
    pub unsafe fn set_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_set_string_2()
    }

    #[inline(always)]
    pub unsafe fn seven_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_seven_string()
    }

    #[inline(always)]
    pub unsafe fn shadow_realm_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        self.unchecked_shadow_realm_scope_info()
    }

    #[inline(always)]
    pub unsafe fn shared_external_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_shared_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_external_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_shared_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_function_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_shared_function_info_map()
    }

    #[inline(always)]
    pub unsafe fn shared_function_info_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_shared_function_info_wrapper_map()
    }

    #[inline(always)]
    pub unsafe fn shared_seq_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_shared_seq_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_seq_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_shared_seq_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_shared_string()
    }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_shared_uncached_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_shared_uncached_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn short_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_short_string()
    }

    #[inline(always)]
    pub unsafe fn sign_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_sign_display_string()
    }

    #[inline(always)]
    pub unsafe fn sign_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_sign_string()
    }

    #[inline(always)]
    pub unsafe fn simple_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_simple_name_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn simple_number_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_simple_number_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn single_quote_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_single_quote_string()
    }

    #[inline(always)]
    pub unsafe fn six_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_six_string()
    }

    #[inline(always)]
    pub unsafe fn size_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_size_string()
    }

    #[inline(always)]
    pub unsafe fn slash_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_slash_string()
    }

    #[inline(always)]
    pub unsafe fn sliced_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_sliced_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn sliced_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_sliced_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn sloppy_arguments_elements_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_sloppy_arguments_elements_map()
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_map_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_small_ordered_hash_map_map()
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_set_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_small_ordered_hash_set_map()
    }

    #[inline(always)]
    pub unsafe fn small_ordered_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_small_ordered_name_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn smallest_unit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_smallest_unit_string()
    }

    #[inline(always)]
    pub unsafe fn smi_max_value_plus_one(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        self.unchecked_smi_max_value_plus_one()
    }

    #[inline(always)]
    pub unsafe fn smi_min_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        self.unchecked_smi_min_value()
    }

    #[inline(always)]
    pub unsafe fn sort_state_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_sort_state_map() }

    #[inline(always)]
    pub unsafe fn source_text_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_source_text_string()
    }

    #[inline(always)]
    pub unsafe fn source_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_source_string()
    }

    #[inline(always)]
    pub unsafe fn source_text_module_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_source_text_module_map()
    }

    #[inline(always)]
    pub unsafe fn space_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_space_string()
    }

    #[inline(always)]
    pub unsafe fn species_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_species_symbol()
    }

    #[inline(always)]
    pub unsafe fn split_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_split_symbol()
    }

    #[inline(always)]
    pub unsafe fn stack_trace_limit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_stack_trace_limit_string()
    }

    #[inline(always)]
    pub unsafe fn stack_frame_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_stack_frame_info_map()
    }

    #[inline(always)]
    pub unsafe fn stack_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_stack_string()
    }

    #[inline(always)]
    pub unsafe fn stack_trace_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_stack_trace_info_map()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn stale_register(self) -> TaggedReadOnly<ReadOnly<StaleRegister>, Tagged<StaleRegister>> {
        self.unchecked_stale_register()
    }

    #[inline(always)]
    pub unsafe fn standard_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_standard_string()
    }

    #[inline(always)]
    pub unsafe fn start_range_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_start_range_string()
    }

    #[inline(always)]
    pub unsafe fn static_initializer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_static_initializer_string()
    }

    #[inline(always)]
    pub unsafe fn sticky_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_sticky_string()
    }

    #[inline(always)]
    pub unsafe fn store_handler0_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_store_handler0_map()
    }

    #[inline(always)]
    pub unsafe fn store_handler1_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_store_handler1_map()
    }

    #[inline(always)]
    pub unsafe fn store_handler2_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_store_handler2_map()
    }

    #[inline(always)]
    pub unsafe fn store_handler3_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_store_handler3_map()
    }

    #[inline(always)]
    pub unsafe fn strict_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_strict_string()
    }

    #[inline(always)]
    pub unsafe fn string_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_string_string_2()
    }

    #[inline(always)]
    pub unsafe fn string_to_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_string_to_string()
    }

    #[inline(always)]
    pub unsafe fn strip_if_integer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_strip_if_integer_string()
    }

    #[inline(always)]
    pub unsafe fn style_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_style_string()
    }

    #[inline(always)]
    pub unsafe fn suppressed_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_suppressed_string()
    }

    #[inline(always)]
    pub unsafe fn swiss_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_swiss_name_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn symbol_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_symbol_map() }

    #[inline(always)]
    pub unsafe fn symbol_species_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_symbol_species_string_2()
    }

    #[inline(always)]
    pub unsafe fn symbol_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_symbol_string_2()
    }

    #[inline(always)]
    pub unsafe fn synthetic_module_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_synthetic_module_map()
    }

    #[inline(always)]
    pub unsafe fn t_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_t_string_2()
    }

    #[inline(always)]
    pub unsafe fn target_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_target_string()
    }

    #[inline(always)]
    pub unsafe fn tdz_hole_value(self) -> TaggedReadOnly<ReadOnly<TdzHole>, Tagged<TdzHole>> {
        self.unchecked_tdz_hole_value()
    }

    #[inline(always)]
    pub unsafe fn template_literal_function_literal_id_symbol(
        self,
    ) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_template_literal_function_literal_id_symbol()
    }

    #[inline(always)]
    pub unsafe fn template_literal_slot_id_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_template_literal_slot_id_symbol()
    }

    #[inline(always)]
    pub unsafe fn template_object_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_template_object_description_map()
    }

    #[inline(always)]
    pub unsafe fn term_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_term_string()
    }

    #[inline(always)]
    pub unsafe fn termination_exception(
        self,
    ) -> TaggedReadOnly<ReadOnly<TerminationException>, Tagged<TerminationException>> {
        self.unchecked_termination_exception()
    }

    #[inline(always)]
    pub unsafe fn text_info_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_text_info_string()
    }

    #[inline(always)]
    pub unsafe fn the_hole_value(self) -> TaggedReadOnly<ReadOnly<TheHole>, Tagged<TheHole>> {
        self.unchecked_the_hole_value()
    }

    #[inline(always)]
    pub unsafe fn then_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_then_string()
    }

    #[inline(always)]
    pub unsafe fn thin_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_thin_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn thin_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_thin_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn this_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_this_string()
    }

    #[inline(always)]
    pub unsafe fn three_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_three_string()
    }

    #[inline(always)]
    pub unsafe fn throw_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_throw_string()
    }

    #[inline(always)]
    pub unsafe fn tilde_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_tilde_string()
    }

    #[inline(always)]
    pub unsafe fn time_style_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_time_style_string()
    }

    #[inline(always)]
    pub unsafe fn time_zone_id_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_time_zone_id_string()
    }

    #[inline(always)]
    pub unsafe fn time_zone_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_time_zone_name_string()
    }

    #[inline(always)]
    pub unsafe fn time_zone_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_time_zone_string()
    }

    #[inline(always)]
    pub unsafe fn time_zones_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_time_zones_string()
    }

    #[inline(always)]
    pub unsafe fn timed_out_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_timed_out_string()
    }

    #[inline(always)]
    pub unsafe fn to_json_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_to_json_string()
    }

    #[inline(always)]
    pub unsafe fn to_string_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_to_string_string()
    }

    #[inline(always)]
    pub unsafe fn to_primitive_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_to_primitive_symbol()
    }

    #[inline(always)]
    pub unsafe fn to_string_tag_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_to_string_tag_symbol()
    }

    #[inline(always)]
    pub unsafe fn total_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_total_string()
    }

    #[inline(always)]
    pub unsafe fn trailing_zero_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_trailing_zero_display_string()
    }

    #[inline(always)]
    pub unsafe fn transition_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_transition_array_map()
    }

    #[inline(always)]
    pub unsafe fn true_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_true_string()
    }

    #[inline(always)]
    pub unsafe fn true_value(self) -> TaggedReadOnly<ReadOnly<True>, Tagged<True>> { self.unchecked_true_value() }

    #[inline(always)]
    pub unsafe fn trunc_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_trunc_string()
    }

    #[inline(always)]
    pub unsafe fn trusted_byte_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_trusted_byte_array_map()
    }

    #[inline(always)]
    pub unsafe fn trusted_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_trusted_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn trusted_foreign_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_trusted_foreign_map()
    }

    #[inline(always)]
    pub unsafe fn trusted_weak_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_trusted_weak_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn tuple2_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_tuple2_map() }

    #[inline(always)]
    pub unsafe fn turbofan_bitset_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turbofan_bitset_type_map()
    }

    #[inline(always)]
    pub unsafe fn turbofan_heap_constant_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turbofan_heap_constant_type_map()
    }

    #[inline(always)]
    pub unsafe fn turbofan_other_number_constant_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turbofan_other_number_constant_type_map()
    }

    #[inline(always)]
    pub unsafe fn turbofan_range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turbofan_range_type_map()
    }

    #[inline(always)]
    pub unsafe fn turbofan_union_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turbofan_union_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_float64range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turboshaft_float64range_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_float64set_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turboshaft_float64set_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turboshaft_word32range_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32set_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turboshaft_word32set_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turboshaft_word64range_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64set_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_turboshaft_word64set_type_map()
    }

    #[inline(always)]
    pub unsafe fn two_digit_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_two_digit_string()
    }

    #[inline(always)]
    pub unsafe fn two_pointer_filler_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_two_pointer_filler_map()
    }

    #[inline(always)]
    pub unsafe fn two_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_two_string()
    }

    #[inline(always)]
    pub unsafe fn type_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_type_string()
    }

    #[inline(always)]
    pub unsafe fn u_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_u_string_2()
    }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_one_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_uncached_external_internalized_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_two_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_uncached_external_internalized_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn uncached_external_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_uncached_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn uncached_external_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_uncached_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn unchecked_a_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::A_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_aggregate_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::AggregateError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Arguments_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::ArrayBuffer_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::ArrayIterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_b_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::B_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint64_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::BigInt64Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::BigInt_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_big_uint64_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::BigUint64Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Boolean_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_c_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::C_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_compile_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::CompileError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_d_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::D_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Date_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_deferred_module_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Deferred_Module_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_e_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::E_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Error_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_eval_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::EvalError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_f_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::F_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_finalization_registry_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::FinalizationRegistry_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_float16_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Float16Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_float32_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Float32Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_float64_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Float64Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_prototype_apply_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Function_prototype_apply_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_prototype_call_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Function_prototype_call_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Function_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_g_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::G_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_generator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Generator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_h_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::H_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_i_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::I_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Infinity_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_int16_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Int16Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_int32_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Int32Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_int8_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Int8Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_invalid_date_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Invalid_Date_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Iterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_j_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::J_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_k_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::K_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_l_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::L_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_link_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::LinkError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_m_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::M_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_map_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::MapIterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_map_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Map_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Module_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::NFC_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::NFD_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfkc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::NFKC_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfkd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::NFKD_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_n_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::N_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::NaN_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Number_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_o_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::O_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_prototype_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Object_prototype_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Object_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_p_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::P_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Promise_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_proxy_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Proxy_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_q_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Q_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_r_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::R_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_range_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::RangeError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_reference_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::ReferenceError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_reflect_get_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::ReflectGet_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_reflect_has_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::ReflectHas_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::RegExp_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_resizable_array_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::ResizableArrayBuffer_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_runtime_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::RuntimeError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_s_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::S_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Script_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_segment_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::SegmentIterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_segments_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Segments_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::SetIterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Set_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shadow_realm_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::ShadowRealm_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_array_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::SharedArrayBuffer_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::String_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_suppressed_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::SuppressedError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_suspend_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::SuspendError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Symbol_iterator_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_match_all_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Symbol_match_all_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_replace_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Symbol_replace_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_species_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Symbol_species_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_split_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Symbol_split_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Symbol_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_syntax_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::SyntaxError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_t_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::T_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_type_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::TypeError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_typed_array_length_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::TypedArrayLength_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uri_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::URIError_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_utc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::UTC_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_u_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::U_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint16_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Uint16Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint32_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Uint32Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint8_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Uint8Array_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint8_clamped_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Uint8ClampedArray_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_v_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::V_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_w_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::W_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_map_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::WeakMap_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_ref_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::WeakRef_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_set_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::WeakSet_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_web_assembly_exception_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::WebAssemblyException_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_web_assembly_module_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::WebAssemblyModule_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_x_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::X_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_y_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Y_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_z_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Z_string),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_a_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KaString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_access_check_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::AccessCheckInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accessor_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::AccessorInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accessor_pair_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::AccessorPairMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accounting_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KaccountingString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_add_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KaddString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_adopt_text_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KadoptTextString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_aliased_arguments_entry_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::AliasedArgumentsEntryMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_allocation_site_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::AllocationSiteMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_alphabet_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KalphabetString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_always_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KalwaysString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ampersand_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KampersandString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_anonymous_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KanonymousString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_apply_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KapplyString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_approximately_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KapproximatelySignString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_marker(
        self,
    ) -> TaggedReadOnly<ReadOnly<ArgumentsMarker>, Tagged<ArgumentsMarker>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ArgumentsMarker>, Tagged<ArgumentsMarker>>>(
            self.object_at(RootIndex::ArgumentsMarker),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KargumentsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KargumentsToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_boilerplate_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::ArrayBoilerplateDescriptionMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_buffer_wasm_memory_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KarrayBufferWasmMemorySymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_list_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ArrayListMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KarrayToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_as_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ack_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiAckString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_bel_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiBelString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_bs_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiBsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_can_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiCanString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_cr_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiCrString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiDc1String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiDc2String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiDc3String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiDc4String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_del_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiDelString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dle_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiDleString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_em_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiEmString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_enq_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiEnqString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_eot_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiEotString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_esc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiEscString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_etb_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiEtbString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_etx_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiEtxString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ff_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiFfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_fs_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiFsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_gs_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiGsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ht_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiHtString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_lf_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiLfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_nak_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiNakString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_nul_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiNulString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_rs_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiRsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_si_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiSiString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_so_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiSoString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_soh_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiSohString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_stx_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiStxString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_sub_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiSubString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_syn_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiSynString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_us_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiUsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_vt_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasciiVtString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_assert_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KassertString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_asterisk_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasteriskString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_dispose_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KasyncDisposeSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_generator_request_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::AsyncGeneratorRequestMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_iterator_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KasyncIteratorSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_resume_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::AsyncResumeTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KasyncString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_at_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KatSignString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_atom_regexp_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::AtomRegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_auto_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KautoString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_b_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_backslash_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbackslashString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_backtick_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbacktickString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_base_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbaseNameString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_basic_block_counters_marker(
        self,
    ) -> TaggedReadOnly<ReadOnly<BasicBlockCountersMarker>, Tagged<BasicBlockCountersMarker>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<BasicBlockCountersMarker>, Tagged<BasicBlockCountersMarker>>>(
            self.object_at(RootIndex::BasicBlockCountersMarker),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::BigIntMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbigintString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_bind_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbindString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_blank_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KblankString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::BooleanMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbooleanString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbooleanToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_bound__string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KboundString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_type_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbreakTypeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_point_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::BreakPointInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_point_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::BreakPointMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbufferString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ByteArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_length_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbyteLengthString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_offset_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KbyteOffsetString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_bytecode_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::BytecodeArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bytecode_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::BytecodeWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_c_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendar_id_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcalendarIdString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendar_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcalendarNameString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendar_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcalendarString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendars_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcalendarsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_call_site_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::CallSiteInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_call_site_info_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KcallSiteInfoSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_callable_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::CallableTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callback_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::CallbackTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callee_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcalleeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_caller_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcallerString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_cardinal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcardinalString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_caret_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcaretString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_case_first_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcaseFirstString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_cause_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcauseString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ceil_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KceilString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::CellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_character_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcharacterString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_boilerplate_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ClassBoilerplateMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_fields_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KclassFieldsSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_positions_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ClassPositionsMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_positions_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KclassPositionsSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_brace_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcloseBraceString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_bracket_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcloseBracketString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_parenthesis_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcloseParenthesisString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_closure_feedback_cell_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::ClosureFeedbackCellArrayMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::CodeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcodeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::CodeWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_collation_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcollationString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_collations_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcollationsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_colon_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcolonString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_column_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcolumnString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_comma_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcommaString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_compact_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcompactDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_compact_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcompactString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_compare_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcompareString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_computed_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcomputedString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_configurable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KconfigurableString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_conjunction_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KconjunctionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_cons_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ConsOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cons_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ConsTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_console_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KconsoleString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_constrain_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KconstrainString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_construct_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KconstructString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_constructor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KconstructorString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_context_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ContextCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_coverage_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::CoverageInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cpp_gc_managed_base_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::CppGCManagedBaseMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cpp_heap_external_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::CppHeapExternalMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_currency_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcurrencyDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_currency_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcurrencySignString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_currency_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcurrencyString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_current_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KcurrentString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_d_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_add_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdateAddString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_from_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdateFromFieldsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_style_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdateStyleString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_time_field_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdateTimeFieldString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_until_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdateUntilString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdateToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_of_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdayOfWeekString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_of_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdayOfYearString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_period_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdayPeriodString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdaysDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_in_month_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdaysInMonthString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_in_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdaysInWeekString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_in_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdaysInYearString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdaysString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_debug_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::DebugInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_debug_script_scope_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::DebugScriptScopeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_decimal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdecimalString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_default_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdefaultString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_defer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdeferString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_define_property_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdefinePropertyString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_delete_property_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdeletePropertyString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_descriptor_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::DescriptorArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_detached_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdetachedString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_detached_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KdetachedSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dialect_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdialectString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dictionary_template_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::DictionaryTemplateInfoMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_digital_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdigitalString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_direction_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdirectionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_disambiguation_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdisambiguationString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_disjunction_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdisjunctionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dispose_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KdisposeSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_disposed_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdisposedString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dollar_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdollarString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_done_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdoneString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_all_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotAllString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_brand_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotBrandString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_catch_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotCatchString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_default_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotDefaultString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_for_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotForString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_generator_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotGeneratorObjectString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_home_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotHomeObjectString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_new_target_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotNewTargetString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_repl_result_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotReplResultString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_result_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotResultString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_static_home_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotStaticHomeObjectString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_switch_tag_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotSwitchTagString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_this_function_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdotThisFunctionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_double_quotes_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KdoubleQuotesString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_double_string_cache_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::DoubleStringCacheMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_e_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_eight_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KeightString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_element_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KelementString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_elements_transition_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KelementsTransitionSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_embedder_data_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::EmbedderDataArrayMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_array_boilerplate_description(
        self,
    ) -> TaggedReadOnly<ReadOnly<ArrayBoilerplateDescription>, Tagged<ArrayBoilerplateDescription>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ArrayBoilerplateDescription>, Tagged<ArrayBoilerplateDescription>>>(
            self.object_at(RootIndex::EmptyArrayBoilerplateDescription),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_array_list(self) -> TaggedReadOnly<ReadOnly<ArrayList>, Tagged<ArrayList>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ArrayList>, Tagged<ArrayList>>>(
            self.object_at(RootIndex::EmptyArrayList),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_byte_array(self) -> TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>>>(
            self.object_at(RootIndex::EmptyByteArray),
        )
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_closure_feedback_cell_array(
        self,
    ) -> TaggedReadOnly<ReadOnly<ClosureFeedbackCellArray>, Tagged<ClosureFeedbackCellArray>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ClosureFeedbackCellArray>, Tagged<ClosureFeedbackCellArray>>>(
            self.object_at(RootIndex::EmptyClosureFeedbackCellArray),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_descriptor_array(
        self,
    ) -> TaggedReadOnly<ReadOnly<DescriptorArray>, Tagged<DescriptorArray>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<DescriptorArray>, Tagged<DescriptorArray>>>(
            self.object_at(RootIndex::EmptyDescriptorArray),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_enum_cache(self) -> TaggedReadOnly<ReadOnly<EnumCache>, Tagged<EnumCache>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<EnumCache>, Tagged<EnumCache>>>(
            self.object_at(RootIndex::EmptyEnumCache),
        )
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_feedback_metadata(
        self,
    ) -> TaggedReadOnly<ReadOnly<FeedbackMetadata>, Tagged<FeedbackMetadata>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<FeedbackMetadata>, Tagged<FeedbackMetadata>>>(
            self.object_at(RootIndex::EmptyFeedbackMetadata),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_fixed_array(self) -> TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>>(
            self.object_at(RootIndex::EmptyFixedArray),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_function_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>>>(
            self.object_at(RootIndex::EmptyFunctionScopeInfo),
        )
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_object_boilerplate_description(
        self,
    ) -> TaggedReadOnly<ReadOnly<ObjectBoilerplateDescription>, Tagged<ObjectBoilerplateDescription>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ObjectBoilerplateDescription>, Tagged<ObjectBoilerplateDescription>>>(
            self.object_at(RootIndex::EmptyObjectBoilerplateDescription),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_hash_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<OrderedHashMap>, Tagged<OrderedHashMap>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<OrderedHashMap>, Tagged<OrderedHashMap>>>(
            self.object_at(RootIndex::EmptyOrderedHashMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_hash_set(
        self,
    ) -> TaggedReadOnly<ReadOnly<OrderedHashSet>, Tagged<OrderedHashSet>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<OrderedHashSet>, Tagged<OrderedHashSet>>>(
            self.object_at(RootIndex::EmptyOrderedHashSet),
        )
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_property_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<OrderedNameDictionary>, Tagged<OrderedNameDictionary>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<OrderedNameDictionary>, Tagged<OrderedNameDictionary>>>(
            self.object_at(RootIndex::EmptyOrderedPropertyDictionary),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_property_array(
        self,
    ) -> TaggedReadOnly<ReadOnly<PropertyArray>, Tagged<PropertyArray>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<PropertyArray>, Tagged<PropertyArray>>>(
            self.object_at(RootIndex::EmptyPropertyArray),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_property_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<NameDictionary>, Tagged<NameDictionary>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<NameDictionary>, Tagged<NameDictionary>>>(
            self.object_at(RootIndex::EmptyPropertyDictionary),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>>>(
            self.object_at(RootIndex::EmptyScopeInfo),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_slow_element_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<NumberDictionary>, Tagged<NumberDictionary>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<NumberDictionary>, Tagged<NumberDictionary>>>(
            self.object_at(RootIndex::EmptySlowElementDictionary),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KemptyString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_swiss_property_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<SwissNameDictionary>, Tagged<SwissNameDictionary>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<SwissNameDictionary>, Tagged<SwissNameDictionary>>>(
            self.object_at(RootIndex::EmptySwissPropertyDictionary),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_symbol_table(
        self,
    ) -> TaggedReadOnly<ReadOnly<RegisteredSymbolTable>, Tagged<RegisteredSymbolTable>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<RegisteredSymbolTable>, Tagged<RegisteredSymbolTable>>>(
            self.object_at(RootIndex::EmptySymbolTable),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_weak_array_list(
        self,
    ) -> TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>>(
            self.object_at(RootIndex::EmptyWeakArrayList),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_weak_fixed_array(
        self,
    ) -> TaggedReadOnly<ReadOnly<WeakFixedArray>, Tagged<WeakFixedArray>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<WeakFixedArray>, Tagged<WeakFixedArray>>>(
            self.object_at(RootIndex::EmptyWeakFixedArray),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_end_range_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KendRangeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_engineering_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KengineeringString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_enum_cache_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::EnumCacheMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_enumerable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KenumerableString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ephemeron_hash_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::EphemeronHashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_epoch_milliseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KepochMillisecondsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_epoch_nanoseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KepochNanosecondsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_equals_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KequalsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_era_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KeraYearString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_era_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KeraString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_end_pos_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KerrorEndPosSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_message_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KerrorMessageSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_script_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KerrorScriptSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_stack_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ErrorStackDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_stack_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KerrorStackSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_start_pos_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KerrorStartPosSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KerrorString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KerrorToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_errors_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KerrorsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_eval_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KevalString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_except_zero_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KexceptZeroString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exception(self) -> TaggedReadOnly<ReadOnly<ExceptionHole>, Tagged<ExceptionHole>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ExceptionHole>, Tagged<ExceptionHole>>>(
            self.object_at(RootIndex::Exception),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exception_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KexceptionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exclamation_mark_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KexclamationMarkString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exec_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KexecString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_expand_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KexpandString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponent_integer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KexponentIntegerString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponent_minus_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KexponentMinusSignString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponent_separator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KexponentSeparatorString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_internalized_one_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::ExternalInternalizedOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_internalized_two_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::ExternalInternalizedTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ExternalMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::ExternalOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::ExternalTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_f_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_fallback_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfallbackString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_false_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfalseString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_false_value(self) -> TaggedReadOnly<ReadOnly<False>, Tagged<False>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<False>, Tagged<False>>>(self.object_at(RootIndex::FalseValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_feedback_metadata_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::FeedbackMetadataArrayMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_feedback_vector_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::FeedbackVectorMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfieldsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_first_day_of_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfirstDayOfWeekString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_first_day_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfirstDayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_first_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfirstString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_five_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfiveString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::FixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_cow_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::FixedCOWArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_double_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::FixedDoubleArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_flags_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KflagsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_floor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfloorString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_for_in_enumerator_holder_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::ForInEnumeratorHolderMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_foreign_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ForeignMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_format_matcher_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KformatMatcherString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_format_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KformatString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_four_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfourString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_fraction_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfractionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractional_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfractionalDigitsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractional_second_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfractionalSecondDigitsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractional_second_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfractionalSecondString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_free_space_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::FreeSpaceMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_from_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfromString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_frozen_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KfrozenSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_full_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfullString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_native_code_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfunctionNativeCodeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfunctionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_template_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::FunctionTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_template_rare_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::FunctionTemplateRareDataMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KfunctionToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_g_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_offset_nanoseconds_for_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgetOffsetNanosecondsForString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_own_property_descriptor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgetOwnPropertyDescriptorString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_possible_instants_for_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgetPossibleInstantsForString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_prototype_of_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgetPrototypeOfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_time_zone_transition_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgetTimeZoneTransitionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_space_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgetSpaceString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgetString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_this_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KglobalThisString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::GlobalDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_property_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::GlobalPropertyCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KglobalString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_this_binding_scope_info(
        self,
    ) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>>>(
            self.object_at(RootIndex::GlobalThisBindingScopeInfo),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_granularity_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgranularityString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_grapheme_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgraphemeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_greater_than_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgreaterThanString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_group_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgroupString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_groups_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgroupsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_growable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KgrowableString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_h11_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Kh11String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_h12_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Kh12String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_h23_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Kh23String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_h24_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Kh24String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_h_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_ceil_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhalfCeilString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_even_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhalfEvenString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_expand_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhalfExpandString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_floor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhalfFloorString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_trunc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhalfTruncString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_indices_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhasIndicesString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_instance_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KhasInstanceSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhasString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_seed(self) -> TaggedReadOnly<ReadOnly<HashSeedWrapper>, Tagged<HashSeedWrapper>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HashSeedWrapper>, Tagged<HashSeedWrapper>>>(
            self.object_at(RootIndex::HashSeed),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_seed_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::HashSeedWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhashString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_table_hole_value(
        self,
    ) -> TaggedReadOnly<ReadOnly<HashTableHole>, Tagged<HashTableHole>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HashTableHole>, Tagged<HashTableHole>>>(
            self.object_at(RootIndex::HashTableHoleValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::HashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_heap_number_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::HeapNumberMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hole_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::HoleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hole_nan_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>>(
            self.object_at(RootIndex::HoleNanValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour12_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Khour12String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour_cycle_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhourCycleString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour_cycles_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhourCyclesString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhourString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hours_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhoursDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hours_in_day_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhoursInDayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_hours_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KhoursString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_i_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KiString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_id_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KidString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ideo_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KideoString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ignore_case_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KignoreCaseString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ignore_punctuation_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KignorePunctuationString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_illegal_access_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KillegalAccessString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_illegal_argument_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KillegalArgumentString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_immutable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KimmutableString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_in_leap_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KinLeapYearString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_index_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KindexString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_indices_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KindicesString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KinfinityString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>>(
            self.object_at(RootIndex::InfinityValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_input_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KinputString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_instance_members_initializer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KinstanceMembersInitializerString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_instruction_stream_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::InstructionStreamMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_integer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KintegerString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_interceptor_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::InterceptorInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_internalized_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::InternalizedOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_internalized_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::InternalizedTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_interpreter_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::InterpreterDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_interpreter_trampoline_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KinterpreterTrampolineSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_intl_fallback_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KintlFallbackSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_invalid_prototype_validity_cell(self) -> TaggedReadOnly<ReadOnly<Cell>, Tagged<Cell>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Cell>, Tagged<Cell>>>(
            self.object_at(RootIndex::InvalidPrototypeValidityCell),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ir_regexp_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::IrRegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_is_extensible_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisExtensibleString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_is_word_like_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisWordLikeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_is_concat_spreadable_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KisConcatSpreadableSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso8601_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Kiso8601String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_day_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisoDayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_hour_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisoHourString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_microsecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisoMicrosecondString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_millisecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisoMillisecondString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_minute_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisoMinuteString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_month_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisoMonthString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_nanosecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisoNanosecondString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_second_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisoSecondString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KisoYearString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_iterator_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KiteratorSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_j_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KjString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_js_memory_estimate_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KjsMemoryEstimateString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_js_memory_range_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KjsMemoryRangeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_k_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KkString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_kana_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KkanaString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_keys_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KkeysString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_l_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_language_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlanguageDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_language_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlanguageString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_largest_unit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlargestUnitString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_last_index_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlastIndexString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_last_chunk_handling_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlastChunkHandlingString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_80_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_80String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_81_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_81String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_82_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_82String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_83_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_83String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_84_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_84String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_85_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_85String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_86_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_86String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_87_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_87String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_88_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_88String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_89_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_89String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8a_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_8aString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8b_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_8bString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8c_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_8cString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8d_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_8dString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8e_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_8eString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8f_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_8fString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_90_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_90String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_91_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_91String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_92_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_92String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_93_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_93String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_94_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_94String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_95_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_95String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_96_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_96String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_97_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_97String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_98_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_98String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_99_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_99String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9a_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_9aString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9b_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_9bString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9c_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_9cString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9d_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_9dString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9e_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_9eString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9f_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1_9fString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1A0String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1A1String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1A2String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1A3String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1A4String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1A5String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1A6String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1A7String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1A8String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1A9String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_aa_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1AaString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ab_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1AbString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ac_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1AcString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ad_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1AdString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ae_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1AeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_af_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1AfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1B0String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1B1String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1B2String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1B3String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1B4String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1B5String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1B6String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1B7String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1B8String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1B9String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ba_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1BaString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bb_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1BbString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1BcString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1BdString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_be_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1BeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bf_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1BfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1C0String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1C1String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1C2String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1C3String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1C4String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1C5String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1C6String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1C7String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1C8String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1C9String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ca_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1CaString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cb_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1CbString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1CcString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1CdString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ce_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1CeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cf_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1CfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1D0String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1D1String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1D2String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1D3String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1D4String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1D5String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1D6String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1D7String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1D8String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1D9String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_da_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1DaString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_db_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1DbString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_dc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1DcString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_dd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1DdString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_de_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1DeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_df_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1DfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1E0String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1E1String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1E2String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1E3String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1E4String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1E5String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1E6String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1E7String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1E8String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1E9String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ea_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1EaString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_eb_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1EbString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ec_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1EcString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ed_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1EdString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ee_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1EeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ef_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1EfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1F0String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1F1String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1F2String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1F3String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1F4String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1F5String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1F6String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1F7String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1F8String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1F9String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fa_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1FaString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fb_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1FbString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1FcString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1FdString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fe_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1FeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ff_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Klatin1FfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_length_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlengthString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_less_precision_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlessPrecisionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_less_than_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlessThanString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_let_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KletString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_letter_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KletterString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_line_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlineString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_linear_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlinearString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_list_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlistString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_literal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KliteralString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler1_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::LoadHandler1Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler2_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::LoadHandler2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler3_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::LoadHandler3Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler4_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::LoadHandler4Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler5_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::LoadHandler5Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_locale_matcher_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlocaleMatcherString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_locale_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlocaleString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_long_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlongString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_loose_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlooseString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_lower_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KlowerString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ltr_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KltrString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_m_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmString),
        )
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_many_closures_cell(self) -> TaggedReadOnly<ReadOnly<FeedbackCell>, Tagged<FeedbackCell>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<FeedbackCell>, Tagged<FeedbackCell>>>(
            self.object_at(RootIndex::ManyClosuresCell),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_many_closures_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ManyClosuresCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_match_all_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KmatchAllSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_match_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KmatchSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_byte_length_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmaxByteLengthString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_safe_integer(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>>(
            self.object_at(RootIndex::MaxSafeInteger),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_uint_32(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>>(self.object_at(RootIndex::MaxUInt32))
    }

    #[inline(always)]
    pub unsafe fn unchecked_maximum_fraction_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmaximumFractionDigitsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_maximum_significant_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmaximumSignificantDigitsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_medium_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmediumString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_mega_dom_handler_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::MegaDomHandlerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_mega_dom_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KmegaDomSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_megamorphic_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KmegamorphicSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_merge_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmergeFieldsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_message_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::JSMessageObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_message_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmessageString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_meta_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::MetaMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_meta_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmetaString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_microsecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmicrosecondString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_microseconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmicrosecondsDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_microseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmicrosecondsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_millisecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmillisecondString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_milliseconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmillisecondsDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_milliseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmillisecondsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_min2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Kmin2String),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimal_days_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KminimalDaysString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimum_fraction_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KminimumFractionDigitsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimum_integer_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KminimumIntegerDigitsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimum_significant_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KminimumSignificantDigitsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KminusSignString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_0(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::Kminus0),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_infinity_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KminusInfinityString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_infinity_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>>(
            self.object_at(RootIndex::MinusInfinityValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KminusString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_zero_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>>(
            self.object_at(RootIndex::MinusZeroValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minute_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KminuteString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minutes_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KminutesDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_minutes_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KminutesString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_info_entry_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SourceTextModuleInfoEntryMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ModuleInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_request_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ModuleRequestMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_month_code_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmonthCodeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_month_day_from_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmonthDayFromFieldsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_month_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmonthString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_months_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmonthsDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_months_in_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmonthsInYearString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_months_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmonthsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_more_precision_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmorePrecisionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_multiline_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KmultilineString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_n_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::NameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnameString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_to_index_hash_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::NameToIndexHashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnanString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>>(self.object_at(RootIndex::NanValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanosecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnanosecondString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanoseconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnanosecondsDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanoseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnanosecondsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_narrow_symbol_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnarrowSymbolString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_narrow_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnarrowString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_context_index_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KnativeContextIndexSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>>>(
            self.object_at(RootIndex::NativeScopeInfo),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnativeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_negative_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnegativeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_never_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KneverString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_next_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnextString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nine_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnineString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_no_closures_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::NoClosuresCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_none_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnoneString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_nonextensible_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KnonextensibleSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_noop_indexed_interceptor_info(
        self,
    ) -> TaggedReadOnly<ReadOnly<InterceptorInfo>, Tagged<InterceptorInfo>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InterceptorInfo>, Tagged<InterceptorInfo>>>(
            self.object_at(RootIndex::NoOpIndexedInterceptorInfo),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_noop_named_interceptor_info(
        self,
    ) -> TaggedReadOnly<ReadOnly<InterceptorInfo>, Tagged<InterceptorInfo>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InterceptorInfo>, Tagged<InterceptorInfo>>>(
            self.object_at(RootIndex::NoOpNamedInterceptorInfo),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_normal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnormalString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_not_equal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnotEqualString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_not_mapped_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KnotMappedSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_notation_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnotationString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::NullMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnullString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnullToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_value(self) -> TaggedReadOnly<ReadOnly<Null>, Tagged<Null>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>>(self.object_at(RootIndex::NullValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::NumberDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnumberString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnumberToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_numbering_system_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnumberingSystemString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_numbering_systems_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnumberingSystemsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_numeric_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KnumericString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_o_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KoString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_boilerplate_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::ObjectBoilerplateDescriptionMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KobjectString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_template_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ObjectTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KobjectToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_offset_nanoseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KoffsetNanosecondsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_offset_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KoffsetString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ok_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KokString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_on_heap_basic_block_profiler_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::OnHeapBasicBlockProfilerDataMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_closure_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::OneClosureCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_pointer_filler_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::OnePointerFillerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KoneString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_brace_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KopenBraceString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_bracket_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KopenBracketString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_parenthesis_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KopenParenthesisString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_optimized_out(self) -> TaggedReadOnly<ReadOnly<OptimizedOut>, Tagged<OptimizedOut>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<OptimizedOut>, Tagged<OptimizedOut>>>(
            self.object_at(RootIndex::OptimizedOut),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_hash_map_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::OrderedHashMapMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_hash_set_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::OrderedHashSetMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::OrderedNameDictionaryMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordinal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KordinalString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_other_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KotherString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_overflow_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KoverflowString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_own_keys_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KownKeysString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_p_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KpString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KpercentSignString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_sign_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KpercentSignString_),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KpercentString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_pipe_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KpipeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_plain_date_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KplainDateString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_plain_time_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KplainTimeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_plus_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KplusSignString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_plus_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KplusString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_position_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KpositionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_preallocated_number_string_table(
        self,
    ) -> TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>>(
            self.object_at(RootIndex::PreallocatedNumberStringTable),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_preparse_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::PreparseDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prevent_extensions_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KpreventExtensionsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_private_constructor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KprivateConstructorString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_awaited_by_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KpromiseAwaitedBySymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_capability_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::PromiseCapabilityMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_debug_message_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KpromiseDebugMessageSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_forwarding_handler_symbol(
        self,
    ) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KpromiseForwardingHandlerSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_fulfill_reaction_job_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::PromiseFulfillReactionJobTaskMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_handled_by_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KpromiseHandledBySymbol),
        )
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_promise_hole_value(self) -> TaggedReadOnly<ReadOnly<PromiseHole>, Tagged<PromiseHole>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<PromiseHole>, Tagged<PromiseHole>>>(
            self.object_at(RootIndex::PromiseHoleValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_reaction_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::PromiseReactionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_reject_reaction_job_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::PromiseRejectReactionJobTaskMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_resolve_thenable_job_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::PromiseResolveThenableJobTaskMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KpromiseString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_property_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::PropertyArrayMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_property_cell_hole_value(
        self,
    ) -> TaggedReadOnly<ReadOnly<PropertyCellHole>, Tagged<PropertyCellHole>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<PropertyCellHole>, Tagged<PropertyCellHole>>>(
            self.object_at(RootIndex::PropertyCellHoleValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_property_descriptor_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::PropertyDescriptorObjectMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_protected_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ProtectedFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_protected_weak_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::ProtectedWeakFixedArrayMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_proto_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KprotoString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::PrototypeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_shared_closure_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::PrototypeSharedClosureInfoMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KprototypeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_proxy_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KproxyString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_q_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KqString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_quarter_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KquarterString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_query_colon_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KqueryColonString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_question_mark_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KquestionMarkString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_r_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KrString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_raw_json_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KrawJsonString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_raw_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KrawString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_read_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KreadString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_boilerplate_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::RegExpBoilerplateDescriptionMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::RegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_data_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::RegExpDataWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_match_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::RegExpMatchInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_result_regexp_input_symbol(
        self,
    ) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KregexpResultRegexpInputSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_result_regexp_last_index_symbol(
        self,
    ) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KregexpResultRegexpLastIndexSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KregexpToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_region_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KregionString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_registered_symbol_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::RegisteredSymbolTableMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_reject_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KrejectString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_related_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KrelatedYearString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_relative_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KrelativeToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_replace_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KreplaceSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_resizable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KresizableString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_resolve_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KresolveString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_return_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KreturnString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_revoke_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KrevokeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_rounding_increment_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KroundingIncrementString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_rounding_mode_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KroundingModeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_rounding_priority_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KroundingPriorityString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_rtl_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KrtlString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_s_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_scientific_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KscientificString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_scope_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ScopeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_context_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ScriptContextTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ScriptMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_or_module_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ScriptOrModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KscriptString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sealed_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KsealedSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_search_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KsearchSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_second_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsecondString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_seconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsecondsDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_seconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsecondsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_segment_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsegmentString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_self_reference_marker(
        self,
    ) -> TaggedReadOnly<ReadOnly<SelfReferenceMarker>, Tagged<SelfReferenceMarker>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<SelfReferenceMarker>, Tagged<SelfReferenceMarker>>>(
            self.object_at(RootIndex::SelfReferenceMarker),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_semicolon_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsemicolonString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sensitivity_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsensitivityString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sentence_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsentenceString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sep_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsepString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_seq_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SeqOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seq_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SeqTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_prototype_of_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsetPrototypeOfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_space_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsetSpaceString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsetString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_seven_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsevenString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shadow_realm_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>>>(
            self.object_at(RootIndex::ShadowRealmScopeInfo),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_external_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SharedExternalOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_external_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SharedExternalTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_function_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SharedFunctionInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_function_info_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SharedFunctionInfoWrapperMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_seq_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SharedSeqOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_seq_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SharedSeqTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsharedString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_uncached_external_one_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SharedUncachedExternalOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_uncached_external_two_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SharedUncachedExternalTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_short_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KshortString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sign_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsignDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsignString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_simple_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SimpleNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_simple_number_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SimpleNumberDictionaryMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_single_quote_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsingleQuoteString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_six_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsixString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_size_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsizeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_slash_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KslashString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sliced_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SlicedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sliced_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SlicedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sloppy_arguments_elements_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SloppyArgumentsElementsMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_hash_map_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SmallOrderedHashMapMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_hash_set_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SmallOrderedHashSetMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::SmallOrderedNameDictionaryMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_smallest_unit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsmallestUnitString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_smi_max_value_plus_one(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>>(
            self.object_at(RootIndex::SmiMaxValuePlusOne),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_smi_min_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>>(
            self.object_at(RootIndex::SmiMinValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sort_state_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SortStateMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_text_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsourceTextString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsourceString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_text_module_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SourceTextModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_space_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KspaceString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_species_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KspeciesSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_split_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(self.object_at(RootIndex::KsplitSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_trace_limit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstackTraceLimitString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_frame_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::StackFrameInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstackString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_trace_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::StackTraceInfoMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_stale_register(self) -> TaggedReadOnly<ReadOnly<StaleRegister>, Tagged<StaleRegister>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<StaleRegister>, Tagged<StaleRegister>>>(
            self.object_at(RootIndex::StaleRegister),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_standard_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstandardString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_start_range_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstartRangeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_static_initializer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstaticInitializerString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_sticky_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstickyString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler0_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::StoreHandler0Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler1_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::StoreHandler1Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler2_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::StoreHandler2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler3_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::StoreHandler3Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_strict_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstrictString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstringString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstringToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_strip_if_integer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstripIfIntegerString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_style_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KstyleString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_suppressed_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsuppressedString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_swiss_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SwissNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SymbolMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_species_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsymbolSpeciesString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KsymbolString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_synthetic_module_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::SyntheticModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_t_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_target_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtargetString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_tdz_hole_value(self) -> TaggedReadOnly<ReadOnly<TdzHole>, Tagged<TdzHole>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<TdzHole>, Tagged<TdzHole>>>(self.object_at(RootIndex::TdzHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_literal_function_literal_id_symbol(
        self,
    ) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KtemplateLiteralFunctionLiteralIdSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_literal_slot_id_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KtemplateLiteralSlotIdSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_object_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::TemplateObjectDescriptionMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_term_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtermString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_termination_exception(
        self,
    ) -> TaggedReadOnly<ReadOnly<TerminationException>, Tagged<TerminationException>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<TerminationException>, Tagged<TerminationException>>>(
            self.object_at(RootIndex::TerminationException),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_text_info_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtextInfoString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_the_hole_value(self) -> TaggedReadOnly<ReadOnly<TheHole>, Tagged<TheHole>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<TheHole>, Tagged<TheHole>>>(self.object_at(RootIndex::TheHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_then_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KthenString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_thin_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ThinOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_thin_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::ThinTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_this_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KthisString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_three_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KthreeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_throw_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KthrowString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_tilde_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtildeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_style_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtimeStyleString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zone_id_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtimeZoneIdString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zone_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtimeZoneNameString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zone_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtimeZoneString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zones_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtimeZonesString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_timed_out_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtimedOutString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_json_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtoJSONString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_string_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtoStringString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_primitive_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KtoPrimitiveSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_string_tag_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KtoStringTagSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_total_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtotalString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_trailing_zero_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtrailingZeroDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_transition_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::TransitionArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_true_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtrueString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_true_value(self) -> TaggedReadOnly<ReadOnly<True>, Tagged<True>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<True>, Tagged<True>>>(self.object_at(RootIndex::TrueValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trunc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtruncString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_byte_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::TrustedByteArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::TrustedFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_foreign_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::TrustedForeignMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_weak_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::TrustedWeakFixedArrayMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_tuple2_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::Tuple2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_bitset_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::TurbofanBitsetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_heap_constant_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::TurbofanHeapConstantTypeMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_other_number_constant_type_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::TurbofanOtherNumberConstantTypeMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::TurbofanRangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_union_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::TurbofanUnionTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_float64range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::TurboshaftFloat64RangeTypeMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_float64set_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::TurboshaftFloat64SetTypeMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word32range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::TurboshaftWord32RangeTypeMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word32set_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::TurboshaftWord32SetTypeMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word64range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::TurboshaftWord64RangeTypeMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word64set_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::TurboshaftWord64SetTypeMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_digit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtwoDigitString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_pointer_filler_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::TwoPointerFillerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtwoString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_type_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KtypeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_u_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KuString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_internalized_one_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::UncachedExternalInternalizedOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_internalized_two_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::UncachedExternalInternalizedTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::UncachedExternalOneByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::UncachedExternalTwoByteStringMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_with_preparse_data_and_job_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::UncompiledDataWithPreparseDataAndJobMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_with_preparse_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::UncompiledDataWithPreparseDataMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_without_preparse_data_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::UncompiledDataWithoutPreparseDataMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_without_preparse_data_with_job_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::UncompiledDataWithoutPreparseDataWithJobMap),
        )
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_undefined_context_cell(self) -> TaggedReadOnly<ReadOnly<ContextCell>, Tagged<ContextCell>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<ContextCell>, Tagged<ContextCell>>>(
            self.object_at(RootIndex::UndefinedContextCell),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::UndefinedMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_nan_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>>(
            self.object_at(RootIndex::UndefinedNanValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KundefinedString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KundefinedToString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_value(self) -> TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>>(
            self.object_at(RootIndex::UndefinedValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_underscore_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KunderscoreString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unicode_sets_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KunicodeSetsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unicode_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KunicodeString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_heap_number_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::UninitializedHeapNumberMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KuninitializedSymbol),
        )
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_value(
        self,
    ) -> TaggedReadOnly<ReadOnly<UninitializedHole>, Tagged<UninitializedHole>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<UninitializedHole>, Tagged<UninitializedHole>>>(
            self.object_at(RootIndex::UninitializedValue),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unit_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KunitDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KunitString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unknown_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KunknownString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_unscopables_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KunscopablesSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_upper_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KupperString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_usage_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KusageString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_use_grouping_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KuseGroupingString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_v_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KvString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_value_of_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KvalueOfString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_value_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KvalueString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_variants_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KvariantsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_w_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KwString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_capi_function_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmCapiFunctionDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_continuation_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::WasmContinuationObjectMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_cross_instance_call_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KwasmCrossInstanceCallSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_debug_proxy_cache_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KwasmDebugProxyCacheSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_debug_proxy_names_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KwasmDebugProxyNamesSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_dispatch_table_for_imports_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::WasmDispatchTableForImportsMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_dispatch_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmDispatchTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_tag_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmExceptionTagMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_tag_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KwasmExceptionTagSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_values_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KwasmExceptionValuesSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exported_function_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::WasmExportedFunctionDataMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_fast_api_call_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmFastApiCallDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_func_ref_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmFuncRefMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_import_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmImportDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_internal_function_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmInternalFunctionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_null(self) -> TaggedReadOnly<ReadOnly<WasmNull>, Tagged<WasmNull>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<WasmNull>, Tagged<WasmNull>>>(self.object_at(RootIndex::WasmNull))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_null_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmNullMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_resume_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmResumeDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_stack_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmStackObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_string_view_iter_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmStringViewIterMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_suspender_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmSuspenderObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_trusted_instance_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::WasmTrustedInstanceDataMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_type_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WasmTypeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_uncatchable_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>>(
            self.object_at(RootIndex::KwasmUncatchableSymbol),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_array_list_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WeakArrayListMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WeakCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(self.object_at(RootIndex::WeakFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_homomorphic_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
            self.object_at(RootIndex::WeakHomomorphicFixedArrayMap),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_week_info_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KweekInfoString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_week_of_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KweekOfYearString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KweekString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weekday_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KweekdayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weekend_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KweekendString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weeks_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KweeksDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_weeks_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KweeksString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_with_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KwithString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_word_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KwordString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_writable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KwritableString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_written_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KwrittenString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_x_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KxString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_y_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KyString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_month_from_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KyearMonthFromFieldsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KyearNameString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_of_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KyearOfWeekString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KyearString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_years_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KyearsDisplayString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_years_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KyearsString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_z_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KzString),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_zero_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>>(
            self.object_at(RootIndex::KzeroString),
        )
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_uncompiled_data_with_preparse_data_and_job_map()
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_uncompiled_data_with_preparse_data_map()
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_uncompiled_data_without_preparse_data_map()
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_uncompiled_data_without_preparse_data_with_job_map()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn undefined_context_cell(self) -> TaggedReadOnly<ReadOnly<ContextCell>, Tagged<ContextCell>> {
        self.unchecked_undefined_context_cell()
    }

    #[inline(always)]
    pub unsafe fn undefined_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_undefined_map() }

    #[inline(always)]
    pub unsafe fn undefined_nan_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        self.unchecked_undefined_nan_value()
    }

    #[inline(always)]
    pub unsafe fn undefined_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_undefined_string()
    }

    #[inline(always)]
    pub unsafe fn undefined_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_undefined_to_string()
    }

    #[inline(always)]
    pub unsafe fn undefined_value(self) -> TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>> {
        self.unchecked_undefined_value()
    }

    #[inline(always)]
    pub unsafe fn underscore_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_underscore_string()
    }

    #[inline(always)]
    pub unsafe fn unicode_sets_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_unicode_sets_string()
    }

    #[inline(always)]
    pub unsafe fn unicode_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_unicode_string()
    }

    #[inline(always)]
    pub unsafe fn uninitialized_heap_number_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_uninitialized_heap_number_map()
    }

    #[inline(always)]
    pub unsafe fn uninitialized_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_uninitialized_symbol()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn uninitialized_value(self) -> TaggedReadOnly<ReadOnly<UninitializedHole>, Tagged<UninitializedHole>> {
        self.unchecked_uninitialized_value()
    }

    #[inline(always)]
    pub unsafe fn unit_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_unit_display_string()
    }

    #[inline(always)]
    pub unsafe fn unit_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_unit_string()
    }

    #[inline(always)]
    pub unsafe fn unknown_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_unknown_string()
    }

    #[inline(always)]
    pub unsafe fn unscopables_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_unscopables_symbol()
    }

    #[inline(always)]
    pub unsafe fn upper_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_upper_string()
    }

    #[inline(always)]
    pub unsafe fn usage_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_usage_string()
    }

    #[inline(always)]
    pub unsafe fn use_grouping_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_use_grouping_string()
    }

    #[inline(always)]
    pub unsafe fn v_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_v_string_2()
    }

    #[inline(always)]
    pub unsafe fn value_of_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_value_of_string()
    }

    #[inline(always)]
    pub unsafe fn value_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_value_string()
    }

    #[inline(always)]
    pub unsafe fn variants_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_variants_string()
    }

    #[inline(always)]
    pub unsafe fn w_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_w_string_2()
    }

    #[inline(always)]
    pub unsafe fn wasm_capi_function_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_capi_function_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_continuation_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_continuation_object_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_cross_instance_call_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_wasm_cross_instance_call_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_cache_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_wasm_debug_proxy_cache_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_names_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_wasm_debug_proxy_names_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_for_imports_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_dispatch_table_for_imports_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_dispatch_table_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_exception_tag_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_wasm_exception_tag_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_values_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_wasm_exception_values_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_exported_function_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_exported_function_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_fast_api_call_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_fast_api_call_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_func_ref_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_func_ref_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_import_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_import_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_internal_function_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_internal_function_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_null(self) -> TaggedReadOnly<ReadOnly<WasmNull>, Tagged<WasmNull>> { self.unchecked_wasm_null() }

    #[inline(always)]
    pub unsafe fn wasm_null_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_wasm_null_map() }

    #[inline(always)]
    pub unsafe fn wasm_resume_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_resume_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_stack_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_stack_object_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_string_view_iter_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_string_view_iter_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_suspender_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_suspender_object_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_trusted_instance_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_trusted_instance_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_type_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_wasm_type_info_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_uncatchable_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        self.unchecked_wasm_uncatchable_symbol()
    }

    #[inline(always)]
    pub unsafe fn weak_array_list_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_weak_array_list_map()
    }

    #[inline(always)]
    pub unsafe fn weak_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> { self.unchecked_weak_cell_map() }

    #[inline(always)]
    pub unsafe fn weak_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_weak_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn weak_homomorphic_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        self.unchecked_weak_homomorphic_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn week_info_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_week_info_string()
    }

    #[inline(always)]
    pub unsafe fn week_of_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_week_of_year_string()
    }

    #[inline(always)]
    pub unsafe fn week_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_week_string()
    }

    #[inline(always)]
    pub unsafe fn weekday_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_weekday_string()
    }

    #[inline(always)]
    pub unsafe fn weekend_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_weekend_string()
    }

    #[inline(always)]
    pub unsafe fn weeks_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_weeks_display_string()
    }

    #[inline(always)]
    pub unsafe fn weeks_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_weeks_string()
    }

    #[inline(always)]
    pub unsafe fn with_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_with_string()
    }

    #[inline(always)]
    pub unsafe fn word_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_word_string()
    }

    #[inline(always)]
    pub unsafe fn writable_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_writable_string()
    }

    #[inline(always)]
    pub unsafe fn written_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_written_string()
    }

    #[inline(always)]
    pub unsafe fn x_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_x_string_2()
    }

    #[inline(always)]
    pub unsafe fn y_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_y_string_2()
    }

    #[inline(always)]
    pub unsafe fn year_month_from_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_year_month_from_fields_string()
    }

    #[inline(always)]
    pub unsafe fn year_name_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_year_name_string()
    }

    #[inline(always)]
    pub unsafe fn year_of_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_year_of_week_string()
    }

    #[inline(always)]
    pub unsafe fn year_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_year_string()
    }

    #[inline(always)]
    pub unsafe fn years_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_years_display_string()
    }

    #[inline(always)]
    pub unsafe fn years_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_years_string()
    }

    #[inline(always)]
    pub unsafe fn z_string_2(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_z_string_2()
    }

    #[inline(always)]
    pub unsafe fn zero_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        self.unchecked_zero_string()
    }

    #[inline(always)]
    pub unsafe fn boolean_value(self, value: bool) -> TaggedReadOnly<ReadOnly<Boolean>, Tagged<Boolean>> {
        if value {
            TaggedReadOnly::<ReadOnly<Boolean>, Tagged<Boolean>>::new::<True>(self.true_value())
        } else {
            TaggedReadOnly::<ReadOnly<Boolean>, Tagged<Boolean>>::new::<False>(self.false_value())
        }
    }

    #[inline(always)]
    pub unsafe fn single_character_string(self, code: i32) -> TaggedReadOnly<ReadOnly<String>, Tagged<String>> {
        unchecked_cast::<TaggedReadOnly<ReadOnly<String>, Tagged<String>>>(
            self.object_at(RootsTable::single_character_string_index(code)),
        )
    }

    #[inline(always)]
    pub unsafe fn first_name_for_protector(self) -> usize { self.address_at(RootIndex::FIRST_NAME_FOR_PROTECTOR) }

    #[inline(always)]
    pub unsafe fn last_name_for_protector(self) -> usize { self.address_at(RootIndex::LAST_NAME_FOR_PROTECTOR) }

    #[inline(always)]
    pub unsafe fn is_name_for_protector(self, object: TaggedHeapObject) -> bool {
        is_in_range_usize(object.base.ptr(), self.first_name_for_protector(), self.last_name_for_protector())
    }

    #[inline(always)]
    pub unsafe fn object_at(self, root_index: RootIndex) -> TaggedObject {
        TaggedObject::with_o(self.address_at(root_index))
    }

    #[inline(always)]
    pub unsafe fn address_at(self, root_index: RootIndex) -> usize {
        V8HeapCompressionScheme::decompress_tagged(crate::static_roots::AddressOf(root_index))
    }
}

const _: () = assert!(RootIndex::UndefinedValue as i32 == Internals::UNDEFINED_VALUE_ROOT_INDEX);

const _: () = assert!(RootIndex::TheHoleValue as i32 == Internals::THE_HOLE_VALUE_ROOT_INDEX);

const _: () = assert!(RootIndex::NullValue as i32 == Internals::NULL_VALUE_ROOT_INDEX);

const _: () = assert!(RootIndex::TrueValue as i32 == Internals::TRUE_VALUE_ROOT_INDEX);

const _: () = assert!(RootIndex::FalseValue as i32 == Internals::FALSE_VALUE_ROOT_INDEX);

const _: () = assert!(RootIndex::KemptyString as i32 == Internals::EMPTY_STRING_ROOT_INDEX);

pub static ROOT_NAMES: rt::Global<[*const i8; RootsTable::ENTRIES_COUNT]> = rt::Global::new([
    c"undefined_value".as_ptr(),
    c"the_hole_value".as_ptr(),
    c"null_value".as_ptr(),
    c"true_value".as_ptr(),
    c"false_value".as_ptr(),
    c"empty_string".as_ptr(),
    c"prototype_string".as_ptr(),
    c"name_string".as_ptr(),
    c"length_string".as_ptr(),
    c"byte_array_map".as_ptr(),
    c"fixed_array_map".as_ptr(),
    c"fixed_cow_array_map".as_ptr(),
    c"fixed_double_array_map".as_ptr(),
    c"hash_table_map".as_ptr(),
    c"symbol_map".as_ptr(),
    c"seq_one_byte_string_map".as_ptr(),
    c"internalized_one_byte_string_map".as_ptr(),
    c"shared_function_info_map".as_ptr(),
    c"cell_map".as_ptr(),
    c"global_property_cell_map".as_ptr(),
    c"heap_number_map".as_ptr(),
    c"transition_array_map".as_ptr(),
    c"property_array_map".as_ptr(),
    c"weak_fixed_array_map".as_ptr(),
    c"empty_enum_cache".as_ptr(),
    c"empty_scope_info".as_ptr(),
    c"empty_property_array".as_ptr(),
    c"empty_fixed_array".as_ptr(),
    c"empty_descriptor_array".as_ptr(),
    c"empty_weak_array_list".as_ptr(),
    c"invalid_prototype_validity_cell".as_ptr(),
    c"many_closures_cell".as_ptr(),
    c"arguments_marker".as_ptr(),
    c"exception".as_ptr(),
    c"hash_table_hole_value".as_ptr(),
    c"optimized_out".as_ptr(),
    c"promise_hole_value".as_ptr(),
    c"property_cell_hole_value".as_ptr(),
    c"stale_register".as_ptr(),
    c"termination_exception".as_ptr(),
    c"tdz_hole_value".as_ptr(),
    c"uninitialized_value".as_ptr(),
    c"meta_map".as_ptr(),
    c"weak_homomorphic_fixed_array_map".as_ptr(),
    c"free_space_map".as_ptr(),
    c"one_pointer_filler_map".as_ptr(),
    c"two_pointer_filler_map".as_ptr(),
    c"accessor_info_map".as_ptr(),
    c"array_list_map".as_ptr(),
    c"bigint_map".as_ptr(),
    c"closure_feedback_cell_array_map".as_ptr(),
    c"context_cell_map".as_ptr(),
    c"coverage_info_map".as_ptr(),
    c"dictionary_template_info_map".as_ptr(),
    c"double_string_cache_map".as_ptr(),
    c"feedback_metadata_map".as_ptr(),
    c"feedback_vector_map".as_ptr(),
    c"foreign_map".as_ptr(),
    c"hash_seed_wrapper_map".as_ptr(),
    c"function_template_info_map".as_ptr(),
    c"global_dictionary_map".as_ptr(),
    c"interceptor_info_map".as_ptr(),
    c"many_closures_cell_map".as_ptr(),
    c"mega_dom_handler_map".as_ptr(),
    c"module_info_map".as_ptr(),
    c"name_dictionary_map".as_ptr(),
    c"name_to_index_hash_table_map".as_ptr(),
    c"no_closures_cell_map".as_ptr(),
    c"number_dictionary_map".as_ptr(),
    c"object_boilerplate_description_map".as_ptr(),
    c"object_template_info_map".as_ptr(),
    c"one_closure_cell_map".as_ptr(),
    c"ordered_hash_map_map".as_ptr(),
    c"ordered_hash_set_map".as_ptr(),
    c"ordered_name_dictionary_map".as_ptr(),
    c"preparse_data_map".as_ptr(),
    c"regexp_match_info_map".as_ptr(),
    c"registered_symbol_table_map".as_ptr(),
    c"scope_info_map".as_ptr(),
    c"script_context_table_map".as_ptr(),
    c"sloppy_arguments_elements_map".as_ptr(),
    c"simple_name_dictionary_map".as_ptr(),
    c"simple_number_dictionary_map".as_ptr(),
    c"small_ordered_hash_map_map".as_ptr(),
    c"small_ordered_hash_set_map".as_ptr(),
    c"small_ordered_name_dictionary_map".as_ptr(),
    c"source_text_module_map".as_ptr(),
    c"swiss_name_dictionary_map".as_ptr(),
    c"synthetic_module_map".as_ptr(),
    c"wasm_func_ref_map".as_ptr(),
    c"wasm_null_map".as_ptr(),
    c"wasm_resume_data_map".as_ptr(),
    c"wasm_continuation_object_map".as_ptr(),
    c"wasm_stack_object_map".as_ptr(),
    c"wasm_type_info_map".as_ptr(),
    c"weak_array_list_map".as_ptr(),
    c"ephemeron_hash_table_map".as_ptr(),
    c"embedder_data_array_map".as_ptr(),
    c"weak_cell_map".as_ptr(),
    c"uninitialized_heap_number_map".as_ptr(),
    c"atom_regexp_data_map".as_ptr(),
    c"code_map".as_ptr(),
    c"debug_info_map".as_ptr(),
    c"instruction_stream_map".as_ptr(),
    c"interpreter_data_map".as_ptr(),
    c"ir_regexp_data_map".as_ptr(),
    c"protected_fixed_array_map".as_ptr(),
    c"protected_weak_fixed_array_map".as_ptr(),
    c"regexp_data_map".as_ptr(),
    c"shared_function_info_wrapper_map".as_ptr(),
    c"trusted_foreign_map".as_ptr(),
    c"trusted_weak_fixed_array_map".as_ptr(),
    c"wasm_capi_function_data_map".as_ptr(),
    c"wasm_dispatch_table_map".as_ptr(),
    c"wasm_dispatch_table_for_imports_map".as_ptr(),
    c"wasm_exported_function_data_map".as_ptr(),
    c"wasm_import_data_map".as_ptr(),
    c"wasm_internal_function_map".as_ptr(),
    c"wasm_suspender_object_map".as_ptr(),
    c"wasm_trusted_instance_data_map".as_ptr(),
    c"bytecode_array_map".as_ptr(),
    c"trusted_byte_array_map".as_ptr(),
    c"trusted_fixed_array_map".as_ptr(),
    c"uncompiled_data_without_preparse_data_map".as_ptr(),
    c"uncompiled_data_with_preparse_data_map".as_ptr(),
    c"uncompiled_data_without_preparse_data_with_job_map".as_ptr(),
    c"uncompiled_data_with_preparse_data_and_job_map".as_ptr(),
    c"seq_two_byte_string_map".as_ptr(),
    c"cons_two_byte_string_map".as_ptr(),
    c"cons_one_byte_string_map".as_ptr(),
    c"thin_two_byte_string_map".as_ptr(),
    c"thin_one_byte_string_map".as_ptr(),
    c"sliced_two_byte_string_map".as_ptr(),
    c"sliced_one_byte_string_map".as_ptr(),
    c"external_two_byte_string_map".as_ptr(),
    c"external_one_byte_string_map".as_ptr(),
    c"internalized_two_byte_string_map".as_ptr(),
    c"external_internalized_two_byte_string_map".as_ptr(),
    c"external_internalized_one_byte_string_map".as_ptr(),
    c"uncached_external_internalized_two_byte_string_map".as_ptr(),
    c"uncached_external_internalized_one_byte_string_map".as_ptr(),
    c"uncached_external_two_byte_string_map".as_ptr(),
    c"uncached_external_one_byte_string_map".as_ptr(),
    c"shared_seq_one_byte_string_map".as_ptr(),
    c"shared_seq_two_byte_string_map".as_ptr(),
    c"shared_external_one_byte_string_map".as_ptr(),
    c"shared_external_two_byte_string_map".as_ptr(),
    c"shared_uncached_external_one_byte_string_map".as_ptr(),
    c"shared_uncached_external_two_byte_string_map".as_ptr(),
    c"undefined_map".as_ptr(),
    c"null_map".as_ptr(),
    c"boolean_map".as_ptr(),
    c"hole_map".as_ptr(),
    c"descriptor_array_map".as_ptr(),
    c"on_heap_basic_block_profiler_data_map".as_ptr(),
    c"turbofan_bitset_type_map".as_ptr(),
    c"turbofan_union_type_map".as_ptr(),
    c"turbofan_range_type_map".as_ptr(),
    c"turbofan_heap_constant_type_map".as_ptr(),
    c"turbofan_other_number_constant_type_map".as_ptr(),
    c"turboshaft_word32range_type_map".as_ptr(),
    c"turboshaft_word32set_type_map".as_ptr(),
    c"turboshaft_word64range_type_map".as_ptr(),
    c"turboshaft_word64set_type_map".as_ptr(),
    c"turboshaft_float64range_type_map".as_ptr(),
    c"turboshaft_float64set_type_map".as_ptr(),
    c"sort_state_map".as_ptr(),
    c"wasm_fast_api_call_data_map".as_ptr(),
    c"wasm_string_view_iter_map".as_ptr(),
    c"empty_byte_array".as_ptr(),
    c"empty_object_boilerplate_description".as_ptr(),
    c"empty_array_boilerplate_description".as_ptr(),
    c"empty_closure_feedback_cell_array".as_ptr(),
    c"empty_slow_element_dictionary".as_ptr(),
    c"empty_ordered_hash_map".as_ptr(),
    c"empty_ordered_hash_set".as_ptr(),
    c"empty_feedback_metadata".as_ptr(),
    c"empty_property_dictionary".as_ptr(),
    c"empty_ordered_property_dictionary".as_ptr(),
    c"empty_swiss_property_dictionary".as_ptr(),
    c"noop_named_interceptor_info".as_ptr(),
    c"noop_indexed_interceptor_info".as_ptr(),
    c"empty_array_list".as_ptr(),
    c"empty_weak_fixed_array".as_ptr(),
    c"nan_value".as_ptr(),
    c"undefined_nan_value".as_ptr(),
    c"hole_nan_value".as_ptr(),
    c"infinity_value".as_ptr(),
    c"minus_zero_value".as_ptr(),
    c"minus_infinity_value".as_ptr(),
    c"max_safe_integer".as_ptr(),
    c"max_uint_32".as_ptr(),
    c"smi_min_value".as_ptr(),
    c"smi_max_value_plus_one".as_ptr(),
    c"self_reference_marker".as_ptr(),
    c"basic_block_counters_marker".as_ptr(),
    c"global_this_binding_scope_info".as_ptr(),
    c"empty_function_scope_info".as_ptr(),
    c"native_scope_info".as_ptr(),
    c"shadow_realm_scope_info".as_ptr(),
    c"empty_symbol_table".as_ptr(),
    c"undefined_context_cell".as_ptr(),
    c"hash_seed".as_ptr(),
    c"preallocated_number_string_table".as_ptr(),
    c"wasm_null".as_ptr(),
    c"enumerable_string".as_ptr(),
    c"configurable_string".as_ptr(),
    c"value_string".as_ptr(),
    c"writable_string".as_ptr(),
    c"adoptText_string".as_ptr(),
    c"approximatelySign_string".as_ptr(),
    c"baseName_string".as_ptr(),
    c"accounting_string".as_ptr(),
    c"breakType_string".as_ptr(),
    c"calendars_string".as_ptr(),
    c"cardinal_string".as_ptr(),
    c"caseFirst_string".as_ptr(),
    c"ceil_string".as_ptr(),
    c"compare_string".as_ptr(),
    c"collation_string".as_ptr(),
    c"collations_string".as_ptr(),
    c"compact_string".as_ptr(),
    c"compactDisplay_string".as_ptr(),
    c"currency_string".as_ptr(),
    c"currencyDisplay_string".as_ptr(),
    c"currencySign_string".as_ptr(),
    c"dateStyle_string".as_ptr(),
    c"dateTimeField_string".as_ptr(),
    c"dayPeriod_string".as_ptr(),
    c"daysDisplay_string".as_ptr(),
    c"decimal_string".as_ptr(),
    c"dialect_string".as_ptr(),
    c"digital_string".as_ptr(),
    c"endRange_string".as_ptr(),
    c"engineering_string".as_ptr(),
    c"exceptZero_string".as_ptr(),
    c"expand_string".as_ptr(),
    c"exponentInteger_string".as_ptr(),
    c"exponentMinusSign_string".as_ptr(),
    c"exponentSeparator_string".as_ptr(),
    c"fallback_string".as_ptr(),
    c"first_string".as_ptr(),
    c"firstDay_string".as_ptr(),
    c"firstDayOfWeek_string".as_ptr(),
    c"floor_string".as_ptr(),
    c"format_string".as_ptr(),
    c"formatMatcher_string".as_ptr(),
    c"fraction_string".as_ptr(),
    c"fractionalDigits_string".as_ptr(),
    c"fractionalSecond_string".as_ptr(),
    c"full_string".as_ptr(),
    c"granularity_string".as_ptr(),
    c"grapheme_string".as_ptr(),
    c"group_string".as_ptr(),
    c"h11_string".as_ptr(),
    c"h12_string".as_ptr(),
    c"h23_string".as_ptr(),
    c"h24_string".as_ptr(),
    c"halfCeil_string".as_ptr(),
    c"halfEven_string".as_ptr(),
    c"halfExpand_string".as_ptr(),
    c"halfFloor_string".as_ptr(),
    c"halfTrunc_string".as_ptr(),
    c"hour12_string".as_ptr(),
    c"hourCycle_string".as_ptr(),
    c"hourCycles_string".as_ptr(),
    c"hoursDisplay_string".as_ptr(),
    c"ideo_string".as_ptr(),
    c"ignorePunctuation_string".as_ptr(),
    c"Invalid_Date_string".as_ptr(),
    c"integer_string".as_ptr(),
    c"isWordLike_string".as_ptr(),
    c"kana_string".as_ptr(),
    c"language_string".as_ptr(),
    c"languageDisplay_string".as_ptr(),
    c"lessPrecision_string".as_ptr(),
    c"letter_string".as_ptr(),
    c"list_string".as_ptr(),
    c"literal_string".as_ptr(),
    c"locale_string".as_ptr(),
    c"localeMatcher_string".as_ptr(),
    c"loose_string".as_ptr(),
    c"lower_string".as_ptr(),
    c"ltr_string".as_ptr(),
    c"maximumFractionDigits_string".as_ptr(),
    c"maximumSignificantDigits_string".as_ptr(),
    c"microsecondsDisplay_string".as_ptr(),
    c"millisecondsDisplay_string".as_ptr(),
    c"min2_string".as_ptr(),
    c"minimalDays_string".as_ptr(),
    c"minimumFractionDigits_string".as_ptr(),
    c"minimumIntegerDigits_string".as_ptr(),
    c"minimumSignificantDigits_string".as_ptr(),
    c"minus_0".as_ptr(),
    c"minusSign_string".as_ptr(),
    c"minutesDisplay_string".as_ptr(),
    c"monthsDisplay_string".as_ptr(),
    c"morePrecision_string".as_ptr(),
    c"nan_string".as_ptr(),
    c"nanosecondsDisplay_string".as_ptr(),
    c"narrowSymbol_string".as_ptr(),
    c"negative_string".as_ptr(),
    c"never_string".as_ptr(),
    c"none_string".as_ptr(),
    c"notation_string".as_ptr(),
    c"normal_string".as_ptr(),
    c"numberingSystem_string".as_ptr(),
    c"numberingSystems_string".as_ptr(),
    c"numeric_string".as_ptr(),
    c"ordinal_string".as_ptr(),
    c"percentSign_string".as_ptr(),
    c"plusSign_string".as_ptr(),
    c"quarter_string".as_ptr(),
    c"region_string".as_ptr(),
    c"relatedYear_string".as_ptr(),
    c"roundingPriority_string".as_ptr(),
    c"rtl_string".as_ptr(),
    c"scientific_string".as_ptr(),
    c"secondsDisplay_string".as_ptr(),
    c"segment_string".as_ptr(),
    c"SegmentIterator_string".as_ptr(),
    c"Segments_string".as_ptr(),
    c"sensitivity_string".as_ptr(),
    c"sep_string".as_ptr(),
    c"shared_string".as_ptr(),
    c"signDisplay_string".as_ptr(),
    c"standard_string".as_ptr(),
    c"startRange_string".as_ptr(),
    c"strict_string".as_ptr(),
    c"stripIfInteger_string".as_ptr(),
    c"style_string".as_ptr(),
    c"term_string".as_ptr(),
    c"textInfo_string".as_ptr(),
    c"timeStyle_string".as_ptr(),
    c"timeZones_string".as_ptr(),
    c"trailingZeroDisplay_string".as_ptr(),
    c"trunc_string".as_ptr(),
    c"two_digit_string".as_ptr(),
    c"type_string".as_ptr(),
    c"unknown_string".as_ptr(),
    c"upper_string".as_ptr(),
    c"usage_string".as_ptr(),
    c"useGrouping_string".as_ptr(),
    c"unitDisplay_string".as_ptr(),
    c"variants_string".as_ptr(),
    c"weekday_string".as_ptr(),
    c"weekend_string".as_ptr(),
    c"weeksDisplay_string".as_ptr(),
    c"weekInfo_string".as_ptr(),
    c"yearName_string".as_ptr(),
    c"yearsDisplay_string".as_ptr(),
    c"ascii_nul_string".as_ptr(),
    c"ascii_soh_string".as_ptr(),
    c"ascii_stx_string".as_ptr(),
    c"ascii_etx_string".as_ptr(),
    c"ascii_eot_string".as_ptr(),
    c"ascii_enq_string".as_ptr(),
    c"ascii_ack_string".as_ptr(),
    c"ascii_bel_string".as_ptr(),
    c"ascii_bs_string".as_ptr(),
    c"ascii_ht_string".as_ptr(),
    c"ascii_lf_string".as_ptr(),
    c"ascii_vt_string".as_ptr(),
    c"ascii_ff_string".as_ptr(),
    c"ascii_cr_string".as_ptr(),
    c"ascii_so_string".as_ptr(),
    c"ascii_si_string".as_ptr(),
    c"ascii_dle_string".as_ptr(),
    c"ascii_dc1_string".as_ptr(),
    c"ascii_dc2_string".as_ptr(),
    c"ascii_dc3_string".as_ptr(),
    c"ascii_dc4_string".as_ptr(),
    c"ascii_nak_string".as_ptr(),
    c"ascii_syn_string".as_ptr(),
    c"ascii_etb_string".as_ptr(),
    c"ascii_can_string".as_ptr(),
    c"ascii_em_string".as_ptr(),
    c"ascii_sub_string".as_ptr(),
    c"ascii_esc_string".as_ptr(),
    c"ascii_fs_string".as_ptr(),
    c"ascii_gs_string".as_ptr(),
    c"ascii_rs_string".as_ptr(),
    c"ascii_us_string".as_ptr(),
    c"space_string".as_ptr(),
    c"exclamation_mark_string".as_ptr(),
    c"double_quotes_string".as_ptr(),
    c"hash_string".as_ptr(),
    c"dollar_string".as_ptr(),
    c"percent_sign_string".as_ptr(),
    c"ampersand_string".as_ptr(),
    c"single_quote_string".as_ptr(),
    c"open_parenthesis_string".as_ptr(),
    c"close_parenthesis_string".as_ptr(),
    c"asterisk_string".as_ptr(),
    c"plus_string".as_ptr(),
    c"comma_string".as_ptr(),
    c"minus_string".as_ptr(),
    c"dot_string".as_ptr(),
    c"slash_string".as_ptr(),
    c"zero_string".as_ptr(),
    c"one_string".as_ptr(),
    c"two_string".as_ptr(),
    c"three_string".as_ptr(),
    c"four_string".as_ptr(),
    c"five_string".as_ptr(),
    c"six_string".as_ptr(),
    c"seven_string".as_ptr(),
    c"eight_string".as_ptr(),
    c"nine_string".as_ptr(),
    c"colon_string".as_ptr(),
    c"semicolon_string".as_ptr(),
    c"less_than_string".as_ptr(),
    c"equals_string".as_ptr(),
    c"greater_than_string".as_ptr(),
    c"question_mark_string".as_ptr(),
    c"at_sign_string".as_ptr(),
    c"A_string".as_ptr(),
    c"B_string".as_ptr(),
    c"C_string".as_ptr(),
    c"D_string".as_ptr(),
    c"E_string".as_ptr(),
    c"F_string".as_ptr(),
    c"G_string".as_ptr(),
    c"H_string".as_ptr(),
    c"I_string".as_ptr(),
    c"J_string".as_ptr(),
    c"K_string".as_ptr(),
    c"L_string".as_ptr(),
    c"M_string".as_ptr(),
    c"N_string".as_ptr(),
    c"O_string".as_ptr(),
    c"P_string".as_ptr(),
    c"Q_string".as_ptr(),
    c"R_string".as_ptr(),
    c"S_string".as_ptr(),
    c"T_string".as_ptr(),
    c"U_string".as_ptr(),
    c"V_string".as_ptr(),
    c"W_string".as_ptr(),
    c"X_string".as_ptr(),
    c"Y_string".as_ptr(),
    c"Z_string".as_ptr(),
    c"open_bracket_string".as_ptr(),
    c"backslash_string".as_ptr(),
    c"close_bracket_string".as_ptr(),
    c"caret_string".as_ptr(),
    c"underscore_string".as_ptr(),
    c"backtick_string".as_ptr(),
    c"a_string".as_ptr(),
    c"b_string".as_ptr(),
    c"c_string".as_ptr(),
    c"d_string".as_ptr(),
    c"e_string".as_ptr(),
    c"f_string".as_ptr(),
    c"g_string".as_ptr(),
    c"h_string".as_ptr(),
    c"i_string".as_ptr(),
    c"j_string".as_ptr(),
    c"k_string".as_ptr(),
    c"l_string".as_ptr(),
    c"m_string".as_ptr(),
    c"n_string".as_ptr(),
    c"o_string".as_ptr(),
    c"p_string".as_ptr(),
    c"q_string".as_ptr(),
    c"r_string".as_ptr(),
    c"s_string".as_ptr(),
    c"t_string".as_ptr(),
    c"u_string".as_ptr(),
    c"v_string".as_ptr(),
    c"w_string".as_ptr(),
    c"x_string".as_ptr(),
    c"y_string".as_ptr(),
    c"z_string".as_ptr(),
    c"open_brace_string".as_ptr(),
    c"pipe_string".as_ptr(),
    c"close_brace_string".as_ptr(),
    c"tilde_string".as_ptr(),
    c"ascii_del_string".as_ptr(),
    c"latin1_80_string".as_ptr(),
    c"latin1_81_string".as_ptr(),
    c"latin1_82_string".as_ptr(),
    c"latin1_83_string".as_ptr(),
    c"latin1_84_string".as_ptr(),
    c"latin1_85_string".as_ptr(),
    c"latin1_86_string".as_ptr(),
    c"latin1_87_string".as_ptr(),
    c"latin1_88_string".as_ptr(),
    c"latin1_89_string".as_ptr(),
    c"latin1_8a_string".as_ptr(),
    c"latin1_8b_string".as_ptr(),
    c"latin1_8c_string".as_ptr(),
    c"latin1_8d_string".as_ptr(),
    c"latin1_8e_string".as_ptr(),
    c"latin1_8f_string".as_ptr(),
    c"latin1_90_string".as_ptr(),
    c"latin1_91_string".as_ptr(),
    c"latin1_92_string".as_ptr(),
    c"latin1_93_string".as_ptr(),
    c"latin1_94_string".as_ptr(),
    c"latin1_95_string".as_ptr(),
    c"latin1_96_string".as_ptr(),
    c"latin1_97_string".as_ptr(),
    c"latin1_98_string".as_ptr(),
    c"latin1_99_string".as_ptr(),
    c"latin1_9a_string".as_ptr(),
    c"latin1_9b_string".as_ptr(),
    c"latin1_9c_string".as_ptr(),
    c"latin1_9d_string".as_ptr(),
    c"latin1_9e_string".as_ptr(),
    c"latin1_9f_string".as_ptr(),
    c"latin1_a0_string".as_ptr(),
    c"latin1_a1_string".as_ptr(),
    c"latin1_a2_string".as_ptr(),
    c"latin1_a3_string".as_ptr(),
    c"latin1_a4_string".as_ptr(),
    c"latin1_a5_string".as_ptr(),
    c"latin1_a6_string".as_ptr(),
    c"latin1_a7_string".as_ptr(),
    c"latin1_a8_string".as_ptr(),
    c"latin1_a9_string".as_ptr(),
    c"latin1_aa_string".as_ptr(),
    c"latin1_ab_string".as_ptr(),
    c"latin1_ac_string".as_ptr(),
    c"latin1_ad_string".as_ptr(),
    c"latin1_ae_string".as_ptr(),
    c"latin1_af_string".as_ptr(),
    c"latin1_b0_string".as_ptr(),
    c"latin1_b1_string".as_ptr(),
    c"latin1_b2_string".as_ptr(),
    c"latin1_b3_string".as_ptr(),
    c"latin1_b4_string".as_ptr(),
    c"latin1_b5_string".as_ptr(),
    c"latin1_b6_string".as_ptr(),
    c"latin1_b7_string".as_ptr(),
    c"latin1_b8_string".as_ptr(),
    c"latin1_b9_string".as_ptr(),
    c"latin1_ba_string".as_ptr(),
    c"latin1_bb_string".as_ptr(),
    c"latin1_bc_string".as_ptr(),
    c"latin1_bd_string".as_ptr(),
    c"latin1_be_string".as_ptr(),
    c"latin1_bf_string".as_ptr(),
    c"latin1_c0_string".as_ptr(),
    c"latin1_c1_string".as_ptr(),
    c"latin1_c2_string".as_ptr(),
    c"latin1_c3_string".as_ptr(),
    c"latin1_c4_string".as_ptr(),
    c"latin1_c5_string".as_ptr(),
    c"latin1_c6_string".as_ptr(),
    c"latin1_c7_string".as_ptr(),
    c"latin1_c8_string".as_ptr(),
    c"latin1_c9_string".as_ptr(),
    c"latin1_ca_string".as_ptr(),
    c"latin1_cb_string".as_ptr(),
    c"latin1_cc_string".as_ptr(),
    c"latin1_cd_string".as_ptr(),
    c"latin1_ce_string".as_ptr(),
    c"latin1_cf_string".as_ptr(),
    c"latin1_d0_string".as_ptr(),
    c"latin1_d1_string".as_ptr(),
    c"latin1_d2_string".as_ptr(),
    c"latin1_d3_string".as_ptr(),
    c"latin1_d4_string".as_ptr(),
    c"latin1_d5_string".as_ptr(),
    c"latin1_d6_string".as_ptr(),
    c"latin1_d7_string".as_ptr(),
    c"latin1_d8_string".as_ptr(),
    c"latin1_d9_string".as_ptr(),
    c"latin1_da_string".as_ptr(),
    c"latin1_db_string".as_ptr(),
    c"latin1_dc_string".as_ptr(),
    c"latin1_dd_string".as_ptr(),
    c"latin1_de_string".as_ptr(),
    c"latin1_df_string".as_ptr(),
    c"latin1_e0_string".as_ptr(),
    c"latin1_e1_string".as_ptr(),
    c"latin1_e2_string".as_ptr(),
    c"latin1_e3_string".as_ptr(),
    c"latin1_e4_string".as_ptr(),
    c"latin1_e5_string".as_ptr(),
    c"latin1_e6_string".as_ptr(),
    c"latin1_e7_string".as_ptr(),
    c"latin1_e8_string".as_ptr(),
    c"latin1_e9_string".as_ptr(),
    c"latin1_ea_string".as_ptr(),
    c"latin1_eb_string".as_ptr(),
    c"latin1_ec_string".as_ptr(),
    c"latin1_ed_string".as_ptr(),
    c"latin1_ee_string".as_ptr(),
    c"latin1_ef_string".as_ptr(),
    c"latin1_f0_string".as_ptr(),
    c"latin1_f1_string".as_ptr(),
    c"latin1_f2_string".as_ptr(),
    c"latin1_f3_string".as_ptr(),
    c"latin1_f4_string".as_ptr(),
    c"latin1_f5_string".as_ptr(),
    c"latin1_f6_string".as_ptr(),
    c"latin1_f7_string".as_ptr(),
    c"latin1_f8_string".as_ptr(),
    c"latin1_f9_string".as_ptr(),
    c"latin1_fa_string".as_ptr(),
    c"latin1_fb_string".as_ptr(),
    c"latin1_fc_string".as_ptr(),
    c"latin1_fd_string".as_ptr(),
    c"latin1_fe_string".as_ptr(),
    c"latin1_ff_string".as_ptr(),
    c"add_string".as_ptr(),
    c"AggregateError_string".as_ptr(),
    c"alphabet_string".as_ptr(),
    c"always_string".as_ptr(),
    c"anonymous_string".as_ptr(),
    c"apply_string".as_ptr(),
    c"Arguments_string".as_ptr(),
    c"arguments_string".as_ptr(),
    c"arguments_to_string".as_ptr(),
    c"Array_string".as_ptr(),
    c"array_to_string".as_ptr(),
    c"ArrayBuffer_string".as_ptr(),
    c"ArrayIterator_string".as_ptr(),
    c"as_string".as_ptr(),
    c"assert_string".as_ptr(),
    c"async_string".as_ptr(),
    c"auto_string".as_ptr(),
    c"BigInt64Array_string".as_ptr(),
    c"BigInt_string".as_ptr(),
    c"bigint_string".as_ptr(),
    c"BigUint64Array_string".as_ptr(),
    c"bind_string".as_ptr(),
    c"blank_string".as_ptr(),
    c"Boolean_string".as_ptr(),
    c"boolean_string".as_ptr(),
    c"boolean_to_string".as_ptr(),
    c"bound__string".as_ptr(),
    c"buffer_string".as_ptr(),
    c"byte_length_string".as_ptr(),
    c"byte_offset_string".as_ptr(),
    c"calendar_string".as_ptr(),
    c"calendarId_string".as_ptr(),
    c"calendarName_string".as_ptr(),
    c"callee_string".as_ptr(),
    c"caller_string".as_ptr(),
    c"cause_string".as_ptr(),
    c"character_string".as_ptr(),
    c"code_string".as_ptr(),
    c"column_string".as_ptr(),
    c"CompileError_string".as_ptr(),
    c"computed_string".as_ptr(),
    c"conjunction_string".as_ptr(),
    c"console_string".as_ptr(),
    c"constrain_string".as_ptr(),
    c"construct_string".as_ptr(),
    c"current_string".as_ptr(),
    c"Date_string".as_ptr(),
    c"date_to_string".as_ptr(),
    c"dateAdd_string".as_ptr(),
    c"dateFromFields_string".as_ptr(),
    c"dateUntil_string".as_ptr(),
    c"day_string".as_ptr(),
    c"dayOfWeek_string".as_ptr(),
    c"dayOfYear_string".as_ptr(),
    c"days_string".as_ptr(),
    c"daysInMonth_string".as_ptr(),
    c"daysInWeek_string".as_ptr(),
    c"daysInYear_string".as_ptr(),
    c"default_string".as_ptr(),
    c"defer_string".as_ptr(),
    c"Deferred_Module_string".as_ptr(),
    c"defineProperty_string".as_ptr(),
    c"deleteProperty_string".as_ptr(),
    c"detached_string".as_ptr(),
    c"direction_string".as_ptr(),
    c"disambiguation_string".as_ptr(),
    c"disjunction_string".as_ptr(),
    c"disposed_string".as_ptr(),
    c"done_string".as_ptr(),
    c"dot_brand_string".as_ptr(),
    c"dot_catch_string".as_ptr(),
    c"dot_default_string".as_ptr(),
    c"dot_for_string".as_ptr(),
    c"dot_generator_object_string".as_ptr(),
    c"dot_home_object_string".as_ptr(),
    c"dot_new_target_string".as_ptr(),
    c"dot_repl_result_string".as_ptr(),
    c"dot_result_string".as_ptr(),
    c"dot_static_home_object_string".as_ptr(),
    c"dot_switch_tag_string".as_ptr(),
    c"dot_this_function_string".as_ptr(),
    c"dotAll_string".as_ptr(),
    c"element_string".as_ptr(),
    c"epochMilliseconds_string".as_ptr(),
    c"epochNanoseconds_string".as_ptr(),
    c"era_string".as_ptr(),
    c"eraYear_string".as_ptr(),
    c"Error_string".as_ptr(),
    c"error_string".as_ptr(),
    c"error_to_string".as_ptr(),
    c"errors_string".as_ptr(),
    c"eval_string".as_ptr(),
    c"EvalError_string".as_ptr(),
    c"exception_string".as_ptr(),
    c"exec_string".as_ptr(),
    c"false_string".as_ptr(),
    c"fields_string".as_ptr(),
    c"FinalizationRegistry_string".as_ptr(),
    c"flags_string".as_ptr(),
    c"Float16Array_string".as_ptr(),
    c"Float32Array_string".as_ptr(),
    c"Float64Array_string".as_ptr(),
    c"fractionalSecondDigits_string".as_ptr(),
    c"from_string".as_ptr(),
    c"function_native_code_string".as_ptr(),
    c"Function_prototype_apply_string".as_ptr(),
    c"Function_prototype_call_string".as_ptr(),
    c"Function_string".as_ptr(),
    c"function_string".as_ptr(),
    c"function_to_string".as_ptr(),
    c"Generator_string".as_ptr(),
    c"get_space_string".as_ptr(),
    c"get_string".as_ptr(),
    c"getOffsetNanosecondsFor_string".as_ptr(),
    c"getOwnPropertyDescriptor_string".as_ptr(),
    c"getPossibleInstantsFor_string".as_ptr(),
    c"getPrototypeOf_string".as_ptr(),
    c"getTimeZoneTransition_string".as_ptr(),
    c"global_string".as_ptr(),
    c"globalThis_string".as_ptr(),
    c"groups_string".as_ptr(),
    c"growable_string".as_ptr(),
    c"has_string".as_ptr(),
    c"hasIndices_string".as_ptr(),
    c"hour_string".as_ptr(),
    c"hours_string".as_ptr(),
    c"hoursInDay_string".as_ptr(),
    c"id_string".as_ptr(),
    c"ignoreCase_string".as_ptr(),
    c"illegal_access_string".as_ptr(),
    c"illegal_argument_string".as_ptr(),
    c"immutable_string".as_ptr(),
    c"index_string".as_ptr(),
    c"indices_string".as_ptr(),
    c"Infinity_string".as_ptr(),
    c"infinity_string".as_ptr(),
    c"inLeapYear_string".as_ptr(),
    c"input_string".as_ptr(),
    c"instance_members_initializer_string".as_ptr(),
    c"Int16Array_string".as_ptr(),
    c"Int32Array_string".as_ptr(),
    c"Int8Array_string".as_ptr(),
    c"isExtensible_string".as_ptr(),
    c"iso8601_string".as_ptr(),
    c"isoDay_string".as_ptr(),
    c"isoHour_string".as_ptr(),
    c"isoMicrosecond_string".as_ptr(),
    c"isoMillisecond_string".as_ptr(),
    c"isoMinute_string".as_ptr(),
    c"isoMonth_string".as_ptr(),
    c"isoNanosecond_string".as_ptr(),
    c"isoSecond_string".as_ptr(),
    c"isoYear_string".as_ptr(),
    c"Iterator_string".as_ptr(),
    c"jsMemoryEstimate_string".as_ptr(),
    c"jsMemoryRange_string".as_ptr(),
    c"keys_string".as_ptr(),
    c"largestUnit_string".as_ptr(),
    c"last_chunk_handling_string".as_ptr(),
    c"lastIndex_string".as_ptr(),
    c"let_string".as_ptr(),
    c"line_string".as_ptr(),
    c"linear_string".as_ptr(),
    c"LinkError_string".as_ptr(),
    c"long_string".as_ptr(),
    c"Map_string".as_ptr(),
    c"MapIterator_string".as_ptr(),
    c"max_byte_length_string".as_ptr(),
    c"medium_string".as_ptr(),
    c"mergeFields_string".as_ptr(),
    c"message_string".as_ptr(),
    c"meta_string".as_ptr(),
    c"microsecond_string".as_ptr(),
    c"microseconds_string".as_ptr(),
    c"millisecond_string".as_ptr(),
    c"milliseconds_string".as_ptr(),
    c"minus_Infinity_string".as_ptr(),
    c"minute_string".as_ptr(),
    c"minutes_string".as_ptr(),
    c"Module_string".as_ptr(),
    c"month_string".as_ptr(),
    c"monthCode_string".as_ptr(),
    c"monthDayFromFields_string".as_ptr(),
    c"months_string".as_ptr(),
    c"monthsInYear_string".as_ptr(),
    c"multiline_string".as_ptr(),
    c"NaN_string".as_ptr(),
    c"nanosecond_string".as_ptr(),
    c"nanoseconds_string".as_ptr(),
    c"narrow_string".as_ptr(),
    c"native_string".as_ptr(),
    c"NFC_string".as_ptr(),
    c"NFD_string".as_ptr(),
    c"NFKC_string".as_ptr(),
    c"NFKD_string".as_ptr(),
    c"not_equal_string".as_ptr(),
    c"null_string".as_ptr(),
    c"null_to_string".as_ptr(),
    c"Number_string".as_ptr(),
    c"number_string".as_ptr(),
    c"number_to_string".as_ptr(),
    c"Object_prototype_string".as_ptr(),
    c"Object_string".as_ptr(),
    c"object_string".as_ptr(),
    c"object_to_string".as_ptr(),
    c"offset_string".as_ptr(),
    c"offsetNanoseconds_string".as_ptr(),
    c"ok_string".as_ptr(),
    c"other_string".as_ptr(),
    c"overflow_string".as_ptr(),
    c"ownKeys_string".as_ptr(),
    c"percent_string".as_ptr(),
    c"plainDate_string".as_ptr(),
    c"plainTime_string".as_ptr(),
    c"position_string".as_ptr(),
    c"preventExtensions_string".as_ptr(),
    c"private_constructor_string".as_ptr(),
    c"Promise_string".as_ptr(),
    c"promise_string".as_ptr(),
    c"proto_string".as_ptr(),
    c"proxy_string".as_ptr(),
    c"Proxy_string".as_ptr(),
    c"query_colon_string".as_ptr(),
    c"RangeError_string".as_ptr(),
    c"raw_json_string".as_ptr(),
    c"raw_string".as_ptr(),
    c"read_string".as_ptr(),
    c"ReferenceError_string".as_ptr(),
    c"ReflectGet_string".as_ptr(),
    c"ReflectHas_string".as_ptr(),
    c"RegExp_string".as_ptr(),
    c"regexp_to_string".as_ptr(),
    c"reject_string".as_ptr(),
    c"relativeTo_string".as_ptr(),
    c"resizable_string".as_ptr(),
    c"ResizableArrayBuffer_string".as_ptr(),
    c"return_string".as_ptr(),
    c"revoke_string".as_ptr(),
    c"roundingIncrement_string".as_ptr(),
    c"roundingMode_string".as_ptr(),
    c"RuntimeError_string".as_ptr(),
    c"Script_string".as_ptr(),
    c"script_string".as_ptr(),
    c"second_string".as_ptr(),
    c"seconds_string".as_ptr(),
    c"sentence_string".as_ptr(),
    c"set_space_string".as_ptr(),
    c"Set_string".as_ptr(),
    c"set_string".as_ptr(),
    c"SetIterator_string".as_ptr(),
    c"setPrototypeOf_string".as_ptr(),
    c"ShadowRealm_string".as_ptr(),
    c"SharedArrayBuffer_string".as_ptr(),
    c"short_string".as_ptr(),
    c"sign_string".as_ptr(),
    c"size_string".as_ptr(),
    c"smallestUnit_string".as_ptr(),
    c"source_string".as_ptr(),
    c"sourceText_string".as_ptr(),
    c"stack_string".as_ptr(),
    c"stackTraceLimit_string".as_ptr(),
    c"static_initializer_string".as_ptr(),
    c"sticky_string".as_ptr(),
    c"String_string".as_ptr(),
    c"string_string".as_ptr(),
    c"string_to_string".as_ptr(),
    c"suppressed_string".as_ptr(),
    c"SuppressedError_string".as_ptr(),
    c"SuspendError_string".as_ptr(),
    c"Symbol_iterator_string".as_ptr(),
    c"Symbol_match_all_string".as_ptr(),
    c"Symbol_replace_string".as_ptr(),
    c"symbol_species_string".as_ptr(),
    c"Symbol_species_string".as_ptr(),
    c"Symbol_split_string".as_ptr(),
    c"Symbol_string".as_ptr(),
    c"symbol_string".as_ptr(),
    c"SyntaxError_string".as_ptr(),
    c"target_string".as_ptr(),
    c"this_string".as_ptr(),
    c"throw_string".as_ptr(),
    c"timed_out_string".as_ptr(),
    c"timeZone_string".as_ptr(),
    c"timeZoneId_string".as_ptr(),
    c"timeZoneName_string".as_ptr(),
    c"toJSON_string".as_ptr(),
    c"toString_string".as_ptr(),
    c"total_string".as_ptr(),
    c"true_string".as_ptr(),
    c"TypedArrayLength_string".as_ptr(),
    c"TypeError_string".as_ptr(),
    c"Uint16Array_string".as_ptr(),
    c"Uint32Array_string".as_ptr(),
    c"Uint8Array_string".as_ptr(),
    c"Uint8ClampedArray_string".as_ptr(),
    c"undefined_string".as_ptr(),
    c"undefined_to_string".as_ptr(),
    c"unicode_string".as_ptr(),
    c"unicodeSets_string".as_ptr(),
    c"unit_string".as_ptr(),
    c"URIError_string".as_ptr(),
    c"UTC_string".as_ptr(),
    c"WeakMap_string".as_ptr(),
    c"WeakRef_string".as_ptr(),
    c"WeakSet_string".as_ptr(),
    c"WebAssemblyException_string".as_ptr(),
    c"WebAssemblyModule_string".as_ptr(),
    c"week_string".as_ptr(),
    c"weekOfYear_string".as_ptr(),
    c"weeks_string".as_ptr(),
    c"with_string".as_ptr(),
    c"word_string".as_ptr(),
    c"written_string".as_ptr(),
    c"year_string".as_ptr(),
    c"yearMonthFromFields_string".as_ptr(),
    c"yearOfWeek_string".as_ptr(),
    c"years_string".as_ptr(),
    c"not_mapped_symbol".as_ptr(),
    c"uninitialized_symbol".as_ptr(),
    c"megamorphic_symbol".as_ptr(),
    c"elements_transition_symbol".as_ptr(),
    c"mega_dom_symbol".as_ptr(),
    c"array_buffer_wasm_memory_symbol".as_ptr(),
    c"call_site_info_symbol".as_ptr(),
    c"class_fields_symbol".as_ptr(),
    c"class_positions_symbol".as_ptr(),
    c"detached_symbol".as_ptr(),
    c"error_end_pos_symbol".as_ptr(),
    c"error_message_symbol".as_ptr(),
    c"error_script_symbol".as_ptr(),
    c"error_stack_symbol".as_ptr(),
    c"error_start_pos_symbol".as_ptr(),
    c"frozen_symbol".as_ptr(),
    c"interpreter_trampoline_symbol".as_ptr(),
    c"native_context_index_symbol".as_ptr(),
    c"nonextensible_symbol".as_ptr(),
    c"promise_debug_message_symbol".as_ptr(),
    c"promise_forwarding_handler_symbol".as_ptr(),
    c"promise_handled_by_symbol".as_ptr(),
    c"promise_awaited_by_symbol".as_ptr(),
    c"regexp_result_regexp_input_symbol".as_ptr(),
    c"regexp_result_regexp_last_index_symbol".as_ptr(),
    c"sealed_symbol".as_ptr(),
    c"template_literal_function_literal_id_symbol".as_ptr(),
    c"template_literal_slot_id_symbol".as_ptr(),
    c"wasm_cross_instance_call_symbol".as_ptr(),
    c"wasm_exception_tag_symbol".as_ptr(),
    c"wasm_exception_values_symbol".as_ptr(),
    c"wasm_uncatchable_symbol".as_ptr(),
    c"wasm_debug_proxy_cache_symbol".as_ptr(),
    c"wasm_debug_proxy_names_symbol".as_ptr(),
    c"async_iterator_symbol".as_ptr(),
    c"intl_fallback_symbol".as_ptr(),
    c"match_symbol".as_ptr(),
    c"search_symbol".as_ptr(),
    c"unscopables_symbol".as_ptr(),
    c"dispose_symbol".as_ptr(),
    c"async_dispose_symbol".as_ptr(),
    c"has_instance_symbol".as_ptr(),
    c"to_string_tag_symbol".as_ptr(),
    c"promise_fulfill_reaction_job_task_map".as_ptr(),
    c"promise_reject_reaction_job_task_map".as_ptr(),
    c"async_resume_task_map".as_ptr(),
    c"callable_task_map".as_ptr(),
    c"callback_task_map".as_ptr(),
    c"promise_resolve_thenable_job_task_map".as_ptr(),
    c"access_check_info_map".as_ptr(),
    c"accessor_pair_map".as_ptr(),
    c"aliased_arguments_entry_map".as_ptr(),
    c"array_boilerplate_description_map".as_ptr(),
    c"async_generator_request_map".as_ptr(),
    c"break_point_map".as_ptr(),
    c"break_point_info_map".as_ptr(),
    c"bytecode_wrapper_map".as_ptr(),
    c"call_site_info_map".as_ptr(),
    c"class_boilerplate_map".as_ptr(),
    c"class_positions_map".as_ptr(),
    c"code_wrapper_map".as_ptr(),
    c"debug_script_scope_info_map".as_ptr(),
    c"enum_cache_map".as_ptr(),
    c"error_stack_data_map".as_ptr(),
    c"for_in_enumerator_holder_map".as_ptr(),
    c"function_template_rare_data_map".as_ptr(),
    c"module_request_map".as_ptr(),
    c"promise_capability_map".as_ptr(),
    c"promise_reaction_map".as_ptr(),
    c"property_descriptor_object_map".as_ptr(),
    c"prototype_info_map".as_ptr(),
    c"prototype_shared_closure_info_map".as_ptr(),
    c"regexp_boilerplate_description_map".as_ptr(),
    c"regexp_data_wrapper_map".as_ptr(),
    c"script_map".as_ptr(),
    c"script_or_module_map".as_ptr(),
    c"module_info_entry_map".as_ptr(),
    c"stack_frame_info_map".as_ptr(),
    c"stack_trace_info_map".as_ptr(),
    c"template_object_description_map".as_ptr(),
    c"tuple2_map".as_ptr(),
    c"wasm_exception_tag_map".as_ptr(),
    c"allocation_site_map".as_ptr(),
    c"constructor_string".as_ptr(),
    c"next_string".as_ptr(),
    c"resolve_string".as_ptr(),
    c"then_string".as_ptr(),
    c"valueOf_string".as_ptr(),
    c"iterator_symbol".as_ptr(),
    c"match_all_symbol".as_ptr(),
    c"replace_symbol".as_ptr(),
    c"species_symbol".as_ptr(),
    c"split_symbol".as_ptr(),
    c"to_primitive_symbol".as_ptr(),
    c"is_concat_spreadable_symbol".as_ptr(),
    c"load_handler1_map".as_ptr(),
    c"load_handler2_map".as_ptr(),
    c"load_handler3_map".as_ptr(),
    c"load_handler4_map".as_ptr(),
    c"load_handler5_map".as_ptr(),
    c"store_handler0_map".as_ptr(),
    c"store_handler1_map".as_ptr(),
    c"store_handler2_map".as_ptr(),
    c"store_handler3_map".as_ptr(),
    c"external_map".as_ptr(),
    c"message_object_map".as_ptr(),
    c"cpp_heap_external_map".as_ptr(),
    c"cpp_gc_managed_base_map".as_ptr(),
    c"arguments_iterator_accessor".as_ptr(),
    c"array_length_accessor".as_ptr(),
    c"bound_function_length_accessor".as_ptr(),
    c"bound_function_name_accessor".as_ptr(),
    c"function_name_accessor".as_ptr(),
    c"function_length_accessor".as_ptr(),
    c"function_prototype_accessor".as_ptr(),
    c"module_namespace_property_accessor".as_ptr(),
    c"string_length_accessor".as_ptr(),
    c"value_unavailable_accessor".as_ptr(),
    c"wrapped_function_length_accessor".as_ptr(),
    c"wrapped_function_name_accessor".as_ptr(),
    c"lazy_closure_accessor".as_ptr(),
    c"empty_script".as_ptr(),
    c"no_elements_protector".as_ptr(),
    c"mega_dom_protector".as_ptr(),
    c"no_profiling_protector".as_ptr(),
    c"no_undetectable_objects_protector".as_ptr(),
    c"is_concat_spreadable_protector".as_ptr(),
    c"array_species_protector".as_ptr(),
    c"typed_array_species_protector".as_ptr(),
    c"no_date_time_configuration_change_protector".as_ptr(),
    c"promise_species_protector".as_ptr(),
    c"regexp_species_protector".as_ptr(),
    c"string_length_protector".as_ptr(),
    c"array_iterator_protector".as_ptr(),
    c"array_buffer_detaching_protector".as_ptr(),
    c"array_buffer_mutable_protector".as_ptr(),
    c"promise_hook_protector".as_ptr(),
    c"promise_resolve_protector".as_ptr(),
    c"map_iterator_protector".as_ptr(),
    c"promise_then_protector".as_ptr(),
    c"set_iterator_protector".as_ptr(),
    c"string_iterator_protector".as_ptr(),
    c"string_wrapper_to_primitive_protector".as_ptr(),
    c"number_string_not_regexp_like_protector".as_ptr(),
    c"string_split_cache".as_ptr(),
    c"regexp_multiple_cache".as_ptr(),
    c"regexp_match_global_atom_cache".as_ptr(),
    c"builtins_constants_table".as_ptr(),
    c"source_text_module_execute_async_module_fulfilled_sfi".as_ptr(),
    c"source_text_module_execute_async_module_rejected_sfi".as_ptr(),
    c"async_disposable_stack_on_fulfilled_shared_fun".as_ptr(),
    c"async_disposable_stack_on_rejected_shared_fun".as_ptr(),
    c"async_dispose_from_sync_dispose_shared_fun".as_ptr(),
    c"proxy_revoke_shared_fun".as_ptr(),
    c"async_from_sync_iterator_close_sync_and_rethrow_shared_fun".as_ptr(),
    c"async_function_await_reject_closure_shared_fun".as_ptr(),
    c"async_function_await_resolve_closure_shared_fun".as_ptr(),
    c"async_generator_await_reject_closure_shared_fun".as_ptr(),
    c"async_generator_await_resolve_closure_shared_fun".as_ptr(),
    c"async_generator_yield_with_await_resolve_closure_shared_fun".as_ptr(),
    c"async_generator_return_closed_resolve_closure_shared_fun".as_ptr(),
    c"async_generator_return_closed_reject_closure_shared_fun".as_ptr(),
    c"async_generator_return_resolve_closure_shared_fun".as_ptr(),
    c"async_iterator_value_unwrap_shared_fun".as_ptr(),
    c"array_from_async_array_like_on_fulfilled_shared_fun".as_ptr(),
    c"array_from_async_array_like_on_rejected_shared_fun".as_ptr(),
    c"array_from_async_iterable_on_fulfilled_shared_fun".as_ptr(),
    c"array_from_async_iterable_on_rejected_shared_fun".as_ptr(),
    c"promise_capability_default_resolve_shared_fun".as_ptr(),
    c"promise_capability_default_reject_shared_fun".as_ptr(),
    c"promise_get_capabilities_executor_shared_fun".as_ptr(),
    c"promise_all_settled_resolve_element_closure_shared_fun".as_ptr(),
    c"promise_all_settled_reject_element_closure_shared_fun".as_ptr(),
    c"promise_all_resolve_element_closure_shared_fun".as_ptr(),
    c"promise_any_reject_element_closure_shared_fun".as_ptr(),
    c"promise_thrower_finally_shared_fun".as_ptr(),
    c"promise_value_thunk_finally_shared_fun".as_ptr(),
    c"promise_then_finally_shared_fun".as_ptr(),
    c"promise_catch_finally_shared_fun".as_ptr(),
    c"shadow_realm_import_value_fulfilled_shared_fun".as_ptr(),
    c"async_iterator_prototype_async_dispose_resolve_closure_shared_fun".as_ptr(),
    c"empty_trusted_byte_array".as_ptr(),
    c"empty_trusted_fixed_array".as_ptr(),
    c"empty_trusted_weak_fixed_array".as_ptr(),
    c"empty_protected_fixed_array".as_ptr(),
    c"empty_protected_weak_fixed_array".as_ptr(),
    c"empty_wasm_dispatch_table".as_ptr(),
    c"smi_string_cache".as_ptr(),
    c"double_string_cache".as_ptr(),
    c"regexp_split_cache".as_ptr(),
    c"cached_bigint_divisor".as_ptr(),
    c"next_cached_bigint_divisor".as_ptr(),
    c"public_symbol_table".as_ptr(),
    c"api_symbol_table".as_ptr(),
    c"api_private_symbol_table".as_ptr(),
    c"script_list".as_ptr(),
    c"materialized_objects".as_ptr(),
    c"detached_contexts".as_ptr(),
    c"feedback_vectors_for_profiling_tools".as_ptr(),
    c"serialized_objects".as_ptr(),
    c"serialized_global_proxy_sizes".as_ptr(),
    c"message_listeners".as_ptr(),
    c"current_microtask".as_ptr(),
    c"weak_refs_keep_during_job".as_ptr(),
    c"functions_marked_for_manual_optimization".as_ptr(),
    c"functions_marked_for_disabled_eager_inlining".as_ptr(),
    c"basic_block_profiling_data".as_ptr(),
    c"shared_wasm_memories".as_ptr(),
    c"locals_block_list_cache".as_ptr(),
    c"js_to_wasm_wrappers".as_ptr(),
    c"wasm_canonical_rtts".as_ptr(),
    c"wasm_shared_canonical_rtts".as_ptr(),
    c"error_stack_getter_fun_template".as_ptr(),
    c"error_stack_setter_fun_template".as_ptr(),
    c"last_script_id".as_ptr(),
    c"last_debugging_id".as_ptr(),
    c"last_stack_trace_id".as_ptr(),
    c"next_template_serial_number".as_ptr(),
    c"construct_stub_create_deopt_pc_offset".as_ptr(),
    c"construct_stub_invoke_deopt_pc_offset".as_ptr(),
    c"deopt_pc_offset_after_adapt_shadow_stack".as_ptr(),
    c"interpreter_entry_return_pc_offset".as_ptr(),
]);

impl RootsTable {
    /// Returns heap number with identical value if it already exists or the empty
    /// handle otherwise.
    pub unsafe fn find_heap_number(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        let bits = bit_cast::<f64, usize>(&raw const value);
        let mut pos = RootIndex::FIRST_HEAP_NUMBER_ROOT;
        while pos as u16 <= RootIndex::LAST_HEAP_NUMBER_ROOT as u16 {
            let root = cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(TaggedObject::with_o(
                *Self::index_mut(this, pos),
            ));
            if bit_cast::<f64, usize>(&HeapNumber::value(root.arrow())) == bits {
                return Handle::with_location(Self::index_mut(this, pos));
            }
            inc(&raw mut pos);
        }
        Handle::new()
    }
}

impl ReadOnlyRoots {
    /// For `v8_enable_map_packing=true`, this will return a packed (also untagged)
    /// map-word instead of a tagged heap pointer.
    pub unsafe fn one_pointer_filler_map_word(this: *mut Self) -> MapWord {
        MapWord::from_map(<Tagged<Map>>::from_tagged_read_only((*this).one_pointer_filler_map()))
    }

    /// Iterate over all the read-only roots. This is not necessary for garbage
    /// collection and is usually only performed as part of (de)serialization or
    /// heap verification.
    pub unsafe fn iterate(this: *mut Self, visitor: *mut RootVisitor) {
        RootVisitor::visit_root_pointers(
            visitor,
            Root::ReadOnlyRootList,
            std::ptr::null::<i8>(),
            FullObjectSlot::with_ptr_ptr((*this).read_only_roots),
            FullObjectSlot::with_ptr_ptr((*this).read_only_roots.add(Self::ENTRIES_COUNT)),
        );
        RootVisitor::dyn_synchronize(visitor, SyncTag::ReadOnlyRootList);
    }

    pub unsafe fn verify_name_for_protectors_pages(this: *const Self) {
        // The symbols and strings that can cause protector invalidation should
        // reside on the same page so we can do a fast range check.
        let _cmp = cmp_eq_impl_ptr_5::<BasePage>(
            BasePage::from_address((*this).first_name_for_protector()),
            BasePage::from_address((*this).last_name_for_protector()),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"BasePage::FromAddress(first_name_for_protector()) == BasePage::FromAddress(last_name_for_protector())"
        );
    }

    /// Uncompress pointers in the static roots table and store them into the
    /// actual roots table.
    pub unsafe fn init_from_static_roots_table(this: *mut Self, cage_base: usize) {
        check!(true, c"V8_STATIC_ROOTS_BOOL");
        let mut pos = RootIndex::FIRST_READ_ONLY_ROOT;
        while pos as u16 <= RootIndex::LAST_READ_ONLY_ROOT as u16 {
            let ptr = V8HeapCompressionScheme::decompress_tagged(crate::static_roots::AddressOf(pos));
            *(*this).read_only_roots.add(pos as usize) = ptr;
            inc(&raw mut pos);
        }
    }
}
