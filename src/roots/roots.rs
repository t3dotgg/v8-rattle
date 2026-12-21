// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/roots/roots-inl.h, src/roots/roots.cc, src/roots/roots.h

use crate::include::v8_internal::Internals;
use crate::lib::functional::Lt;
use crate::src::base::bounds::is_in_range_usize;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::macros::bit_cast;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{Handle, Handle_2};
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
use crate::src::objects::hash_table::{New, RegisteredSymbolTable};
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
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::wasm::wasm_objects::WasmNull;
use rt::{Place as _, Ptr, Text as _};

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
    ShortStringCache,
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
    pub const MUTABLE_ROOTS_COUNT: Self = Self::ProtectedWeakFixedArrayMap;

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
    pub unsafe fn construct(&self) { self.m().roots = [0; Self::ENTRIES_COUNT]; }

    #[inline]
    pub unsafe fn index(&self, root_index: RootIndex) -> Ptr<usize> {
        let index = root_index as usize;
        rt::dcheck!(index < Self::ENTRIES_COUNT);
        self.roots.p().cast::<usize>().add(index)
    }

    #[inline]
    pub unsafe fn slot(&self, root_index: RootIndex) -> FullObjectSlot {
        let index = root_index as usize;
        rt::dcheck!(index < Self::ENTRIES_COUNT);
        FullObjectSlot::with_ptr_ptr(self.roots.p().cast::<usize>().add(index))
    }

    #[inline]
    pub unsafe fn name(root_index: RootIndex) -> Ptr<i8> {
        let index = root_index as usize;
        rt::dcheck!(index < Self::ENTRIES_COUNT);
        *ROOT_NAMES.p().cast::<Ptr<i8>>().add(index)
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
        rt::dcheck!(c >= 0);
        rt::dcheck!((c as i128) < RootIndex::SINGLE_CHARACTER_STRING_ROOTS_COUNT as i128);
        const { assert!(RootIndex::FIRST_READ_ONLY_ROOT as i32 == 0) };
        RootIndex::from_raw((RootIndex::FIRST_SINGLE_CHARACTER_STRING as u32).wrapping_add(c as u32) as u16)
    }

    #[inline]
    pub unsafe fn begin(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(self.roots[RootIndex::FIRST_ROOT as usize].p())
    }

    /// The read-only, strong and Smi roots as defined by these accessors are all
    /// disjoint.
    #[inline]
    pub unsafe fn read_only_roots_begin(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(self.roots[RootIndex::FIRST_READ_ONLY_ROOT as usize].p())
    }

    #[inline]
    pub unsafe fn strong_roots_begin(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(self.roots[RootIndex::FIRST_STRONG_ROOT as usize].p())
    }

    #[inline]
    pub unsafe fn strong_roots_end(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(self.roots[RootIndex::LAST_STRONG_ROOT as usize + 1].p())
    }

    #[inline]
    pub unsafe fn smi_roots_begin(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(self.roots[RootIndex::FIRST_SMI_ROOT as usize].p())
    }

    #[inline]
    pub unsafe fn smi_roots_end(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(self.roots.p().cast::<usize>().add(RootIndex::LAST_SMI_ROOT as usize + 1))
    }

    #[inline]
    pub unsafe fn index_mut(&self, root_index: RootIndex) -> Ptr<usize> {
        let index = root_index as usize;
        rt::dcheck!(index < Self::ENTRIES_COUNT);
        self.roots.p().cast::<usize>().add(index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyRoots {
    pub read_only_roots: Ptr<usize>,
}

impl ReadOnlyRoots {
    pub const ENTRIES_COUNT: usize = RootIndex::READ_ONLY_ROOTS_COUNT as usize;

    #[inline(always)]
    pub unsafe fn new(ro_roots: Ptr<usize>) -> Self { Self { read_only_roots: ro_roots } }
}

/// Subclass for RORoots loaded specifically early in the snapshot
/// deserializtion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyReadOnlyRoots {
    pub base: ReadOnlyRoots,
}

rt::derives!(EarlyReadOnlyRoots, base: ReadOnlyRoots);

impl EarlyReadOnlyRoots {
    #[inline]
    pub unsafe fn new(roots: ReadOnlyRoots) -> Self { Self { base: roots } }
}

// Include the non-inl header before the rest of the headers.

#[inline(always)]
pub unsafe fn lt(lhs: RootIndex, rhs: RootIndex) -> bool { (lhs as i32) < rhs as i32 }

rt::forward!(RootIndex as Lt: lt(lhs: Self, rhs: Self) -> bool = lt);

#[inline(always)]
pub unsafe fn inc(index: Ptr<RootIndex>) -> RootIndex {
    *index.m() = RootIndex::from_raw((*index as i32 + 1) as u16);
    *index
}

impl RootsTable {
    #[inline]
    pub unsafe fn is_root_handle_location(&self, handle_location: Ptr<usize>, index: Ptr<RootIndex>) -> bool {
        let location = FullObjectSlot::with_ptr_ptr(handle_location);
        let first_root = FullObjectSlot::with_ptr_ptr(self.roots[0].p());
        let last_root = FullObjectSlot::with_ptr_ptr(self.roots.p().cast::<usize>().add(Self::ENTRIES_COUNT));
        if location.ge(last_root.base) {
            return false;
        }
        if location.lt(first_root.base) {
            return false;
        }
        *index.m() = RootIndex::from_raw(location.sub(first_root.base) as u16);
        true
    }

    pub unsafe fn is_root_handle(&self, handle: Handle_2<HeapObject>, index: Ptr<RootIndex>) -> bool {
        // This can't use handle.location() because it is called from places
        // where handle dereferencing is disallowed. Comparing the handle's
        // location against the root handle list is safe though.
        let handle_location = Ptr::new(handle.base.address() as *mut usize);
        self.is_root_handle_location(handle_location, index)
    }

    #[inline(always)]
    pub unsafe fn a_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::A_string).location())
    }

    #[inline(always)]
    pub unsafe fn aggregate_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::AggregateError_string).location())
    }

    #[inline(always)]
    pub unsafe fn arguments_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Arguments_string).location())
    }

    #[inline(always)]
    pub unsafe fn array_buffer_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::ArrayBuffer_string).location())
    }

    #[inline(always)]
    pub unsafe fn array_iterator_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::ArrayIterator_string).location())
    }

    #[inline(always)]
    pub unsafe fn array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn b_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::B_string).location())
    }

    #[inline(always)]
    pub unsafe fn bigint64_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::BigInt64Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn bigint_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::BigInt_string).location())
    }

    #[inline(always)]
    pub unsafe fn big_uint64_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::BigUint64Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn boolean_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Boolean_string).location())
    }

    #[inline(always)]
    pub unsafe fn c_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::C_string).location())
    }

    #[inline(always)]
    pub unsafe fn compile_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::CompileError_string).location())
    }

    #[inline(always)]
    pub unsafe fn d_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::D_string).location())
    }

    #[inline(always)]
    pub unsafe fn date_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Date_string).location())
    }

    #[inline(always)]
    pub unsafe fn deferred_module_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Deferred_Module_string).location())
    }

    #[inline(always)]
    pub unsafe fn e_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::E_string).location())
    }

    #[inline(always)]
    pub unsafe fn error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Error_string).location())
    }

    #[inline(always)]
    pub unsafe fn eval_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::EvalError_string).location())
    }

    #[inline(always)]
    pub unsafe fn f_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::F_string).location())
    }

    #[inline(always)]
    pub unsafe fn finalization_registry_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::FinalizationRegistry_string).location())
    }

    #[inline(always)]
    pub unsafe fn float16_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Float16Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn float32_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Float32Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn float64_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Float64Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn function_prototype_apply_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Function_prototype_apply_string).location())
    }

    #[inline(always)]
    pub unsafe fn function_prototype_call_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Function_prototype_call_string).location())
    }

    #[inline(always)]
    pub unsafe fn function_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Function_string).location())
    }

    #[inline(always)]
    pub unsafe fn g_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::G_string).location())
    }

    #[inline(always)]
    pub unsafe fn generator_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Generator_string).location())
    }

    #[inline(always)]
    pub unsafe fn h_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::H_string).location())
    }

    #[inline(always)]
    pub unsafe fn i_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::I_string).location())
    }

    #[inline(always)]
    pub unsafe fn infinity_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Infinity_string).location())
    }

    #[inline(always)]
    pub unsafe fn int16_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Int16Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn int32_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Int32Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn int8_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Int8Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn invalid_date_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Invalid_Date_string).location())
    }

    #[inline(always)]
    pub unsafe fn iterator_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Iterator_string).location())
    }

    #[inline(always)]
    pub unsafe fn j_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::J_string).location())
    }

    #[inline(always)]
    pub unsafe fn k_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::K_string).location())
    }

    #[inline(always)]
    pub unsafe fn l_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::L_string).location())
    }

    #[inline(always)]
    pub unsafe fn link_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::LinkError_string).location())
    }

    #[inline(always)]
    pub unsafe fn m_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::M_string).location())
    }

    #[inline(always)]
    pub unsafe fn map_iterator_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::MapIterator_string).location())
    }

    #[inline(always)]
    pub unsafe fn map_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Map_string).location())
    }

    #[inline(always)]
    pub unsafe fn module_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Module_string).location())
    }

    #[inline(always)]
    pub unsafe fn nfc_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::NFC_string).location())
    }

    #[inline(always)]
    pub unsafe fn nfd_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::NFD_string).location())
    }

    #[inline(always)]
    pub unsafe fn nfkc_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::NFKC_string).location())
    }

    #[inline(always)]
    pub unsafe fn nfkd_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::NFKD_string).location())
    }

    #[inline(always)]
    pub unsafe fn n_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::N_string).location())
    }

    #[inline(always)]
    pub unsafe fn nan_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::NaN_string).location())
    }

    #[inline(always)]
    pub unsafe fn number_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Number_string).location())
    }

    #[inline(always)]
    pub unsafe fn o_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::O_string).location())
    }

    #[inline(always)]
    pub unsafe fn object_prototype_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Object_prototype_string).location())
    }

    #[inline(always)]
    pub unsafe fn object_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Object_string).location())
    }

    #[inline(always)]
    pub unsafe fn p_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::P_string).location())
    }

    #[inline(always)]
    pub unsafe fn promise_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Promise_string).location())
    }

    #[inline(always)]
    pub unsafe fn proxy_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Proxy_string).location())
    }

    #[inline(always)]
    pub unsafe fn q_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Q_string).location())
    }

    #[inline(always)]
    pub unsafe fn r_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::R_string).location())
    }

    #[inline(always)]
    pub unsafe fn range_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::RangeError_string).location())
    }

    #[inline(always)]
    pub unsafe fn reference_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::ReferenceError_string).location())
    }

    #[inline(always)]
    pub unsafe fn reflect_get_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::ReflectGet_string).location())
    }

    #[inline(always)]
    pub unsafe fn reflect_has_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::ReflectHas_string).location())
    }

    #[inline(always)]
    pub unsafe fn regexp_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::RegExp_string).location())
    }

    #[inline(always)]
    pub unsafe fn resizable_array_buffer_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::ResizableArrayBuffer_string).location())
    }

    #[inline(always)]
    pub unsafe fn runtime_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::RuntimeError_string).location())
    }

    #[inline(always)]
    pub unsafe fn s_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::S_string).location())
    }

    #[inline(always)]
    pub unsafe fn script_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Script_string).location())
    }

    #[inline(always)]
    pub unsafe fn segment_iterator_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::SegmentIterator_string).location())
    }

    #[inline(always)]
    pub unsafe fn segments_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Segments_string).location())
    }

    #[inline(always)]
    pub unsafe fn set_iterator_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::SetIterator_string).location())
    }

    #[inline(always)]
    pub unsafe fn set_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Set_string).location())
    }

    #[inline(always)]
    pub unsafe fn shadow_realm_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::ShadowRealm_string).location())
    }

    #[inline(always)]
    pub unsafe fn shared_array_buffer_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::SharedArrayBuffer_string).location())
    }

    #[inline(always)]
    pub unsafe fn string_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::String_string).location())
    }

    #[inline(always)]
    pub unsafe fn suppressed_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::SuppressedError_string).location())
    }

    #[inline(always)]
    pub unsafe fn suspend_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::SuspendError_string).location())
    }

    #[inline(always)]
    pub unsafe fn symbol_iterator_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Symbol_iterator_string).location())
    }

    #[inline(always)]
    pub unsafe fn symbol_match_all_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Symbol_match_all_string).location())
    }

    #[inline(always)]
    pub unsafe fn symbol_replace_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Symbol_replace_string).location())
    }

    #[inline(always)]
    pub unsafe fn symbol_species_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Symbol_species_string).location())
    }

    #[inline(always)]
    pub unsafe fn symbol_split_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Symbol_split_string).location())
    }

    #[inline(always)]
    pub unsafe fn symbol_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Symbol_string).location())
    }

    #[inline(always)]
    pub unsafe fn syntax_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::SyntaxError_string).location())
    }

    #[inline(always)]
    pub unsafe fn t_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::T_string).location())
    }

    #[inline(always)]
    pub unsafe fn type_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::TypeError_string).location())
    }

    #[inline(always)]
    pub unsafe fn typed_array_length_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::TypedArrayLength_string).location())
    }

    #[inline(always)]
    pub unsafe fn uri_error_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::URIError_string).location())
    }

    #[inline(always)]
    pub unsafe fn utc_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::UTC_string).location())
    }

    #[inline(always)]
    pub unsafe fn u_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::U_string).location())
    }

    #[inline(always)]
    pub unsafe fn uint16_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Uint16Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn uint32_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Uint32Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn uint8_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Uint8Array_string).location())
    }

    #[inline(always)]
    pub unsafe fn uint8_clamped_array_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Uint8ClampedArray_string).location())
    }

    #[inline(always)]
    pub unsafe fn v_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::V_string).location())
    }

    #[inline(always)]
    pub unsafe fn w_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::W_string).location())
    }

    #[inline(always)]
    pub unsafe fn weak_map_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::WeakMap_string).location())
    }

    #[inline(always)]
    pub unsafe fn weak_ref_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::WeakRef_string).location())
    }

    #[inline(always)]
    pub unsafe fn weak_set_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::WeakSet_string).location())
    }

    #[inline(always)]
    pub unsafe fn web_assembly_exception_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::WebAssemblyException_string).location())
    }

    #[inline(always)]
    pub unsafe fn web_assembly_module_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::WebAssemblyModule_string).location())
    }

    #[inline(always)]
    pub unsafe fn x_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::X_string).location())
    }

    #[inline(always)]
    pub unsafe fn y_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Y_string).location())
    }

    #[inline(always)]
    pub unsafe fn z_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Z_string).location())
    }

    #[inline(always)]
    pub unsafe fn a_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KaString).location())
    }

    #[inline(always)]
    pub unsafe fn access_check_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::AccessCheckInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn accessor_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::AccessorInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn accessor_pair_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::AccessorPairMap).location())
    }

    #[inline(always)]
    pub unsafe fn accounting_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KaccountingString).location())
    }

    #[inline(always)]
    pub unsafe fn add_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KaddString).location())
    }

    #[inline(always)]
    pub unsafe fn adopt_text_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KadoptTextString).location())
    }

    #[inline(always)]
    pub unsafe fn aliased_arguments_entry_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::AliasedArgumentsEntryMap).location())
    }

    #[inline(always)]
    pub unsafe fn allocation_site_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::AllocationSiteMap).location())
    }

    #[inline(always)]
    pub unsafe fn alphabet_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KalphabetString).location())
    }

    #[inline(always)]
    pub unsafe fn always_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KalwaysString).location())
    }

    #[inline(always)]
    pub unsafe fn ampersand_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KampersandString).location())
    }

    #[inline(always)]
    pub unsafe fn anonymous_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KanonymousString).location())
    }

    #[inline(always)]
    pub unsafe fn apply_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KapplyString).location())
    }

    #[inline(always)]
    pub unsafe fn approximately_sign_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KapproximatelySignString).location())
    }

    #[inline(always)]
    pub unsafe fn arguments_marker(&self) -> Handle<ReadOnly<ArgumentsMarker>> {
        Handle::with_location(self.handle_at(RootIndex::ArgumentsMarker).location())
    }

    #[inline(always)]
    pub unsafe fn arguments_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KargumentsString).location())
    }

    #[inline(always)]
    pub unsafe fn arguments_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KargumentsToString).location())
    }

    #[inline(always)]
    pub unsafe fn array_boilerplate_description_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ArrayBoilerplateDescriptionMap).location())
    }

    #[inline(always)]
    pub unsafe fn array_buffer_wasm_memory_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KarrayBufferWasmMemorySymbol).location())
    }

    #[inline(always)]
    pub unsafe fn array_list_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ArrayListMap).location())
    }

    #[inline(always)]
    pub unsafe fn array_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KarrayToString).location())
    }

    #[inline(always)]
    pub unsafe fn as_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_ack_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiAckString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_bel_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiBelString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_bs_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiBsString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_can_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiCanString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_cr_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiCrString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_dc1_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiDc1String).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_dc2_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiDc2String).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_dc3_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiDc3String).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_dc4_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiDc4String).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_del_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiDelString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_dle_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiDleString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_em_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiEmString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_enq_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiEnqString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_eot_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiEotString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_esc_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiEscString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_etb_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiEtbString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_etx_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiEtxString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_ff_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiFfString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_fs_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiFsString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_gs_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiGsString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_ht_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiHtString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_lf_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiLfString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_nak_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiNakString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_nul_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiNulString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_rs_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiRsString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_si_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiSiString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_so_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiSoString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_soh_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiSohString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_stx_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiStxString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_sub_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiSubString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_syn_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiSynString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_us_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiUsString).location())
    }

    #[inline(always)]
    pub unsafe fn ascii_vt_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasciiVtString).location())
    }

    #[inline(always)]
    pub unsafe fn assert_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KassertString).location())
    }

    #[inline(always)]
    pub unsafe fn asterisk_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasteriskString).location())
    }

    #[inline(always)]
    pub unsafe fn async_dispose_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KasyncDisposeSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn async_generator_request_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::AsyncGeneratorRequestMap).location())
    }

    #[inline(always)]
    pub unsafe fn async_iterator_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KasyncIteratorSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn async_resume_task_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::AsyncResumeTaskMap).location())
    }

    #[inline(always)]
    pub unsafe fn async_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KasyncString).location())
    }

    #[inline(always)]
    pub unsafe fn at_sign_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KatSignString).location())
    }

    #[inline(always)]
    pub unsafe fn atom_regexp_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::AtomRegExpDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn auto_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KautoString).location())
    }

    #[inline(always)]
    pub unsafe fn b_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbString).location())
    }

    #[inline(always)]
    pub unsafe fn backslash_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbackslashString).location())
    }

    #[inline(always)]
    pub unsafe fn backtick_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbacktickString).location())
    }

    #[inline(always)]
    pub unsafe fn base_name_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbaseNameString).location())
    }

    #[inline(always)]
    pub unsafe fn basic_block_counters_marker(&self) -> Handle<ReadOnly<BasicBlockCountersMarker>> {
        Handle::with_location(self.handle_at(RootIndex::BasicBlockCountersMarker).location())
    }

    #[inline(always)]
    pub unsafe fn bigint_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::BigIntMap).location())
    }

    #[inline(always)]
    pub unsafe fn bigint_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbigintString).location())
    }

    #[inline(always)]
    pub unsafe fn bind_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbindString).location())
    }

    #[inline(always)]
    pub unsafe fn blank_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KblankString).location())
    }

    #[inline(always)]
    pub unsafe fn boolean_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::BooleanMap).location())
    }

    #[inline(always)]
    pub unsafe fn boolean_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbooleanString).location())
    }

    #[inline(always)]
    pub unsafe fn boolean_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbooleanToString).location())
    }

    #[inline(always)]
    pub unsafe fn bound__string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KboundString).location())
    }

    #[inline(always)]
    pub unsafe fn break_type_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbreakTypeString).location())
    }

    #[inline(always)]
    pub unsafe fn break_point_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::BreakPointInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn break_point_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::BreakPointMap).location())
    }

    #[inline(always)]
    pub unsafe fn buffer_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbufferString).location())
    }

    #[inline(always)]
    pub unsafe fn byte_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ByteArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn byte_length_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbyteLengthString).location())
    }

    #[inline(always)]
    pub unsafe fn byte_offset_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KbyteOffsetString).location())
    }

    #[inline(always)]
    pub unsafe fn bytecode_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::BytecodeArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn bytecode_wrapper_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::BytecodeWrapperMap).location())
    }

    #[inline(always)]
    pub unsafe fn c_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcString).location())
    }

    #[inline(always)]
    pub unsafe fn calendar_id_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcalendarIdString).location())
    }

    #[inline(always)]
    pub unsafe fn calendar_name_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcalendarNameString).location())
    }

    #[inline(always)]
    pub unsafe fn calendar_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcalendarString).location())
    }

    #[inline(always)]
    pub unsafe fn calendars_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcalendarsString).location())
    }

    #[inline(always)]
    pub unsafe fn call_site_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::CallSiteInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn call_site_info_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KcallSiteInfoSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn callable_task_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::CallableTaskMap).location())
    }

    #[inline(always)]
    pub unsafe fn callback_task_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::CallbackTaskMap).location())
    }

    #[inline(always)]
    pub unsafe fn callee_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcalleeString).location())
    }

    #[inline(always)]
    pub unsafe fn caller_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcallerString).location())
    }

    #[inline(always)]
    pub unsafe fn cardinal_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcardinalString).location())
    }

    #[inline(always)]
    pub unsafe fn caret_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcaretString).location())
    }

    #[inline(always)]
    pub unsafe fn case_first_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcaseFirstString).location())
    }

    #[inline(always)]
    pub unsafe fn cause_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcauseString).location())
    }

    #[inline(always)]
    pub unsafe fn ceil_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KceilString).location())
    }

    #[inline(always)]
    pub unsafe fn cell_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::CellMap).location())
    }

    #[inline(always)]
    pub unsafe fn character_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcharacterString).location())
    }

    #[inline(always)]
    pub unsafe fn class_boilerplate_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ClassBoilerplateMap).location())
    }

    #[inline(always)]
    pub unsafe fn class_fields_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KclassFieldsSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn class_positions_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ClassPositionsMap).location())
    }

    #[inline(always)]
    pub unsafe fn class_positions_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KclassPositionsSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn close_brace_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcloseBraceString).location())
    }

    #[inline(always)]
    pub unsafe fn close_bracket_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcloseBracketString).location())
    }

    #[inline(always)]
    pub unsafe fn close_parenthesis_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcloseParenthesisString).location())
    }

    #[inline(always)]
    pub unsafe fn closure_feedback_cell_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ClosureFeedbackCellArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn code_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::CodeMap).location())
    }

    #[inline(always)]
    pub unsafe fn code_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcodeString).location())
    }

    #[inline(always)]
    pub unsafe fn code_wrapper_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::CodeWrapperMap).location())
    }

    #[inline(always)]
    pub unsafe fn collation_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcollationString).location())
    }

    #[inline(always)]
    pub unsafe fn collations_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcollationsString).location())
    }

    #[inline(always)]
    pub unsafe fn colon_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcolonString).location())
    }

    #[inline(always)]
    pub unsafe fn column_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcolumnString).location())
    }

    #[inline(always)]
    pub unsafe fn comma_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcommaString).location())
    }

    #[inline(always)]
    pub unsafe fn compact_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcompactDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn compact_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcompactString).location())
    }

    #[inline(always)]
    pub unsafe fn compare_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcompareString).location())
    }

    #[inline(always)]
    pub unsafe fn computed_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcomputedString).location())
    }

    #[inline(always)]
    pub unsafe fn configurable_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KconfigurableString).location())
    }

    #[inline(always)]
    pub unsafe fn conjunction_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KconjunctionString).location())
    }

    #[inline(always)]
    pub unsafe fn cons_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ConsOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn cons_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ConsTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn console_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KconsoleString).location())
    }

    #[inline(always)]
    pub unsafe fn constrain_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KconstrainString).location())
    }

    #[inline(always)]
    pub unsafe fn construct_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KconstructString).location())
    }

    #[inline(always)]
    pub unsafe fn constructor_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KconstructorString).location())
    }

    #[inline(always)]
    pub unsafe fn context_cell_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ContextCellMap).location())
    }

    #[inline(always)]
    pub unsafe fn coverage_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::CoverageInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn cpp_gc_managed_base_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::CppGCManagedBaseMap).location())
    }

    #[inline(always)]
    pub unsafe fn cpp_heap_external_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::CppHeapExternalMap).location())
    }

    #[inline(always)]
    pub unsafe fn currency_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcurrencyDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn currency_sign_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcurrencySignString).location())
    }

    #[inline(always)]
    pub unsafe fn currency_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcurrencyString).location())
    }

    #[inline(always)]
    pub unsafe fn current_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KcurrentString).location())
    }

    #[inline(always)]
    pub unsafe fn d_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdString).location())
    }

    #[inline(always)]
    pub unsafe fn date_add_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdateAddString).location())
    }

    #[inline(always)]
    pub unsafe fn date_from_fields_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdateFromFieldsString).location())
    }

    #[inline(always)]
    pub unsafe fn date_style_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdateStyleString).location())
    }

    #[inline(always)]
    pub unsafe fn date_time_field_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdateTimeFieldString).location())
    }

    #[inline(always)]
    pub unsafe fn date_until_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdateUntilString).location())
    }

    #[inline(always)]
    pub unsafe fn date_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdateToString).location())
    }

    #[inline(always)]
    pub unsafe fn day_of_week_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdayOfWeekString).location())
    }

    #[inline(always)]
    pub unsafe fn day_of_year_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdayOfYearString).location())
    }

    #[inline(always)]
    pub unsafe fn day_period_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdayPeriodString).location())
    }

    #[inline(always)]
    pub unsafe fn day_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdayString).location())
    }

    #[inline(always)]
    pub unsafe fn days_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdaysDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn days_in_month_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdaysInMonthString).location())
    }

    #[inline(always)]
    pub unsafe fn days_in_week_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdaysInWeekString).location())
    }

    #[inline(always)]
    pub unsafe fn days_in_year_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdaysInYearString).location())
    }

    #[inline(always)]
    pub unsafe fn days_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdaysString).location())
    }

    #[inline(always)]
    pub unsafe fn debug_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::DebugInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn debug_script_scope_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::DebugScriptScopeInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn decimal_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdecimalString).location())
    }

    #[inline(always)]
    pub unsafe fn default_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdefaultString).location())
    }

    #[inline(always)]
    pub unsafe fn defer_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdeferString).location())
    }

    #[inline(always)]
    pub unsafe fn define_property_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdefinePropertyString).location())
    }

    #[inline(always)]
    pub unsafe fn delete_property_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdeletePropertyString).location())
    }

    #[inline(always)]
    pub unsafe fn descriptor_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::DescriptorArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn detached_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdetachedString).location())
    }

    #[inline(always)]
    pub unsafe fn detached_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KdetachedSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn dialect_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdialectString).location())
    }

    #[inline(always)]
    pub unsafe fn dictionary_template_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::DictionaryTemplateInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn digital_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdigitalString).location())
    }

    #[inline(always)]
    pub unsafe fn direction_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdirectionString).location())
    }

    #[inline(always)]
    pub unsafe fn disambiguation_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdisambiguationString).location())
    }

    #[inline(always)]
    pub unsafe fn disjunction_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdisjunctionString).location())
    }

    #[inline(always)]
    pub unsafe fn dispose_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KdisposeSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn disposed_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdisposedString).location())
    }

    #[inline(always)]
    pub unsafe fn dollar_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdollarString).location())
    }

    #[inline(always)]
    pub unsafe fn done_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdoneString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_all_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotAllString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_brand_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotBrandString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_catch_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotCatchString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_default_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotDefaultString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_for_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotForString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_generator_object_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotGeneratorObjectString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_home_object_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotHomeObjectString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_new_target_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotNewTargetString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_repl_result_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotReplResultString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_result_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotResultString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_static_home_object_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotStaticHomeObjectString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_switch_tag_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotSwitchTagString).location())
    }

    #[inline(always)]
    pub unsafe fn dot_this_function_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdotThisFunctionString).location())
    }

    #[inline(always)]
    pub unsafe fn double_quotes_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KdoubleQuotesString).location())
    }

    #[inline(always)]
    pub unsafe fn double_string_cache_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::DoubleStringCacheMap).location())
    }

    #[inline(always)]
    pub unsafe fn e_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KeString).location())
    }

    #[inline(always)]
    pub unsafe fn eight_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KeightString).location())
    }

    #[inline(always)]
    pub unsafe fn element_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KelementString).location())
    }

    #[inline(always)]
    pub unsafe fn elements_transition_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KelementsTransitionSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn embedder_data_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::EmbedderDataArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn empty_array_boilerplate_description(&self) -> Handle<ReadOnly<ArrayBoilerplateDescription>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyArrayBoilerplateDescription).location())
    }

    #[inline(always)]
    pub unsafe fn empty_array_list(&self) -> Handle<ReadOnly<ArrayList>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyArrayList).location())
    }

    #[inline(always)]
    pub unsafe fn empty_byte_array(&self) -> Handle<ReadOnly<ByteArray>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyByteArray).location())
    }

    #[inline(always)]
    pub unsafe fn empty_closure_feedback_cell_array(&self) -> Handle<ReadOnly<ClosureFeedbackCellArray>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyClosureFeedbackCellArray).location())
    }

    #[inline(always)]
    pub unsafe fn empty_descriptor_array(&self) -> Handle<ReadOnly<DescriptorArray>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyDescriptorArray).location())
    }

    #[inline(always)]
    pub unsafe fn empty_enum_cache(&self) -> Handle<ReadOnly<EnumCache>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyEnumCache).location())
    }

    #[inline(always)]
    pub unsafe fn empty_feedback_metadata(&self) -> Handle<ReadOnly<FeedbackMetadata>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyFeedbackMetadata).location())
    }

    #[inline(always)]
    pub unsafe fn empty_fixed_array(&self) -> Handle<ReadOnly<FixedArray>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyFixedArray).location())
    }

    #[inline(always)]
    pub unsafe fn empty_function_scope_info(&self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyFunctionScopeInfo).location())
    }

    #[inline(always)]
    pub unsafe fn empty_object_boilerplate_description(&self) -> Handle<ReadOnly<ObjectBoilerplateDescription>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyObjectBoilerplateDescription).location())
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_map(&self) -> Handle<ReadOnly<OrderedHashMap>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyOrderedHashMap).location())
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_set(&self) -> Handle<ReadOnly<OrderedHashSet>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyOrderedHashSet).location())
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_property_dictionary(&self) -> Handle<ReadOnly<OrderedNameDictionary>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyOrderedPropertyDictionary).location())
    }

    #[inline(always)]
    pub unsafe fn empty_property_array(&self) -> Handle<ReadOnly<PropertyArray>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyPropertyArray).location())
    }

    #[inline(always)]
    pub unsafe fn empty_property_dictionary(&self) -> Handle<ReadOnly<NameDictionary>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyPropertyDictionary).location())
    }

    #[inline(always)]
    pub unsafe fn empty_scope_info(&self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyScopeInfo).location())
    }

    #[inline(always)]
    pub unsafe fn empty_slow_element_dictionary(&self) -> Handle<ReadOnly<NumberDictionary>> {
        Handle::with_location(self.handle_at(RootIndex::EmptySlowElementDictionary).location())
    }

    #[inline(always)]
    pub unsafe fn empty_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KemptyString).location())
    }

    #[inline(always)]
    pub unsafe fn empty_swiss_property_dictionary(&self) -> Handle<ReadOnly<SwissNameDictionary>> {
        Handle::with_location(self.handle_at(RootIndex::EmptySwissPropertyDictionary).location())
    }

    #[inline(always)]
    pub unsafe fn empty_symbol_table(&self) -> Handle<ReadOnly<RegisteredSymbolTable>> {
        Handle::with_location(self.handle_at(RootIndex::EmptySymbolTable).location())
    }

    #[inline(always)]
    pub unsafe fn empty_weak_array_list(&self) -> Handle<ReadOnly<WeakArrayList>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyWeakArrayList).location())
    }

    #[inline(always)]
    pub unsafe fn empty_weak_fixed_array(&self) -> Handle<ReadOnly<WeakFixedArray>> {
        Handle::with_location(self.handle_at(RootIndex::EmptyWeakFixedArray).location())
    }

    #[inline(always)]
    pub unsafe fn end_range_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KendRangeString).location())
    }

    #[inline(always)]
    pub unsafe fn engineering_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KengineeringString).location())
    }

    #[inline(always)]
    pub unsafe fn enum_cache_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::EnumCacheMap).location())
    }

    #[inline(always)]
    pub unsafe fn enumerable_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KenumerableString).location())
    }

    #[inline(always)]
    pub unsafe fn ephemeron_hash_table_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::EphemeronHashTableMap).location())
    }

    #[inline(always)]
    pub unsafe fn epoch_milliseconds_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KepochMillisecondsString).location())
    }

    #[inline(always)]
    pub unsafe fn epoch_nanoseconds_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KepochNanosecondsString).location())
    }

    #[inline(always)]
    pub unsafe fn equals_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KequalsString).location())
    }

    #[inline(always)]
    pub unsafe fn era_year_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KeraYearString).location())
    }

    #[inline(always)]
    pub unsafe fn era_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KeraString).location())
    }

    #[inline(always)]
    pub unsafe fn error_end_pos_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KerrorEndPosSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn error_message_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KerrorMessageSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn error_script_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KerrorScriptSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn error_stack_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ErrorStackDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn error_stack_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KerrorStackSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn error_start_pos_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KerrorStartPosSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn error_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KerrorString).location())
    }

    #[inline(always)]
    pub unsafe fn error_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KerrorToString).location())
    }

    #[inline(always)]
    pub unsafe fn errors_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KerrorsString).location())
    }

    #[inline(always)]
    pub unsafe fn eval_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KevalString).location())
    }

    #[inline(always)]
    pub unsafe fn except_zero_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KexceptZeroString).location())
    }

    #[inline(always)]
    pub unsafe fn exception(&self) -> Handle<ReadOnly<ExceptionHole>> {
        Handle::with_location(self.handle_at(RootIndex::Exception).location())
    }

    #[inline(always)]
    pub unsafe fn exception_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KexceptionString).location())
    }

    #[inline(always)]
    pub unsafe fn exclamation_mark_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KexclamationMarkString).location())
    }

    #[inline(always)]
    pub unsafe fn exec_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KexecString).location())
    }

    #[inline(always)]
    pub unsafe fn expand_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KexpandString).location())
    }

    #[inline(always)]
    pub unsafe fn exponent_integer_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KexponentIntegerString).location())
    }

    #[inline(always)]
    pub unsafe fn exponent_minus_sign_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KexponentMinusSignString).location())
    }

    #[inline(always)]
    pub unsafe fn exponent_separator_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KexponentSeparatorString).location())
    }

    #[inline(always)]
    pub unsafe fn external_internalized_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ExternalInternalizedOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn external_internalized_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ExternalInternalizedTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn external_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ExternalMap).location())
    }

    #[inline(always)]
    pub unsafe fn external_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ExternalOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn external_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ExternalTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn f_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfString).location())
    }

    #[inline(always)]
    pub unsafe fn fallback_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfallbackString).location())
    }

    #[inline(always)]
    pub unsafe fn false_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfalseString).location())
    }

    #[inline(always)]
    pub unsafe fn false_value(&self) -> Handle<ReadOnly<False>> {
        Handle::with_location(self.handle_at(RootIndex::FalseValue).location())
    }

    #[inline(always)]
    pub unsafe fn feedback_metadata_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::FeedbackMetadataArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn feedback_vector_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::FeedbackVectorMap).location())
    }

    #[inline(always)]
    pub unsafe fn fields_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfieldsString).location())
    }

    #[inline(always)]
    pub unsafe fn first_day_of_week_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfirstDayOfWeekString).location())
    }

    #[inline(always)]
    pub unsafe fn first_day_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfirstDayString).location())
    }

    #[inline(always)]
    pub unsafe fn first_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfirstString).location())
    }

    #[inline(always)]
    pub unsafe fn five_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfiveString).location())
    }

    #[inline(always)]
    pub unsafe fn fixed_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::FixedArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn fixed_cow_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::FixedCOWArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn fixed_double_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::FixedDoubleArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn flags_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KflagsString).location())
    }

    #[inline(always)]
    pub unsafe fn floor_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfloorString).location())
    }

    #[inline(always)]
    pub unsafe fn for_in_enumerator_holder_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ForInEnumeratorHolderMap).location())
    }

    #[inline(always)]
    pub unsafe fn foreign_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ForeignMap).location())
    }

    #[inline(always)]
    pub unsafe fn format_matcher_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KformatMatcherString).location())
    }

    #[inline(always)]
    pub unsafe fn format_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KformatString).location())
    }

    #[inline(always)]
    pub unsafe fn four_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfourString).location())
    }

    #[inline(always)]
    pub unsafe fn fraction_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfractionString).location())
    }

    #[inline(always)]
    pub unsafe fn fractional_digits_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfractionalDigitsString).location())
    }

    #[inline(always)]
    pub unsafe fn fractional_second_digits_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfractionalSecondDigitsString).location())
    }

    #[inline(always)]
    pub unsafe fn fractional_second_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfractionalSecondString).location())
    }

    #[inline(always)]
    pub unsafe fn free_space_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::FreeSpaceMap).location())
    }

    #[inline(always)]
    pub unsafe fn from_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfromString).location())
    }

    #[inline(always)]
    pub unsafe fn frozen_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KfrozenSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn full_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfullString).location())
    }

    #[inline(always)]
    pub unsafe fn function_native_code_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfunctionNativeCodeString).location())
    }

    #[inline(always)]
    pub unsafe fn function_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfunctionString).location())
    }

    #[inline(always)]
    pub unsafe fn function_template_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::FunctionTemplateInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn function_template_rare_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::FunctionTemplateRareDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn function_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KfunctionToString).location())
    }

    #[inline(always)]
    pub unsafe fn g_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgString).location())
    }

    #[inline(always)]
    pub unsafe fn get_offset_nanoseconds_for_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgetOffsetNanosecondsForString).location())
    }

    #[inline(always)]
    pub unsafe fn get_own_property_descriptor_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgetOwnPropertyDescriptorString).location())
    }

    #[inline(always)]
    pub unsafe fn get_possible_instants_for_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgetPossibleInstantsForString).location())
    }

    #[inline(always)]
    pub unsafe fn get_prototype_of_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgetPrototypeOfString).location())
    }

    #[inline(always)]
    pub unsafe fn get_time_zone_transition_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgetTimeZoneTransitionString).location())
    }

    #[inline(always)]
    pub unsafe fn get_space_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgetSpaceString).location())
    }

    #[inline(always)]
    pub unsafe fn get_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgetString).location())
    }

    #[inline(always)]
    pub unsafe fn global_this_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KglobalThisString).location())
    }

    #[inline(always)]
    pub unsafe fn global_dictionary_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::GlobalDictionaryMap).location())
    }

    #[inline(always)]
    pub unsafe fn global_property_cell_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::GlobalPropertyCellMap).location())
    }

    #[inline(always)]
    pub unsafe fn global_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KglobalString).location())
    }

    #[inline(always)]
    pub unsafe fn global_this_binding_scope_info(&self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::with_location(self.handle_at(RootIndex::GlobalThisBindingScopeInfo).location())
    }

    #[inline(always)]
    pub unsafe fn granularity_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgranularityString).location())
    }

    #[inline(always)]
    pub unsafe fn grapheme_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgraphemeString).location())
    }

    #[inline(always)]
    pub unsafe fn greater_than_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgreaterThanString).location())
    }

    #[inline(always)]
    pub unsafe fn group_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgroupString).location())
    }

    #[inline(always)]
    pub unsafe fn groups_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgroupsString).location())
    }

    #[inline(always)]
    pub unsafe fn growable_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KgrowableString).location())
    }

    #[inline(always)]
    pub unsafe fn h11_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Kh11String).location())
    }

    #[inline(always)]
    pub unsafe fn h12_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Kh12String).location())
    }

    #[inline(always)]
    pub unsafe fn h23_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Kh23String).location())
    }

    #[inline(always)]
    pub unsafe fn h24_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Kh24String).location())
    }

    #[inline(always)]
    pub unsafe fn h_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhString).location())
    }

    #[inline(always)]
    pub unsafe fn half_ceil_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhalfCeilString).location())
    }

    #[inline(always)]
    pub unsafe fn half_even_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhalfEvenString).location())
    }

    #[inline(always)]
    pub unsafe fn half_expand_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhalfExpandString).location())
    }

    #[inline(always)]
    pub unsafe fn half_floor_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhalfFloorString).location())
    }

    #[inline(always)]
    pub unsafe fn half_trunc_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhalfTruncString).location())
    }

    #[inline(always)]
    pub unsafe fn has_indices_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhasIndicesString).location())
    }

    #[inline(always)]
    pub unsafe fn has_instance_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KhasInstanceSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn has_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhasString).location())
    }

    #[inline(always)]
    pub unsafe fn hash_seed(&self) -> Handle<ReadOnly<HashSeedWrapper>> {
        Handle::with_location(self.handle_at(RootIndex::HashSeed).location())
    }

    #[inline(always)]
    pub unsafe fn hash_seed_wrapper_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::HashSeedWrapperMap).location())
    }

    #[inline(always)]
    pub unsafe fn hash_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhashString).location())
    }

    #[inline(always)]
    pub unsafe fn hash_table_hole_value(&self) -> Handle<ReadOnly<HashTableHole>> {
        Handle::with_location(self.handle_at(RootIndex::HashTableHoleValue).location())
    }

    #[inline(always)]
    pub unsafe fn hash_table_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::HashTableMap).location())
    }

    #[inline(always)]
    pub unsafe fn heap_number_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::HeapNumberMap).location())
    }

    #[inline(always)]
    pub unsafe fn hole_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::HoleMap).location())
    }

    #[inline(always)]
    pub unsafe fn hole_nan_value(&self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::with_location(self.handle_at(RootIndex::HoleNanValue).location())
    }

    #[inline(always)]
    pub unsafe fn hour12_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Khour12String).location())
    }

    #[inline(always)]
    pub unsafe fn hour_cycle_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhourCycleString).location())
    }

    #[inline(always)]
    pub unsafe fn hour_cycles_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhourCyclesString).location())
    }

    #[inline(always)]
    pub unsafe fn hour_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhourString).location())
    }

    #[inline(always)]
    pub unsafe fn hours_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhoursDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn hours_in_day_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhoursInDayString).location())
    }

    #[inline(always)]
    pub unsafe fn hours_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KhoursString).location())
    }

    #[inline(always)]
    pub unsafe fn i_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KiString).location())
    }

    #[inline(always)]
    pub unsafe fn id_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KidString).location())
    }

    #[inline(always)]
    pub unsafe fn ideo_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KideoString).location())
    }

    #[inline(always)]
    pub unsafe fn ignore_case_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KignoreCaseString).location())
    }

    #[inline(always)]
    pub unsafe fn ignore_punctuation_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KignorePunctuationString).location())
    }

    #[inline(always)]
    pub unsafe fn illegal_access_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KillegalAccessString).location())
    }

    #[inline(always)]
    pub unsafe fn illegal_argument_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KillegalArgumentString).location())
    }

    #[inline(always)]
    pub unsafe fn immutable_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KimmutableString).location())
    }

    #[inline(always)]
    pub unsafe fn in_leap_year_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KinLeapYearString).location())
    }

    #[inline(always)]
    pub unsafe fn index_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KindexString).location())
    }

    #[inline(always)]
    pub unsafe fn indices_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KindicesString).location())
    }

    #[inline(always)]
    pub unsafe fn infinity_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KinfinityString).location())
    }

    #[inline(always)]
    pub unsafe fn infinity_value(&self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::with_location(self.handle_at(RootIndex::InfinityValue).location())
    }

    #[inline(always)]
    pub unsafe fn input_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KinputString).location())
    }

    #[inline(always)]
    pub unsafe fn instance_members_initializer_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KinstanceMembersInitializerString).location())
    }

    #[inline(always)]
    pub unsafe fn instruction_stream_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::InstructionStreamMap).location())
    }

    #[inline(always)]
    pub unsafe fn integer_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KintegerString).location())
    }

    #[inline(always)]
    pub unsafe fn interceptor_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::InterceptorInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn internalized_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::InternalizedOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn internalized_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::InternalizedTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn interpreter_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::InterpreterDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn interpreter_trampoline_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KinterpreterTrampolineSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn intl_fallback_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KintlFallbackSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn invalid_prototype_validity_cell(&self) -> Handle<ReadOnly<Cell>> {
        Handle::with_location(self.handle_at(RootIndex::InvalidPrototypeValidityCell).location())
    }

    #[inline(always)]
    pub unsafe fn ir_regexp_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::IrRegExpDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn is_extensible_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisExtensibleString).location())
    }

    #[inline(always)]
    pub unsafe fn is_word_like_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisWordLikeString).location())
    }

    #[inline(always)]
    pub unsafe fn is_concat_spreadable_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KisConcatSpreadableSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn iso8601_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Kiso8601String).location())
    }

    #[inline(always)]
    pub unsafe fn iso_day_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisoDayString).location())
    }

    #[inline(always)]
    pub unsafe fn iso_hour_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisoHourString).location())
    }

    #[inline(always)]
    pub unsafe fn iso_microsecond_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisoMicrosecondString).location())
    }

    #[inline(always)]
    pub unsafe fn iso_millisecond_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisoMillisecondString).location())
    }

    #[inline(always)]
    pub unsafe fn iso_minute_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisoMinuteString).location())
    }

    #[inline(always)]
    pub unsafe fn iso_month_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisoMonthString).location())
    }

    #[inline(always)]
    pub unsafe fn iso_nanosecond_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisoNanosecondString).location())
    }

    #[inline(always)]
    pub unsafe fn iso_second_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisoSecondString).location())
    }

    #[inline(always)]
    pub unsafe fn iso_year_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KisoYearString).location())
    }

    #[inline(always)]
    pub unsafe fn iterator_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KiteratorSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn j_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KjString).location())
    }

    #[inline(always)]
    pub unsafe fn js_memory_estimate_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KjsMemoryEstimateString).location())
    }

    #[inline(always)]
    pub unsafe fn js_memory_range_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KjsMemoryRangeString).location())
    }

    #[inline(always)]
    pub unsafe fn k_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KkString).location())
    }

    #[inline(always)]
    pub unsafe fn kana_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KkanaString).location())
    }

    #[inline(always)]
    pub unsafe fn keys_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KkeysString).location())
    }

    #[inline(always)]
    pub unsafe fn l_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlString).location())
    }

    #[inline(always)]
    pub unsafe fn language_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlanguageDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn language_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlanguageString).location())
    }

    #[inline(always)]
    pub unsafe fn largest_unit_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlargestUnitString).location())
    }

    #[inline(always)]
    pub unsafe fn last_index_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlastIndexString).location())
    }

    #[inline(always)]
    pub unsafe fn last_chunk_handling_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlastChunkHandlingString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_80_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_80String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_81_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_81String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_82_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_82String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_83_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_83String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_84_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_84String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_85_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_85String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_86_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_86String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_87_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_87String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_88_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_88String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_89_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_89String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_8a_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_8aString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_8b_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_8bString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_8c_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_8cString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_8d_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_8dString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_8e_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_8eString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_8f_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_8fString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_90_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_90String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_91_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_91String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_92_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_92String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_93_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_93String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_94_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_94String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_95_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_95String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_96_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_96String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_97_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_97String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_98_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_98String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_99_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_99String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_9a_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_9aString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_9b_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_9bString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_9c_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_9cString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_9d_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_9dString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_9e_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_9eString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_9f_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1_9fString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_a0_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1A0String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_a1_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1A1String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_a2_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1A2String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_a3_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1A3String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_a4_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1A4String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_a5_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1A5String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_a6_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1A6String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_a7_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1A7String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_a8_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1A8String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_a9_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1A9String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_aa_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1AaString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ab_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1AbString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ac_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1AcString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ad_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1AdString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ae_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1AeString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_af_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1AfString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_b0_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1B0String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_b1_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1B1String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_b2_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1B2String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_b3_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1B3String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_b4_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1B4String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_b5_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1B5String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_b6_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1B6String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_b7_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1B7String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_b8_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1B8String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_b9_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1B9String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ba_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1BaString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_bb_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1BbString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_bc_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1BcString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_bd_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1BdString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_be_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1BeString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_bf_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1BfString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_c0_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1C0String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_c1_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1C1String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_c2_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1C2String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_c3_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1C3String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_c4_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1C4String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_c5_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1C5String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_c6_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1C6String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_c7_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1C7String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_c8_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1C8String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_c9_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1C9String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ca_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1CaString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_cb_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1CbString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_cc_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1CcString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_cd_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1CdString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ce_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1CeString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_cf_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1CfString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_d0_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1D0String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_d1_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1D1String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_d2_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1D2String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_d3_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1D3String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_d4_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1D4String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_d5_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1D5String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_d6_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1D6String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_d7_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1D7String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_d8_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1D8String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_d9_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1D9String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_da_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1DaString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_db_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1DbString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_dc_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1DcString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_dd_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1DdString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_de_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1DeString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_df_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1DfString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_e0_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1E0String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_e1_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1E1String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_e2_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1E2String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_e3_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1E3String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_e4_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1E4String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_e5_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1E5String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_e6_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1E6String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_e7_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1E7String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_e8_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1E8String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_e9_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1E9String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ea_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1EaString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_eb_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1EbString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ec_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1EcString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ed_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1EdString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ee_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1EeString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ef_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1EfString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_f0_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1F0String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_f1_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1F1String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_f2_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1F2String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_f3_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1F3String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_f4_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1F4String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_f5_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1F5String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_f6_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1F6String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_f7_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1F7String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_f8_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1F8String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_f9_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1F9String).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_fa_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1FaString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_fb_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1FbString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_fc_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1FcString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_fd_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1FdString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_fe_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1FeString).location())
    }

    #[inline(always)]
    pub unsafe fn latin1_ff_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Klatin1FfString).location())
    }

    #[inline(always)]
    pub unsafe fn length_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlengthString).location())
    }

    #[inline(always)]
    pub unsafe fn less_precision_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlessPrecisionString).location())
    }

    #[inline(always)]
    pub unsafe fn less_than_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlessThanString).location())
    }

    #[inline(always)]
    pub unsafe fn let_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KletString).location())
    }

    #[inline(always)]
    pub unsafe fn letter_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KletterString).location())
    }

    #[inline(always)]
    pub unsafe fn line_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlineString).location())
    }

    #[inline(always)]
    pub unsafe fn linear_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlinearString).location())
    }

    #[inline(always)]
    pub unsafe fn list_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlistString).location())
    }

    #[inline(always)]
    pub unsafe fn literal_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KliteralString).location())
    }

    #[inline(always)]
    pub unsafe fn load_handler1_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::LoadHandler1Map).location())
    }

    #[inline(always)]
    pub unsafe fn load_handler2_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::LoadHandler2Map).location())
    }

    #[inline(always)]
    pub unsafe fn load_handler3_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::LoadHandler3Map).location())
    }

    #[inline(always)]
    pub unsafe fn load_handler4_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::LoadHandler4Map).location())
    }

    #[inline(always)]
    pub unsafe fn load_handler5_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::LoadHandler5Map).location())
    }

    #[inline(always)]
    pub unsafe fn locale_matcher_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlocaleMatcherString).location())
    }

    #[inline(always)]
    pub unsafe fn locale_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlocaleString).location())
    }

    #[inline(always)]
    pub unsafe fn long_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlongString).location())
    }

    #[inline(always)]
    pub unsafe fn loose_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlooseString).location())
    }

    #[inline(always)]
    pub unsafe fn lower_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KlowerString).location())
    }

    #[inline(always)]
    pub unsafe fn ltr_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KltrString).location())
    }

    #[inline(always)]
    pub unsafe fn m_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmString).location())
    }

    #[inline(always)]
    pub unsafe fn many_closures_cell(&self) -> Handle<ReadOnly<FeedbackCell>> {
        Handle::with_location(self.handle_at(RootIndex::ManyClosuresCell).location())
    }

    #[inline(always)]
    pub unsafe fn many_closures_cell_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ManyClosuresCellMap).location())
    }

    #[inline(always)]
    pub unsafe fn match_all_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KmatchAllSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn match_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KmatchSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn max_byte_length_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmaxByteLengthString).location())
    }

    #[inline(always)]
    pub unsafe fn max_safe_integer(&self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::with_location(self.handle_at(RootIndex::MaxSafeInteger).location())
    }

    #[inline(always)]
    pub unsafe fn max_uint_32(&self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::with_location(self.handle_at(RootIndex::MaxUInt32).location())
    }

    #[inline(always)]
    pub unsafe fn maximum_fraction_digits_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmaximumFractionDigitsString).location())
    }

    #[inline(always)]
    pub unsafe fn maximum_significant_digits_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmaximumSignificantDigitsString).location())
    }

    #[inline(always)]
    pub unsafe fn medium_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmediumString).location())
    }

    #[inline(always)]
    pub unsafe fn mega_dom_handler_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::MegaDomHandlerMap).location())
    }

    #[inline(always)]
    pub unsafe fn mega_dom_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KmegaDomSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn megamorphic_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KmegamorphicSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn merge_fields_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmergeFieldsString).location())
    }

    #[inline(always)]
    pub unsafe fn message_object_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::JSMessageObjectMap).location())
    }

    #[inline(always)]
    pub unsafe fn message_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmessageString).location())
    }

    #[inline(always)]
    pub unsafe fn meta_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::MetaMap).location())
    }

    #[inline(always)]
    pub unsafe fn meta_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmetaString).location())
    }

    #[inline(always)]
    pub unsafe fn microsecond_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmicrosecondString).location())
    }

    #[inline(always)]
    pub unsafe fn microseconds_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmicrosecondsDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn microseconds_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmicrosecondsString).location())
    }

    #[inline(always)]
    pub unsafe fn millisecond_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmillisecondString).location())
    }

    #[inline(always)]
    pub unsafe fn milliseconds_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmillisecondsDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn milliseconds_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmillisecondsString).location())
    }

    #[inline(always)]
    pub unsafe fn min2_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Kmin2String).location())
    }

    #[inline(always)]
    pub unsafe fn minimal_days_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KminimalDaysString).location())
    }

    #[inline(always)]
    pub unsafe fn minimum_fraction_digits_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KminimumFractionDigitsString).location())
    }

    #[inline(always)]
    pub unsafe fn minimum_integer_digits_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KminimumIntegerDigitsString).location())
    }

    #[inline(always)]
    pub unsafe fn minimum_significant_digits_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KminimumSignificantDigitsString).location())
    }

    #[inline(always)]
    pub unsafe fn minus_sign_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KminusSignString).location())
    }

    #[inline(always)]
    pub unsafe fn minus_0(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::Kminus0).location())
    }

    #[inline(always)]
    pub unsafe fn minus_infinity_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KminusInfinityString).location())
    }

    #[inline(always)]
    pub unsafe fn minus_infinity_value(&self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::with_location(self.handle_at(RootIndex::MinusInfinityValue).location())
    }

    #[inline(always)]
    pub unsafe fn minus_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KminusString).location())
    }

    #[inline(always)]
    pub unsafe fn minus_zero_value(&self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::with_location(self.handle_at(RootIndex::MinusZeroValue).location())
    }

    #[inline(always)]
    pub unsafe fn minute_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KminuteString).location())
    }

    #[inline(always)]
    pub unsafe fn minutes_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KminutesDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn minutes_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KminutesString).location())
    }

    #[inline(always)]
    pub unsafe fn module_info_entry_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SourceTextModuleInfoEntryMap).location())
    }

    #[inline(always)]
    pub unsafe fn module_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ModuleInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn module_request_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ModuleRequestMap).location())
    }

    #[inline(always)]
    pub unsafe fn month_code_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmonthCodeString).location())
    }

    #[inline(always)]
    pub unsafe fn month_day_from_fields_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmonthDayFromFieldsString).location())
    }

    #[inline(always)]
    pub unsafe fn month_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmonthString).location())
    }

    #[inline(always)]
    pub unsafe fn months_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmonthsDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn months_in_year_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmonthsInYearString).location())
    }

    #[inline(always)]
    pub unsafe fn months_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmonthsString).location())
    }

    #[inline(always)]
    pub unsafe fn more_precision_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmorePrecisionString).location())
    }

    #[inline(always)]
    pub unsafe fn multiline_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KmultilineString).location())
    }

    #[inline(always)]
    pub unsafe fn n_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnString).location())
    }

    #[inline(always)]
    pub unsafe fn name_dictionary_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::NameDictionaryMap).location())
    }

    #[inline(always)]
    pub unsafe fn name_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnameString).location())
    }

    #[inline(always)]
    pub unsafe fn name_to_index_hash_table_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::NameToIndexHashTableMap).location())
    }

    #[inline(always)]
    pub unsafe fn nan_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnanString).location())
    }

    #[inline(always)]
    pub unsafe fn nan_value(&self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::with_location(self.handle_at(RootIndex::NanValue).location())
    }

    #[inline(always)]
    pub unsafe fn nanosecond_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnanosecondString).location())
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnanosecondsDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnanosecondsString).location())
    }

    #[inline(always)]
    pub unsafe fn narrow_symbol_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnarrowSymbolString).location())
    }

    #[inline(always)]
    pub unsafe fn narrow_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnarrowString).location())
    }

    #[inline(always)]
    pub unsafe fn native_context_index_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KnativeContextIndexSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn native_scope_info(&self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::with_location(self.handle_at(RootIndex::NativeScopeInfo).location())
    }

    #[inline(always)]
    pub unsafe fn native_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnativeString).location())
    }

    #[inline(always)]
    pub unsafe fn negative_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnegativeString).location())
    }

    #[inline(always)]
    pub unsafe fn never_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KneverString).location())
    }

    #[inline(always)]
    pub unsafe fn next_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnextString).location())
    }

    #[inline(always)]
    pub unsafe fn nine_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnineString).location())
    }

    #[inline(always)]
    pub unsafe fn no_closures_cell_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::NoClosuresCellMap).location())
    }

    #[inline(always)]
    pub unsafe fn none_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnoneString).location())
    }

    #[inline(always)]
    pub unsafe fn nonextensible_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KnonextensibleSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn noop_indexed_interceptor_info(&self) -> Handle<ReadOnly<InterceptorInfo>> {
        Handle::with_location(self.handle_at(RootIndex::NoOpIndexedInterceptorInfo).location())
    }

    #[inline(always)]
    pub unsafe fn noop_named_interceptor_info(&self) -> Handle<ReadOnly<InterceptorInfo>> {
        Handle::with_location(self.handle_at(RootIndex::NoOpNamedInterceptorInfo).location())
    }

    #[inline(always)]
    pub unsafe fn normal_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnormalString).location())
    }

    #[inline(always)]
    pub unsafe fn not_equal_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnotEqualString).location())
    }

    #[inline(always)]
    pub unsafe fn not_mapped_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KnotMappedSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn notation_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnotationString).location())
    }

    #[inline(always)]
    pub unsafe fn null_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::NullMap).location())
    }

    #[inline(always)]
    pub unsafe fn null_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnullString).location())
    }

    #[inline(always)]
    pub unsafe fn null_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnullToString).location())
    }

    #[inline(always)]
    pub unsafe fn null_value(&self) -> Handle<ReadOnly<Null>> {
        Handle::with_location(self.handle_at(RootIndex::NullValue).location())
    }

    #[inline(always)]
    pub unsafe fn number_dictionary_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::NumberDictionaryMap).location())
    }

    #[inline(always)]
    pub unsafe fn number_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnumberString).location())
    }

    #[inline(always)]
    pub unsafe fn number_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnumberToString).location())
    }

    #[inline(always)]
    pub unsafe fn numbering_system_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnumberingSystemString).location())
    }

    #[inline(always)]
    pub unsafe fn numbering_systems_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnumberingSystemsString).location())
    }

    #[inline(always)]
    pub unsafe fn numeric_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KnumericString).location())
    }

    #[inline(always)]
    pub unsafe fn o_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KoString).location())
    }

    #[inline(always)]
    pub unsafe fn object_boilerplate_description_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ObjectBoilerplateDescriptionMap).location())
    }

    #[inline(always)]
    pub unsafe fn object_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KobjectString).location())
    }

    #[inline(always)]
    pub unsafe fn object_template_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ObjectTemplateInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn object_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KobjectToString).location())
    }

    #[inline(always)]
    pub unsafe fn offset_nanoseconds_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KoffsetNanosecondsString).location())
    }

    #[inline(always)]
    pub unsafe fn offset_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KoffsetString).location())
    }

    #[inline(always)]
    pub unsafe fn ok_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KokString).location())
    }

    #[inline(always)]
    pub unsafe fn on_heap_basic_block_profiler_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::OnHeapBasicBlockProfilerDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn one_closure_cell_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::OneClosureCellMap).location())
    }

    #[inline(always)]
    pub unsafe fn one_pointer_filler_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::OnePointerFillerMap).location())
    }

    #[inline(always)]
    pub unsafe fn one_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KoneString).location())
    }

    #[inline(always)]
    pub unsafe fn open_brace_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KopenBraceString).location())
    }

    #[inline(always)]
    pub unsafe fn open_bracket_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KopenBracketString).location())
    }

    #[inline(always)]
    pub unsafe fn open_parenthesis_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KopenParenthesisString).location())
    }

    #[inline(always)]
    pub unsafe fn optimized_out(&self) -> Handle<ReadOnly<OptimizedOut>> {
        Handle::with_location(self.handle_at(RootIndex::OptimizedOut).location())
    }

    #[inline(always)]
    pub unsafe fn ordered_hash_map_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::OrderedHashMapMap).location())
    }

    #[inline(always)]
    pub unsafe fn ordered_hash_set_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::OrderedHashSetMap).location())
    }

    #[inline(always)]
    pub unsafe fn ordered_name_dictionary_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::OrderedNameDictionaryMap).location())
    }

    #[inline(always)]
    pub unsafe fn ordinal_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KordinalString).location())
    }

    #[inline(always)]
    pub unsafe fn other_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KotherString).location())
    }

    #[inline(always)]
    pub unsafe fn overflow_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KoverflowString).location())
    }

    #[inline(always)]
    pub unsafe fn own_keys_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KownKeysString).location())
    }

    #[inline(always)]
    pub unsafe fn p_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KpString).location())
    }

    #[inline(always)]
    pub unsafe fn percent_sign_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KpercentSignString).location())
    }

    #[inline(always)]
    pub unsafe fn percent_sign_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KpercentSignString_).location())
    }

    #[inline(always)]
    pub unsafe fn percent_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KpercentString).location())
    }

    #[inline(always)]
    pub unsafe fn pipe_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KpipeString).location())
    }

    #[inline(always)]
    pub unsafe fn plain_date_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KplainDateString).location())
    }

    #[inline(always)]
    pub unsafe fn plain_time_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KplainTimeString).location())
    }

    #[inline(always)]
    pub unsafe fn plus_sign_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KplusSignString).location())
    }

    #[inline(always)]
    pub unsafe fn plus_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KplusString).location())
    }

    #[inline(always)]
    pub unsafe fn position_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KpositionString).location())
    }

    #[inline(always)]
    pub unsafe fn preallocated_number_string_table(&self) -> Handle<ReadOnly<FixedArray>> {
        Handle::with_location(self.handle_at(RootIndex::PreallocatedNumberStringTable).location())
    }

    #[inline(always)]
    pub unsafe fn preparse_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::PreparseDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn prevent_extensions_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KpreventExtensionsString).location())
    }

    #[inline(always)]
    pub unsafe fn private_constructor_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KprivateConstructorString).location())
    }

    #[inline(always)]
    pub unsafe fn promise_awaited_by_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KpromiseAwaitedBySymbol).location())
    }

    #[inline(always)]
    pub unsafe fn promise_capability_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::PromiseCapabilityMap).location())
    }

    #[inline(always)]
    pub unsafe fn promise_debug_message_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KpromiseDebugMessageSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn promise_forwarding_handler_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KpromiseForwardingHandlerSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn promise_fulfill_reaction_job_task_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::PromiseFulfillReactionJobTaskMap).location())
    }

    #[inline(always)]
    pub unsafe fn promise_handled_by_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KpromiseHandledBySymbol).location())
    }

    #[inline(always)]
    pub unsafe fn promise_hole_value(&self) -> Handle<ReadOnly<PromiseHole>> {
        Handle::with_location(self.handle_at(RootIndex::PromiseHoleValue).location())
    }

    #[inline(always)]
    pub unsafe fn promise_reaction_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::PromiseReactionMap).location())
    }

    #[inline(always)]
    pub unsafe fn promise_reject_reaction_job_task_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::PromiseRejectReactionJobTaskMap).location())
    }

    #[inline(always)]
    pub unsafe fn promise_resolve_thenable_job_task_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::PromiseResolveThenableJobTaskMap).location())
    }

    #[inline(always)]
    pub unsafe fn promise_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KpromiseString).location())
    }

    #[inline(always)]
    pub unsafe fn property_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::PropertyArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn property_cell_hole_value(&self) -> Handle<ReadOnly<PropertyCellHole>> {
        Handle::with_location(self.handle_at(RootIndex::PropertyCellHoleValue).location())
    }

    #[inline(always)]
    pub unsafe fn property_descriptor_object_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::PropertyDescriptorObjectMap).location())
    }

    #[inline(always)]
    pub unsafe fn protected_fixed_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ProtectedFixedArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn protected_weak_fixed_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ProtectedWeakFixedArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn proto_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KprotoString).location())
    }

    #[inline(always)]
    pub unsafe fn prototype_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::PrototypeInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn prototype_shared_closure_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::PrototypeSharedClosureInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn prototype_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KprototypeString).location())
    }

    #[inline(always)]
    pub unsafe fn proxy_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KproxyString).location())
    }

    #[inline(always)]
    pub unsafe fn q_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KqString).location())
    }

    #[inline(always)]
    pub unsafe fn quarter_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KquarterString).location())
    }

    #[inline(always)]
    pub unsafe fn query_colon_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KqueryColonString).location())
    }

    #[inline(always)]
    pub unsafe fn question_mark_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KquestionMarkString).location())
    }

    #[inline(always)]
    pub unsafe fn r_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KrString).location())
    }

    #[inline(always)]
    pub unsafe fn raw_json_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KrawJsonString).location())
    }

    #[inline(always)]
    pub unsafe fn raw_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KrawString).location())
    }

    #[inline(always)]
    pub unsafe fn read_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KreadString).location())
    }

    #[inline(always)]
    pub unsafe fn regexp_boilerplate_description_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::RegExpBoilerplateDescriptionMap).location())
    }

    #[inline(always)]
    pub unsafe fn regexp_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::RegExpDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn regexp_data_wrapper_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::RegExpDataWrapperMap).location())
    }

    #[inline(always)]
    pub unsafe fn regexp_match_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::RegExpMatchInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_input_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KregexpResultRegexpInputSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_last_index_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KregexpResultRegexpLastIndexSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn regexp_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KregexpToString).location())
    }

    #[inline(always)]
    pub unsafe fn region_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KregionString).location())
    }

    #[inline(always)]
    pub unsafe fn registered_symbol_table_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::RegisteredSymbolTableMap).location())
    }

    #[inline(always)]
    pub unsafe fn reject_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KrejectString).location())
    }

    #[inline(always)]
    pub unsafe fn related_year_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KrelatedYearString).location())
    }

    #[inline(always)]
    pub unsafe fn relative_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KrelativeToString).location())
    }

    #[inline(always)]
    pub unsafe fn replace_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KreplaceSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn resizable_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KresizableString).location())
    }

    #[inline(always)]
    pub unsafe fn resolve_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KresolveString).location())
    }

    #[inline(always)]
    pub unsafe fn return_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KreturnString).location())
    }

    #[inline(always)]
    pub unsafe fn revoke_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KrevokeString).location())
    }

    #[inline(always)]
    pub unsafe fn rounding_increment_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KroundingIncrementString).location())
    }

    #[inline(always)]
    pub unsafe fn rounding_mode_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KroundingModeString).location())
    }

    #[inline(always)]
    pub unsafe fn rounding_priority_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KroundingPriorityString).location())
    }

    #[inline(always)]
    pub unsafe fn rtl_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KrtlString).location())
    }

    #[inline(always)]
    pub unsafe fn s_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsString).location())
    }

    #[inline(always)]
    pub unsafe fn scientific_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KscientificString).location())
    }

    #[inline(always)]
    pub unsafe fn scope_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ScopeInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn script_context_table_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ScriptContextTableMap).location())
    }

    #[inline(always)]
    pub unsafe fn script_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ScriptMap).location())
    }

    #[inline(always)]
    pub unsafe fn script_or_module_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ScriptOrModuleMap).location())
    }

    #[inline(always)]
    pub unsafe fn script_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KscriptString).location())
    }

    #[inline(always)]
    pub unsafe fn sealed_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KsealedSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn search_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KsearchSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn second_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsecondString).location())
    }

    #[inline(always)]
    pub unsafe fn seconds_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsecondsDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn seconds_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsecondsString).location())
    }

    #[inline(always)]
    pub unsafe fn segment_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsegmentString).location())
    }

    #[inline(always)]
    pub unsafe fn self_reference_marker(&self) -> Handle<ReadOnly<SelfReferenceMarker>> {
        Handle::with_location(self.handle_at(RootIndex::SelfReferenceMarker).location())
    }

    #[inline(always)]
    pub unsafe fn semicolon_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsemicolonString).location())
    }

    #[inline(always)]
    pub unsafe fn sensitivity_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsensitivityString).location())
    }

    #[inline(always)]
    pub unsafe fn sentence_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsentenceString).location())
    }

    #[inline(always)]
    pub unsafe fn sep_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsepString).location())
    }

    #[inline(always)]
    pub unsafe fn seq_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SeqOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn seq_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SeqTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn set_prototype_of_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsetPrototypeOfString).location())
    }

    #[inline(always)]
    pub unsafe fn set_space_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsetSpaceString).location())
    }

    #[inline(always)]
    pub unsafe fn set_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsetString).location())
    }

    #[inline(always)]
    pub unsafe fn seven_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsevenString).location())
    }

    #[inline(always)]
    pub unsafe fn shadow_realm_scope_info(&self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::with_location(self.handle_at(RootIndex::ShadowRealmScopeInfo).location())
    }

    #[inline(always)]
    pub unsafe fn shared_external_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SharedExternalOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn shared_external_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SharedExternalTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn shared_function_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SharedFunctionInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn shared_function_info_wrapper_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SharedFunctionInfoWrapperMap).location())
    }

    #[inline(always)]
    pub unsafe fn shared_seq_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SharedSeqOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn shared_seq_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SharedSeqTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn shared_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsharedString).location())
    }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SharedUncachedExternalOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SharedUncachedExternalTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn short_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KshortString).location())
    }

    #[inline(always)]
    pub unsafe fn sign_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsignDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn sign_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsignString).location())
    }

    #[inline(always)]
    pub unsafe fn simple_name_dictionary_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SimpleNameDictionaryMap).location())
    }

    #[inline(always)]
    pub unsafe fn simple_number_dictionary_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SimpleNumberDictionaryMap).location())
    }

    #[inline(always)]
    pub unsafe fn single_quote_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsingleQuoteString).location())
    }

    #[inline(always)]
    pub unsafe fn six_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsixString).location())
    }

    #[inline(always)]
    pub unsafe fn size_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsizeString).location())
    }

    #[inline(always)]
    pub unsafe fn slash_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KslashString).location())
    }

    #[inline(always)]
    pub unsafe fn sliced_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SlicedOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn sliced_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SlicedTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn sloppy_arguments_elements_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SloppyArgumentsElementsMap).location())
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_map_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SmallOrderedHashMapMap).location())
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_set_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SmallOrderedHashSetMap).location())
    }

    #[inline(always)]
    pub unsafe fn small_ordered_name_dictionary_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SmallOrderedNameDictionaryMap).location())
    }

    #[inline(always)]
    pub unsafe fn smallest_unit_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsmallestUnitString).location())
    }

    #[inline(always)]
    pub unsafe fn smi_max_value_plus_one(&self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::with_location(self.handle_at(RootIndex::SmiMaxValuePlusOne).location())
    }

    #[inline(always)]
    pub unsafe fn smi_min_value(&self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::with_location(self.handle_at(RootIndex::SmiMinValue).location())
    }

    #[inline(always)]
    pub unsafe fn sort_state_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SortStateMap).location())
    }

    #[inline(always)]
    pub unsafe fn source_text_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsourceTextString).location())
    }

    #[inline(always)]
    pub unsafe fn source_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsourceString).location())
    }

    #[inline(always)]
    pub unsafe fn source_text_module_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SourceTextModuleMap).location())
    }

    #[inline(always)]
    pub unsafe fn space_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KspaceString).location())
    }

    #[inline(always)]
    pub unsafe fn species_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KspeciesSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn split_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KsplitSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn stack_trace_limit_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstackTraceLimitString).location())
    }

    #[inline(always)]
    pub unsafe fn stack_frame_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::StackFrameInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn stack_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstackString).location())
    }

    #[inline(always)]
    pub unsafe fn stack_trace_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::StackTraceInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn stale_register(&self) -> Handle<ReadOnly<StaleRegister>> {
        Handle::with_location(self.handle_at(RootIndex::StaleRegister).location())
    }

    #[inline(always)]
    pub unsafe fn standard_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstandardString).location())
    }

    #[inline(always)]
    pub unsafe fn start_range_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstartRangeString).location())
    }

    #[inline(always)]
    pub unsafe fn static_initializer_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstaticInitializerString).location())
    }

    #[inline(always)]
    pub unsafe fn sticky_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstickyString).location())
    }

    #[inline(always)]
    pub unsafe fn store_handler0_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::StoreHandler0Map).location())
    }

    #[inline(always)]
    pub unsafe fn store_handler1_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::StoreHandler1Map).location())
    }

    #[inline(always)]
    pub unsafe fn store_handler2_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::StoreHandler2Map).location())
    }

    #[inline(always)]
    pub unsafe fn store_handler3_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::StoreHandler3Map).location())
    }

    #[inline(always)]
    pub unsafe fn strict_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstrictString).location())
    }

    #[inline(always)]
    pub unsafe fn string_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstringString).location())
    }

    #[inline(always)]
    pub unsafe fn string_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstringToString).location())
    }

    #[inline(always)]
    pub unsafe fn strip_if_integer_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstripIfIntegerString).location())
    }

    #[inline(always)]
    pub unsafe fn style_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KstyleString).location())
    }

    #[inline(always)]
    pub unsafe fn suppressed_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsuppressedString).location())
    }

    #[inline(always)]
    pub unsafe fn swiss_name_dictionary_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SwissNameDictionaryMap).location())
    }

    #[inline(always)]
    pub unsafe fn symbol_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SymbolMap).location())
    }

    #[inline(always)]
    pub unsafe fn symbol_species_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsymbolSpeciesString).location())
    }

    #[inline(always)]
    pub unsafe fn symbol_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KsymbolString).location())
    }

    #[inline(always)]
    pub unsafe fn synthetic_module_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::SyntheticModuleMap).location())
    }

    #[inline(always)]
    pub unsafe fn t_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtString).location())
    }

    #[inline(always)]
    pub unsafe fn target_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtargetString).location())
    }

    #[inline(always)]
    pub unsafe fn tdz_hole_value(&self) -> Handle<ReadOnly<TdzHole>> {
        Handle::with_location(self.handle_at(RootIndex::TdzHoleValue).location())
    }

    #[inline(always)]
    pub unsafe fn template_literal_function_literal_id_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KtemplateLiteralFunctionLiteralIdSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn template_literal_slot_id_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KtemplateLiteralSlotIdSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn template_object_description_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TemplateObjectDescriptionMap).location())
    }

    #[inline(always)]
    pub unsafe fn term_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtermString).location())
    }

    #[inline(always)]
    pub unsafe fn termination_exception(&self) -> Handle<ReadOnly<TerminationException>> {
        Handle::with_location(self.handle_at(RootIndex::TerminationException).location())
    }

    #[inline(always)]
    pub unsafe fn text_info_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtextInfoString).location())
    }

    #[inline(always)]
    pub unsafe fn the_hole_value(&self) -> Handle<ReadOnly<TheHole>> {
        Handle::with_location(self.handle_at(RootIndex::TheHoleValue).location())
    }

    #[inline(always)]
    pub unsafe fn then_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KthenString).location())
    }

    #[inline(always)]
    pub unsafe fn thin_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ThinOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn thin_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::ThinTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn this_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KthisString).location())
    }

    #[inline(always)]
    pub unsafe fn three_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KthreeString).location())
    }

    #[inline(always)]
    pub unsafe fn throw_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KthrowString).location())
    }

    #[inline(always)]
    pub unsafe fn tilde_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtildeString).location())
    }

    #[inline(always)]
    pub unsafe fn time_style_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtimeStyleString).location())
    }

    #[inline(always)]
    pub unsafe fn time_zone_id_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtimeZoneIdString).location())
    }

    #[inline(always)]
    pub unsafe fn time_zone_name_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtimeZoneNameString).location())
    }

    #[inline(always)]
    pub unsafe fn time_zone_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtimeZoneString).location())
    }

    #[inline(always)]
    pub unsafe fn time_zones_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtimeZonesString).location())
    }

    #[inline(always)]
    pub unsafe fn timed_out_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtimedOutString).location())
    }

    #[inline(always)]
    pub unsafe fn to_json_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtoJSONString).location())
    }

    #[inline(always)]
    pub unsafe fn to_string_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtoStringString).location())
    }

    #[inline(always)]
    pub unsafe fn to_primitive_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KtoPrimitiveSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn to_string_tag_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KtoStringTagSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn total_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtotalString).location())
    }

    #[inline(always)]
    pub unsafe fn trailing_zero_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtrailingZeroDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn transition_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TransitionArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn true_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtrueString).location())
    }

    #[inline(always)]
    pub unsafe fn true_value(&self) -> Handle<ReadOnly<True>> {
        Handle::with_location(self.handle_at(RootIndex::TrueValue).location())
    }

    #[inline(always)]
    pub unsafe fn trunc_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtruncString).location())
    }

    #[inline(always)]
    pub unsafe fn trusted_byte_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TrustedByteArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn trusted_fixed_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TrustedFixedArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn trusted_foreign_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TrustedForeignMap).location())
    }

    #[inline(always)]
    pub unsafe fn trusted_weak_fixed_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TrustedWeakFixedArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn tuple2_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::Tuple2Map).location())
    }

    #[inline(always)]
    pub unsafe fn turbofan_bitset_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurbofanBitsetTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn turbofan_heap_constant_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurbofanHeapConstantTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn turbofan_other_number_constant_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurbofanOtherNumberConstantTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn turbofan_range_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurbofanRangeTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn turbofan_union_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurbofanUnionTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn turboshaft_float64range_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurboshaftFloat64RangeTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn turboshaft_float64set_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurboshaftFloat64SetTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32range_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurboshaftWord32RangeTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32set_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurboshaftWord32SetTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64range_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurboshaftWord64RangeTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64set_type_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TurboshaftWord64SetTypeMap).location())
    }

    #[inline(always)]
    pub unsafe fn two_digit_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtwoDigitString).location())
    }

    #[inline(always)]
    pub unsafe fn two_pointer_filler_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::TwoPointerFillerMap).location())
    }

    #[inline(always)]
    pub unsafe fn two_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtwoString).location())
    }

    #[inline(always)]
    pub unsafe fn type_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KtypeString).location())
    }

    #[inline(always)]
    pub unsafe fn u_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KuString).location())
    }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::UncachedExternalInternalizedOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::UncachedExternalInternalizedTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn uncached_external_one_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::UncachedExternalOneByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn uncached_external_two_byte_string_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::UncachedExternalTwoByteStringMap).location())
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::UncompiledDataWithPreparseDataAndJobMap).location())
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::UncompiledDataWithPreparseDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::UncompiledDataWithoutPreparseDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::UncompiledDataWithoutPreparseDataWithJobMap).location())
    }

    #[inline(always)]
    pub unsafe fn undefined_context_cell(&self) -> Handle<ReadOnly<ContextCell>> {
        Handle::with_location(self.handle_at(RootIndex::UndefinedContextCell).location())
    }

    #[inline(always)]
    pub unsafe fn undefined_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::UndefinedMap).location())
    }

    #[inline(always)]
    pub unsafe fn undefined_nan_value(&self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::with_location(self.handle_at(RootIndex::UndefinedNanValue).location())
    }

    #[inline(always)]
    pub unsafe fn undefined_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KundefinedString).location())
    }

    #[inline(always)]
    pub unsafe fn undefined_to_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KundefinedToString).location())
    }

    #[inline(always)]
    pub unsafe fn undefined_value(&self) -> Handle<ReadOnly<Undefined>> {
        Handle::with_location(self.handle_at(RootIndex::UndefinedValue).location())
    }

    #[inline(always)]
    pub unsafe fn underscore_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KunderscoreString).location())
    }

    #[inline(always)]
    pub unsafe fn unicode_sets_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KunicodeSetsString).location())
    }

    #[inline(always)]
    pub unsafe fn unicode_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KunicodeString).location())
    }

    #[inline(always)]
    pub unsafe fn uninitialized_heap_number_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::UninitializedHeapNumberMap).location())
    }

    #[inline(always)]
    pub unsafe fn uninitialized_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KuninitializedSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn uninitialized_value(&self) -> Handle<ReadOnly<UninitializedHole>> {
        Handle::with_location(self.handle_at(RootIndex::UninitializedValue).location())
    }

    #[inline(always)]
    pub unsafe fn unit_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KunitDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn unit_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KunitString).location())
    }

    #[inline(always)]
    pub unsafe fn unknown_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KunknownString).location())
    }

    #[inline(always)]
    pub unsafe fn unscopables_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KunscopablesSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn upper_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KupperString).location())
    }

    #[inline(always)]
    pub unsafe fn usage_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KusageString).location())
    }

    #[inline(always)]
    pub unsafe fn use_grouping_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KuseGroupingString).location())
    }

    #[inline(always)]
    pub unsafe fn v_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KvString).location())
    }

    #[inline(always)]
    pub unsafe fn value_of_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KvalueOfString).location())
    }

    #[inline(always)]
    pub unsafe fn value_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KvalueString).location())
    }

    #[inline(always)]
    pub unsafe fn variants_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KvariantsString).location())
    }

    #[inline(always)]
    pub unsafe fn w_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KwString).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_capi_function_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmCapiFunctionDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_continuation_object_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmContinuationObjectMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_cross_instance_call_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KwasmCrossInstanceCallSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_cache_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KwasmDebugProxyCacheSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_names_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KwasmDebugProxyNamesSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_for_imports_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmDispatchTableForImportsMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmDispatchTableMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmExceptionTagMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KwasmExceptionTagSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_values_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KwasmExceptionValuesSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_exported_function_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmExportedFunctionDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_fast_api_call_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmFastApiCallDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_func_ref_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmFuncRefMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_import_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmImportDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_internal_function_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmInternalFunctionMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_null(&self) -> Handle<ReadOnly<WasmNull>> {
        Handle::with_location(self.handle_at(RootIndex::WasmNull).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_null_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmNullMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_resume_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmResumeDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_stack_object_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmStackObjectMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_string_view_iter_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmStringViewIterMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_suspender_object_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmSuspenderObjectMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_trusted_instance_data_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmTrustedInstanceDataMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_type_info_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WasmTypeInfoMap).location())
    }

    #[inline(always)]
    pub unsafe fn wasm_uncatchable_symbol(&self) -> Handle<ReadOnly<Symbol>> {
        Handle::with_location(self.handle_at(RootIndex::KwasmUncatchableSymbol).location())
    }

    #[inline(always)]
    pub unsafe fn weak_array_list_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WeakArrayListMap).location())
    }

    #[inline(always)]
    pub unsafe fn weak_cell_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WeakCellMap).location())
    }

    #[inline(always)]
    pub unsafe fn weak_fixed_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WeakFixedArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn weak_homomorphic_fixed_array_map(&self) -> Handle<ReadOnly<Map>> {
        Handle::with_location(self.handle_at(RootIndex::WeakHomomorphicFixedArrayMap).location())
    }

    #[inline(always)]
    pub unsafe fn week_info_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KweekInfoString).location())
    }

    #[inline(always)]
    pub unsafe fn week_of_year_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KweekOfYearString).location())
    }

    #[inline(always)]
    pub unsafe fn week_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KweekString).location())
    }

    #[inline(always)]
    pub unsafe fn weekday_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KweekdayString).location())
    }

    #[inline(always)]
    pub unsafe fn weekend_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KweekendString).location())
    }

    #[inline(always)]
    pub unsafe fn weeks_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KweeksDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn weeks_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KweeksString).location())
    }

    #[inline(always)]
    pub unsafe fn with_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KwithString).location())
    }

    #[inline(always)]
    pub unsafe fn word_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KwordString).location())
    }

    #[inline(always)]
    pub unsafe fn writable_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KwritableString).location())
    }

    #[inline(always)]
    pub unsafe fn written_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KwrittenString).location())
    }

    #[inline(always)]
    pub unsafe fn x_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KxString).location())
    }

    #[inline(always)]
    pub unsafe fn y_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KyString).location())
    }

    #[inline(always)]
    pub unsafe fn year_month_from_fields_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KyearMonthFromFieldsString).location())
    }

    #[inline(always)]
    pub unsafe fn year_name_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KyearNameString).location())
    }

    #[inline(always)]
    pub unsafe fn year_of_week_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KyearOfWeekString).location())
    }

    #[inline(always)]
    pub unsafe fn year_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KyearString).location())
    }

    #[inline(always)]
    pub unsafe fn years_display_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KyearsDisplayString).location())
    }

    #[inline(always)]
    pub unsafe fn years_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KyearsString).location())
    }

    #[inline(always)]
    pub unsafe fn z_string_2(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KzString).location())
    }

    #[inline(always)]
    pub unsafe fn zero_string(&self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.handle_at(RootIndex::KzeroString).location())
    }

    #[inline(always)]
    pub unsafe fn handle_at(&self, index: RootIndex) -> Handle<Object> { Handle::with_location(self.index_mut(index)) }
}

#[inline]
pub unsafe fn get_read_only_roots() -> ReadOnlyRoots {
    let shared_ro_heap = IsolateGroup::current().shared_read_only_heap();
    // If this check fails in code that runs during initialization use
    // early_get_read_only_roots instead.
    rt::dcheck!(!shared_ro_heap.is_null() && shared_ro_heap.roots_init_complete());
    ReadOnlyRoots::new(shared_ro_heap.read_only_roots.p().cast())
}

impl ReadOnlyRoots {
    #[inline(always)]
    pub unsafe fn from_heap(heap: Ptr<Heap>) -> Self { Self::from_isolate(Isolate::from_heap(heap)) }

    pub unsafe fn new_raw(p0: *mut Heap) -> Self { Self::from_heap(Ptr::new(p0)) }

    #[inline(always)]
    pub unsafe fn from_isolate(isolate: Ptr<Isolate>) -> Self {
        Self { read_only_roots: Ptr::new(isolate.roots_table_2().read_only_roots_begin().address() as *mut usize) }
    }
}

rt::forward!(ReadOnlyRoots as New<Isolate>: new(isolate: Ptr<Isolate>) -> Self = Self::from_isolate);

impl ReadOnlyRoots {
    #[inline(always)]
    pub unsafe fn from_local_isolate(isolate: Ptr<LocalIsolate>) -> Self { isolate.factory().read_only_roots() }
}

rt::forward!(ReadOnlyRoots as New<LocalIsolate>: new(isolate: Ptr<LocalIsolate>) -> Self = Self::from_local_isolate);

impl ReadOnlyRoots {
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
        unchecked_cast(self.object_at(RootIndex::A_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_aggregate_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::AggregateError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Arguments_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::ArrayBuffer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::ArrayIterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_b_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::B_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint64_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::BigInt64Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::BigInt_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_big_uint64_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::BigUint64Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Boolean_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_c_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::C_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_compile_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::CompileError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_d_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::D_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Date_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_deferred_module_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Deferred_Module_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_e_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::E_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Error_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_eval_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::EvalError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_f_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::F_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_finalization_registry_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::FinalizationRegistry_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_float16_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Float16Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_float32_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Float32Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_float64_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Float64Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_prototype_apply_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Function_prototype_apply_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_prototype_call_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Function_prototype_call_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Function_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_g_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::G_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_generator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Generator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::H_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_i_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::I_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Infinity_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_int16_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Int16Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_int32_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Int32Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_int8_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Int8Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_invalid_date_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Invalid_Date_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Iterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_j_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::J_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_k_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::K_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_l_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::L_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_link_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::LinkError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_m_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::M_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_map_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::MapIterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_map_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Map_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Module_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::NFC_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::NFD_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfkc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::NFKC_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfkd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::NFKD_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_n_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::N_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::NaN_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Number_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_o_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::O_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_prototype_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Object_prototype_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Object_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_p_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::P_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Promise_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_proxy_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Proxy_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_q_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Q_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_r_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::R_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_range_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::RangeError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_reference_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::ReferenceError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_reflect_get_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::ReflectGet_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_reflect_has_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::ReflectHas_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::RegExp_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_resizable_array_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::ResizableArrayBuffer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_runtime_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::RuntimeError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_s_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::S_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Script_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_segment_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::SegmentIterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_segments_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Segments_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::SetIterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Set_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shadow_realm_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::ShadowRealm_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_array_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::SharedArrayBuffer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::String_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_suppressed_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::SuppressedError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_suspend_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::SuspendError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_iterator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Symbol_iterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_match_all_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Symbol_match_all_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_replace_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Symbol_replace_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_species_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Symbol_species_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_split_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Symbol_split_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Symbol_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_syntax_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::SyntaxError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_t_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::T_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_type_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::TypeError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_typed_array_length_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::TypedArrayLength_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uri_error_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::URIError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_utc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::UTC_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_u_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::U_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint16_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Uint16Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint32_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Uint32Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint8_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Uint8Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint8_clamped_array_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Uint8ClampedArray_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_v_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::V_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_w_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::W_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_map_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::WeakMap_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_ref_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::WeakRef_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_set_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::WeakSet_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_web_assembly_exception_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::WebAssemblyException_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_web_assembly_module_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::WebAssemblyModule_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_x_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::X_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_y_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Y_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_z_string(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Z_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_a_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KaString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_access_check_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::AccessCheckInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accessor_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::AccessorInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accessor_pair_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::AccessorPairMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accounting_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KaccountingString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_add_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KaddString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_adopt_text_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KadoptTextString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_aliased_arguments_entry_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::AliasedArgumentsEntryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_allocation_site_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::AllocationSiteMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_alphabet_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KalphabetString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_always_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KalwaysString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ampersand_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KampersandString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_anonymous_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KanonymousString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_apply_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KapplyString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_approximately_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KapproximatelySignString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_marker(
        self,
    ) -> TaggedReadOnly<ReadOnly<ArgumentsMarker>, Tagged<ArgumentsMarker>> {
        unchecked_cast(self.object_at(RootIndex::ArgumentsMarker))
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KargumentsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KargumentsToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_boilerplate_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ArrayBoilerplateDescriptionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_buffer_wasm_memory_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KarrayBufferWasmMemorySymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_list_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ArrayListMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KarrayToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_as_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ack_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiAckString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_bel_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiBelString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_bs_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiBsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_can_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiCanString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_cr_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiCrString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiDc1String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiDc2String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiDc3String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiDc4String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_del_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiDelString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dle_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiDleString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_em_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiEmString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_enq_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiEnqString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_eot_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiEotString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_esc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiEscString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_etb_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiEtbString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_etx_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiEtxString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ff_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiFfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_fs_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiFsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_gs_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiGsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ht_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiHtString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_lf_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiLfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_nak_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiNakString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_nul_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiNulString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_rs_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiRsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_si_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiSiString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_so_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiSoString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_soh_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiSohString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_stx_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiStxString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_sub_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiSubString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_syn_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiSynString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_us_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiUsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_vt_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasciiVtString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_assert_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KassertString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_asterisk_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasteriskString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_dispose_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KasyncDisposeSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_generator_request_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::AsyncGeneratorRequestMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_iterator_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KasyncIteratorSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_resume_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::AsyncResumeTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KasyncString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_at_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KatSignString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_atom_regexp_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::AtomRegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_auto_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KautoString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_b_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_backslash_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbackslashString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_backtick_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbacktickString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_base_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbaseNameString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_basic_block_counters_marker(
        self,
    ) -> TaggedReadOnly<ReadOnly<BasicBlockCountersMarker>, Tagged<BasicBlockCountersMarker>> {
        unchecked_cast(self.object_at(RootIndex::BasicBlockCountersMarker))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::BigIntMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbigintString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bind_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbindString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_blank_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KblankString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::BooleanMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbooleanString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbooleanToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bound__string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KboundString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_type_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbreakTypeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_point_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::BreakPointInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_point_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::BreakPointMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_buffer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbufferString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ByteArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_length_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbyteLengthString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_offset_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KbyteOffsetString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bytecode_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::BytecodeArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bytecode_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::BytecodeWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_c_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendar_id_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcalendarIdString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendar_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcalendarNameString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendar_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcalendarString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendars_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcalendarsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_call_site_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::CallSiteInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_call_site_info_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KcallSiteInfoSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callable_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::CallableTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callback_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::CallbackTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callee_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcalleeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_caller_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcallerString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cardinal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcardinalString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_caret_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcaretString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_case_first_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcaseFirstString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cause_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcauseString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ceil_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KceilString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::CellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_character_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcharacterString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_boilerplate_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ClassBoilerplateMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_fields_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KclassFieldsSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_positions_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ClassPositionsMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_positions_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KclassPositionsSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_brace_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcloseBraceString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_bracket_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcloseBracketString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_parenthesis_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcloseParenthesisString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_closure_feedback_cell_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ClosureFeedbackCellArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::CodeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcodeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::CodeWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_collation_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcollationString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_collations_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcollationsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_colon_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcolonString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_column_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcolumnString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_comma_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcommaString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_compact_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcompactDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_compact_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcompactString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_compare_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcompareString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_computed_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcomputedString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_configurable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KconfigurableString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_conjunction_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KconjunctionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cons_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ConsOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cons_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ConsTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_console_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KconsoleString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_constrain_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KconstrainString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_construct_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KconstructString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_constructor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KconstructorString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_context_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ContextCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_coverage_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::CoverageInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cpp_gc_managed_base_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::CppGCManagedBaseMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cpp_heap_external_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::CppHeapExternalMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_currency_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcurrencyDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_currency_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcurrencySignString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_currency_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcurrencyString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_current_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KcurrentString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_d_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_add_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdateAddString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_from_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdateFromFieldsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_style_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdateStyleString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_time_field_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdateTimeFieldString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_until_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdateUntilString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdateToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_of_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdayOfWeekString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_of_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdayOfYearString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_period_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdayPeriodString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdaysDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_in_month_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdaysInMonthString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_in_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdaysInWeekString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_in_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdaysInYearString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdaysString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_debug_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::DebugInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_debug_script_scope_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::DebugScriptScopeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_decimal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdecimalString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_default_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdefaultString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_defer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdeferString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_define_property_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdefinePropertyString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_delete_property_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdeletePropertyString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_descriptor_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::DescriptorArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_detached_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdetachedString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_detached_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KdetachedSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dialect_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdialectString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dictionary_template_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::DictionaryTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_digital_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdigitalString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_direction_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdirectionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_disambiguation_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdisambiguationString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_disjunction_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdisjunctionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dispose_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KdisposeSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_disposed_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdisposedString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dollar_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdollarString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_done_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdoneString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_all_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotAllString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_brand_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotBrandString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_catch_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotCatchString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_default_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotDefaultString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_for_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotForString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_generator_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotGeneratorObjectString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_home_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotHomeObjectString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_new_target_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotNewTargetString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_repl_result_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotReplResultString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_result_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotResultString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_static_home_object_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotStaticHomeObjectString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_switch_tag_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotSwitchTagString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_this_function_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdotThisFunctionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_double_quotes_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KdoubleQuotesString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_double_string_cache_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::DoubleStringCacheMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_e_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_eight_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KeightString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_element_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KelementString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_elements_transition_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KelementsTransitionSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_embedder_data_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::EmbedderDataArrayMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_array_boilerplate_description(
        self,
    ) -> TaggedReadOnly<ReadOnly<ArrayBoilerplateDescription>, Tagged<ArrayBoilerplateDescription>> {
        unchecked_cast(self.object_at(RootIndex::EmptyArrayBoilerplateDescription))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_array_list(self) -> TaggedReadOnly<ReadOnly<ArrayList>, Tagged<ArrayList>> {
        unchecked_cast(self.object_at(RootIndex::EmptyArrayList))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_byte_array(self) -> TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> {
        unchecked_cast(self.object_at(RootIndex::EmptyByteArray))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_closure_feedback_cell_array(
        self,
    ) -> TaggedReadOnly<ReadOnly<ClosureFeedbackCellArray>, Tagged<ClosureFeedbackCellArray>> {
        unchecked_cast(self.object_at(RootIndex::EmptyClosureFeedbackCellArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_descriptor_array(
        self,
    ) -> TaggedReadOnly<ReadOnly<DescriptorArray>, Tagged<DescriptorArray>> {
        unchecked_cast(self.object_at(RootIndex::EmptyDescriptorArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_enum_cache(self) -> TaggedReadOnly<ReadOnly<EnumCache>, Tagged<EnumCache>> {
        unchecked_cast(self.object_at(RootIndex::EmptyEnumCache))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_feedback_metadata(
        self,
    ) -> TaggedReadOnly<ReadOnly<FeedbackMetadata>, Tagged<FeedbackMetadata>> {
        unchecked_cast(self.object_at(RootIndex::EmptyFeedbackMetadata))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_fixed_array(self) -> TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> {
        unchecked_cast(self.object_at(RootIndex::EmptyFixedArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_function_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        unchecked_cast(self.object_at(RootIndex::EmptyFunctionScopeInfo))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_object_boilerplate_description(
        self,
    ) -> TaggedReadOnly<ReadOnly<ObjectBoilerplateDescription>, Tagged<ObjectBoilerplateDescription>> {
        unchecked_cast(self.object_at(RootIndex::EmptyObjectBoilerplateDescription))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_hash_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<OrderedHashMap>, Tagged<OrderedHashMap>> {
        unchecked_cast(self.object_at(RootIndex::EmptyOrderedHashMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_hash_set(
        self,
    ) -> TaggedReadOnly<ReadOnly<OrderedHashSet>, Tagged<OrderedHashSet>> {
        unchecked_cast(self.object_at(RootIndex::EmptyOrderedHashSet))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_property_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<OrderedNameDictionary>, Tagged<OrderedNameDictionary>> {
        unchecked_cast(self.object_at(RootIndex::EmptyOrderedPropertyDictionary))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_property_array(
        self,
    ) -> TaggedReadOnly<ReadOnly<PropertyArray>, Tagged<PropertyArray>> {
        unchecked_cast(self.object_at(RootIndex::EmptyPropertyArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_property_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<NameDictionary>, Tagged<NameDictionary>> {
        unchecked_cast(self.object_at(RootIndex::EmptyPropertyDictionary))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        unchecked_cast(self.object_at(RootIndex::EmptyScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_slow_element_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<NumberDictionary>, Tagged<NumberDictionary>> {
        unchecked_cast(self.object_at(RootIndex::EmptySlowElementDictionary))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KemptyString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_swiss_property_dictionary(
        self,
    ) -> TaggedReadOnly<ReadOnly<SwissNameDictionary>, Tagged<SwissNameDictionary>> {
        unchecked_cast(self.object_at(RootIndex::EmptySwissPropertyDictionary))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_symbol_table(
        self,
    ) -> TaggedReadOnly<ReadOnly<RegisteredSymbolTable>, Tagged<RegisteredSymbolTable>> {
        unchecked_cast(self.object_at(RootIndex::EmptySymbolTable))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_weak_array_list(
        self,
    ) -> TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>> {
        unchecked_cast(self.object_at(RootIndex::EmptyWeakArrayList))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_weak_fixed_array(
        self,
    ) -> TaggedReadOnly<ReadOnly<WeakFixedArray>, Tagged<WeakFixedArray>> {
        unchecked_cast(self.object_at(RootIndex::EmptyWeakFixedArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_end_range_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KendRangeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_engineering_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KengineeringString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_enum_cache_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::EnumCacheMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_enumerable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KenumerableString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ephemeron_hash_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::EphemeronHashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_epoch_milliseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KepochMillisecondsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_epoch_nanoseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KepochNanosecondsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_equals_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KequalsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_era_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KeraYearString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_era_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KeraString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_end_pos_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KerrorEndPosSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_message_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KerrorMessageSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_script_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KerrorScriptSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_stack_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ErrorStackDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_stack_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KerrorStackSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_start_pos_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KerrorStartPosSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KerrorString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KerrorToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_errors_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KerrorsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_eval_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KevalString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_except_zero_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KexceptZeroString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exception(self) -> TaggedReadOnly<ReadOnly<ExceptionHole>, Tagged<ExceptionHole>> {
        unchecked_cast(self.object_at(RootIndex::Exception))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exception_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KexceptionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exclamation_mark_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KexclamationMarkString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exec_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KexecString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_expand_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KexpandString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponent_integer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KexponentIntegerString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponent_minus_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KexponentMinusSignString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponent_separator_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KexponentSeparatorString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_internalized_one_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ExternalInternalizedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_internalized_two_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ExternalInternalizedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ExternalMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ExternalOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ExternalTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_f_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fallback_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfallbackString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_false_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfalseString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_false_value(self) -> TaggedReadOnly<ReadOnly<False>, Tagged<False>> {
        unchecked_cast(self.object_at(RootIndex::FalseValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_feedback_metadata_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::FeedbackMetadataArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_feedback_vector_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::FeedbackVectorMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfieldsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_first_day_of_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfirstDayOfWeekString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_first_day_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfirstDayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_first_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfirstString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_five_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfiveString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::FixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_cow_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::FixedCOWArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_double_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::FixedDoubleArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_flags_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KflagsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_floor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfloorString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_for_in_enumerator_holder_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ForInEnumeratorHolderMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_foreign_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ForeignMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_format_matcher_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KformatMatcherString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_format_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KformatString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_four_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfourString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fraction_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfractionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractional_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfractionalDigitsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractional_second_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfractionalSecondDigitsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractional_second_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfractionalSecondString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_free_space_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::FreeSpaceMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_from_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfromString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_frozen_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KfrozenSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_full_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfullString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_native_code_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfunctionNativeCodeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfunctionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_template_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::FunctionTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_template_rare_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::FunctionTemplateRareDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KfunctionToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_g_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_offset_nanoseconds_for_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgetOffsetNanosecondsForString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_own_property_descriptor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgetOwnPropertyDescriptorString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_possible_instants_for_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgetPossibleInstantsForString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_prototype_of_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgetPrototypeOfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_time_zone_transition_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgetTimeZoneTransitionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_space_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgetSpaceString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgetString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_this_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KglobalThisString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::GlobalDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_property_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::GlobalPropertyCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KglobalString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_this_binding_scope_info(
        self,
    ) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        unchecked_cast(self.object_at(RootIndex::GlobalThisBindingScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_granularity_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgranularityString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_grapheme_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgraphemeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_greater_than_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgreaterThanString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_group_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgroupString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_groups_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgroupsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_growable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KgrowableString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h11_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Kh11String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h12_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Kh12String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h23_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Kh23String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h24_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Kh24String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_ceil_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhalfCeilString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_even_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhalfEvenString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_expand_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhalfExpandString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_floor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhalfFloorString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_trunc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhalfTruncString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_indices_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhasIndicesString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_instance_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KhasInstanceSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhasString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_seed(self) -> TaggedReadOnly<ReadOnly<HashSeedWrapper>, Tagged<HashSeedWrapper>> {
        unchecked_cast(self.object_at(RootIndex::HashSeed))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_seed_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::HashSeedWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhashString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_table_hole_value(
        self,
    ) -> TaggedReadOnly<ReadOnly<HashTableHole>, Tagged<HashTableHole>> {
        unchecked_cast(self.object_at(RootIndex::HashTableHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::HashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_heap_number_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::HeapNumberMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hole_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::HoleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hole_nan_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast(self.object_at(RootIndex::HoleNanValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour12_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Khour12String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour_cycle_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhourCycleString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour_cycles_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhourCyclesString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhourString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hours_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhoursDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hours_in_day_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhoursInDayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hours_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KhoursString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_i_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KiString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_id_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KidString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ideo_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KideoString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ignore_case_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KignoreCaseString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ignore_punctuation_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KignorePunctuationString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_illegal_access_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KillegalAccessString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_illegal_argument_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KillegalArgumentString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_immutable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KimmutableString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_in_leap_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KinLeapYearString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_index_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KindexString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_indices_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KindicesString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KinfinityString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast(self.object_at(RootIndex::InfinityValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_input_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KinputString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_instance_members_initializer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KinstanceMembersInitializerString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_instruction_stream_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::InstructionStreamMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_integer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KintegerString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_interceptor_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::InterceptorInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_internalized_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::InternalizedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_internalized_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::InternalizedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_interpreter_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::InterpreterDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_interpreter_trampoline_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KinterpreterTrampolineSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_intl_fallback_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KintlFallbackSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_invalid_prototype_validity_cell(self) -> TaggedReadOnly<ReadOnly<Cell>, Tagged<Cell>> {
        unchecked_cast(self.object_at(RootIndex::InvalidPrototypeValidityCell))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ir_regexp_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::IrRegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_is_extensible_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisExtensibleString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_is_word_like_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisWordLikeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_is_concat_spreadable_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KisConcatSpreadableSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso8601_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Kiso8601String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_day_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisoDayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_hour_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisoHourString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_microsecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisoMicrosecondString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_millisecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisoMillisecondString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_minute_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisoMinuteString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_month_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisoMonthString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_nanosecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisoNanosecondString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_second_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisoSecondString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KisoYearString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iterator_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KiteratorSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_j_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KjString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_js_memory_estimate_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KjsMemoryEstimateString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_js_memory_range_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KjsMemoryRangeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_k_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KkString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_kana_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KkanaString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_keys_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KkeysString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_l_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_language_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlanguageDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_language_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlanguageString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_largest_unit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlargestUnitString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_last_index_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlastIndexString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_last_chunk_handling_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlastChunkHandlingString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_80_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_80String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_81_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_81String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_82_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_82String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_83_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_83String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_84_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_84String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_85_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_85String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_86_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_86String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_87_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_87String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_88_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_88String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_89_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_89String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8a_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_8aString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8b_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_8bString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8c_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_8cString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8d_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_8dString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8e_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_8eString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8f_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_8fString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_90_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_90String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_91_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_91String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_92_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_92String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_93_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_93String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_94_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_94String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_95_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_95String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_96_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_96String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_97_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_97String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_98_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_98String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_99_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_99String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9a_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_9aString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9b_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_9bString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9c_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_9cString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9d_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_9dString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9e_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_9eString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9f_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1_9fString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1A0String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1A1String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1A2String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1A3String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1A4String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1A5String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1A6String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1A7String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1A8String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1A9String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_aa_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1AaString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ab_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1AbString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ac_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1AcString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ad_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1AdString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ae_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1AeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_af_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1AfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1B0String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1B1String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1B2String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1B3String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1B4String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1B5String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1B6String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1B7String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1B8String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1B9String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ba_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1BaString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bb_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1BbString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1BcString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1BdString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_be_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1BeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bf_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1BfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1C0String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1C1String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1C2String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1C3String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1C4String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1C5String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1C6String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1C7String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1C8String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1C9String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ca_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1CaString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cb_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1CbString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1CcString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1CdString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ce_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1CeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cf_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1CfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1D0String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1D1String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1D2String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1D3String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1D4String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1D5String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1D6String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1D7String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1D8String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1D9String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_da_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1DaString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_db_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1DbString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_dc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1DcString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_dd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1DdString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_de_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1DeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_df_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1DfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1E0String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1E1String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1E2String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1E3String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1E4String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1E5String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1E6String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1E7String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1E8String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1E9String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ea_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1EaString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_eb_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1EbString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ec_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1EcString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ed_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1EdString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ee_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1EeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ef_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1EfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f0_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1F0String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f1_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1F1String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1F2String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f3_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1F3String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f4_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1F4String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f5_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1F5String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f6_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1F6String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f7_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1F7String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f8_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1F8String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f9_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1F9String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fa_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1FaString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fb_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1FbString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1FcString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fd_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1FdString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fe_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1FeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ff_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Klatin1FfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_length_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlengthString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_less_precision_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlessPrecisionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_less_than_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlessThanString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_let_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KletString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_letter_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KletterString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_line_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlineString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_linear_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlinearString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_list_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlistString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_literal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KliteralString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler1_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::LoadHandler1Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler2_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::LoadHandler2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler3_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::LoadHandler3Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler4_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::LoadHandler4Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler5_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::LoadHandler5Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_locale_matcher_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlocaleMatcherString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_locale_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlocaleString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_long_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlongString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_loose_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlooseString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_lower_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KlowerString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ltr_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KltrString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_m_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmString))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_many_closures_cell(self) -> TaggedReadOnly<ReadOnly<FeedbackCell>, Tagged<FeedbackCell>> {
        unchecked_cast(self.object_at(RootIndex::ManyClosuresCell))
    }

    #[inline(always)]
    pub unsafe fn unchecked_many_closures_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ManyClosuresCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_match_all_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KmatchAllSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_match_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KmatchSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_byte_length_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmaxByteLengthString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_safe_integer(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast(self.object_at(RootIndex::MaxSafeInteger))
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_uint_32(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast(self.object_at(RootIndex::MaxUInt32))
    }

    #[inline(always)]
    pub unsafe fn unchecked_maximum_fraction_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmaximumFractionDigitsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_maximum_significant_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmaximumSignificantDigitsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_medium_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmediumString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_mega_dom_handler_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::MegaDomHandlerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_mega_dom_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KmegaDomSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_megamorphic_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KmegamorphicSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_merge_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmergeFieldsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_message_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::JSMessageObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_message_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmessageString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_meta_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::MetaMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_meta_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmetaString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_microsecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmicrosecondString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_microseconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmicrosecondsDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_microseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmicrosecondsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_millisecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmillisecondString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_milliseconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmillisecondsDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_milliseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmillisecondsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_min2_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Kmin2String))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimal_days_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KminimalDaysString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimum_fraction_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KminimumFractionDigitsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimum_integer_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KminimumIntegerDigitsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimum_significant_digits_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KminimumSignificantDigitsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KminusSignString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_0(self) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::Kminus0))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_infinity_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KminusInfinityString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_infinity_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast(self.object_at(RootIndex::MinusInfinityValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KminusString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_zero_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast(self.object_at(RootIndex::MinusZeroValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minute_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KminuteString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minutes_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KminutesDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minutes_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KminutesString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_info_entry_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SourceTextModuleInfoEntryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ModuleInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_request_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ModuleRequestMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_month_code_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmonthCodeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_month_day_from_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmonthDayFromFieldsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_month_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmonthString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_months_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmonthsDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_months_in_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmonthsInYearString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_months_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmonthsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_more_precision_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmorePrecisionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_multiline_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KmultilineString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_n_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::NameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnameString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_to_index_hash_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::NameToIndexHashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnanString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast(self.object_at(RootIndex::NanValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanosecond_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnanosecondString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanoseconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnanosecondsDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanoseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnanosecondsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_narrow_symbol_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnarrowSymbolString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_narrow_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnarrowString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_context_index_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KnativeContextIndexSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        unchecked_cast(self.object_at(RootIndex::NativeScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnativeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_negative_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnegativeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_never_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KneverString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_next_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnextString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nine_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnineString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_no_closures_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::NoClosuresCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_none_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnoneString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nonextensible_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KnonextensibleSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_noop_indexed_interceptor_info(
        self,
    ) -> TaggedReadOnly<ReadOnly<InterceptorInfo>, Tagged<InterceptorInfo>> {
        unchecked_cast(self.object_at(RootIndex::NoOpIndexedInterceptorInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_noop_named_interceptor_info(
        self,
    ) -> TaggedReadOnly<ReadOnly<InterceptorInfo>, Tagged<InterceptorInfo>> {
        unchecked_cast(self.object_at(RootIndex::NoOpNamedInterceptorInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_normal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnormalString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_not_equal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnotEqualString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_not_mapped_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KnotMappedSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_notation_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnotationString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::NullMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnullString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnullToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_value(self) -> TaggedReadOnly<ReadOnly<Null>, Tagged<Null>> {
        unchecked_cast(self.object_at(RootIndex::NullValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::NumberDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnumberString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnumberToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_numbering_system_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnumberingSystemString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_numbering_systems_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnumberingSystemsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_numeric_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KnumericString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_o_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KoString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_boilerplate_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ObjectBoilerplateDescriptionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KobjectString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_template_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ObjectTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KobjectToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_offset_nanoseconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KoffsetNanosecondsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_offset_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KoffsetString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ok_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KokString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_on_heap_basic_block_profiler_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::OnHeapBasicBlockProfilerDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_closure_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::OneClosureCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_pointer_filler_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::OnePointerFillerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KoneString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_brace_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KopenBraceString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_bracket_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KopenBracketString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_parenthesis_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KopenParenthesisString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_optimized_out(self) -> TaggedReadOnly<ReadOnly<OptimizedOut>, Tagged<OptimizedOut>> {
        unchecked_cast(self.object_at(RootIndex::OptimizedOut))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_hash_map_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::OrderedHashMapMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_hash_set_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::OrderedHashSetMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::OrderedNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordinal_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KordinalString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_other_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KotherString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_overflow_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KoverflowString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_own_keys_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KownKeysString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_p_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KpString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KpercentSignString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_sign_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KpercentSignString_))
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KpercentString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_pipe_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KpipeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_plain_date_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KplainDateString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_plain_time_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KplainTimeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_plus_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KplusSignString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_plus_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KplusString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_position_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KpositionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_preallocated_number_string_table(
        self,
    ) -> TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> {
        unchecked_cast(self.object_at(RootIndex::PreallocatedNumberStringTable))
    }

    #[inline(always)]
    pub unsafe fn unchecked_preparse_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::PreparseDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prevent_extensions_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KpreventExtensionsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_private_constructor_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KprivateConstructorString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_awaited_by_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KpromiseAwaitedBySymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_capability_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::PromiseCapabilityMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_debug_message_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KpromiseDebugMessageSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_forwarding_handler_symbol(
        self,
    ) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KpromiseForwardingHandlerSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_fulfill_reaction_job_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::PromiseFulfillReactionJobTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_handled_by_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KpromiseHandledBySymbol))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_promise_hole_value(self) -> TaggedReadOnly<ReadOnly<PromiseHole>, Tagged<PromiseHole>> {
        unchecked_cast(self.object_at(RootIndex::PromiseHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_reaction_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::PromiseReactionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_reject_reaction_job_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::PromiseRejectReactionJobTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_resolve_thenable_job_task_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::PromiseResolveThenableJobTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KpromiseString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_property_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::PropertyArrayMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_property_cell_hole_value(
        self,
    ) -> TaggedReadOnly<ReadOnly<PropertyCellHole>, Tagged<PropertyCellHole>> {
        unchecked_cast(self.object_at(RootIndex::PropertyCellHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_property_descriptor_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::PropertyDescriptorObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_protected_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ProtectedFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_protected_weak_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ProtectedWeakFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_proto_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KprotoString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::PrototypeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_shared_closure_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::PrototypeSharedClosureInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KprototypeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_proxy_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KproxyString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_q_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KqString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_quarter_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KquarterString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_query_colon_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KqueryColonString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_question_mark_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KquestionMarkString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_r_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KrString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_raw_json_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KrawJsonString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_raw_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KrawString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_read_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KreadString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_boilerplate_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::RegExpBoilerplateDescriptionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::RegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_data_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::RegExpDataWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_match_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::RegExpMatchInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_result_regexp_input_symbol(
        self,
    ) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KregexpResultRegexpInputSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_result_regexp_last_index_symbol(
        self,
    ) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KregexpResultRegexpLastIndexSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KregexpToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_region_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KregionString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_registered_symbol_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::RegisteredSymbolTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_reject_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KrejectString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_related_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KrelatedYearString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_relative_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KrelativeToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_replace_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KreplaceSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_resizable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KresizableString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_resolve_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KresolveString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_return_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KreturnString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_revoke_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KrevokeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_rounding_increment_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KroundingIncrementString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_rounding_mode_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KroundingModeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_rounding_priority_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KroundingPriorityString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_rtl_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KrtlString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_s_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_scientific_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KscientificString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_scope_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ScopeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_context_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ScriptContextTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ScriptMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_or_module_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ScriptOrModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KscriptString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sealed_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KsealedSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_search_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KsearchSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_second_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsecondString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seconds_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsecondsDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seconds_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsecondsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_segment_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsegmentString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_self_reference_marker(
        self,
    ) -> TaggedReadOnly<ReadOnly<SelfReferenceMarker>, Tagged<SelfReferenceMarker>> {
        unchecked_cast(self.object_at(RootIndex::SelfReferenceMarker))
    }

    #[inline(always)]
    pub unsafe fn unchecked_semicolon_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsemicolonString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sensitivity_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsensitivityString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sentence_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsentenceString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sep_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsepString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seq_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SeqOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seq_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SeqTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_prototype_of_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsetPrototypeOfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_space_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsetSpaceString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsetString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seven_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsevenString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shadow_realm_scope_info(self) -> TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>> {
        unchecked_cast(self.object_at(RootIndex::ShadowRealmScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_external_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SharedExternalOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_external_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SharedExternalTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_function_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SharedFunctionInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_function_info_wrapper_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SharedFunctionInfoWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_seq_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SharedSeqOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_seq_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SharedSeqTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsharedString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_uncached_external_one_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SharedUncachedExternalOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_uncached_external_two_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SharedUncachedExternalTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_short_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KshortString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sign_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsignDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sign_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsignString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_simple_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SimpleNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_simple_number_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SimpleNumberDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_single_quote_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsingleQuoteString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_six_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsixString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_size_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsizeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_slash_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KslashString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sliced_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SlicedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sliced_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SlicedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sloppy_arguments_elements_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SloppyArgumentsElementsMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_hash_map_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SmallOrderedHashMapMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_hash_set_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SmallOrderedHashSetMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SmallOrderedNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_smallest_unit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsmallestUnitString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_smi_max_value_plus_one(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast(self.object_at(RootIndex::SmiMaxValuePlusOne))
    }

    #[inline(always)]
    pub unsafe fn unchecked_smi_min_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast(self.object_at(RootIndex::SmiMinValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sort_state_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SortStateMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_text_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsourceTextString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsourceString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_text_module_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SourceTextModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_space_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KspaceString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_species_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KspeciesSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_split_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KsplitSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_trace_limit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstackTraceLimitString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_frame_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::StackFrameInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstackString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_trace_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::StackTraceInfoMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_stale_register(self) -> TaggedReadOnly<ReadOnly<StaleRegister>, Tagged<StaleRegister>> {
        unchecked_cast(self.object_at(RootIndex::StaleRegister))
    }

    #[inline(always)]
    pub unsafe fn unchecked_standard_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstandardString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_start_range_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstartRangeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_static_initializer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstaticInitializerString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sticky_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstickyString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler0_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::StoreHandler0Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler1_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::StoreHandler1Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler2_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::StoreHandler2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler3_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::StoreHandler3Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_strict_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstrictString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstringString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstringToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_strip_if_integer_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstripIfIntegerString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_style_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KstyleString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_suppressed_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsuppressedString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_swiss_name_dictionary_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SwissNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SymbolMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_species_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsymbolSpeciesString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KsymbolString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_synthetic_module_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::SyntheticModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_t_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_target_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtargetString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_tdz_hole_value(self) -> TaggedReadOnly<ReadOnly<TdzHole>, Tagged<TdzHole>> {
        unchecked_cast(self.object_at(RootIndex::TdzHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_literal_function_literal_id_symbol(
        self,
    ) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KtemplateLiteralFunctionLiteralIdSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_literal_slot_id_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KtemplateLiteralSlotIdSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_object_description_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TemplateObjectDescriptionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_term_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtermString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_termination_exception(
        self,
    ) -> TaggedReadOnly<ReadOnly<TerminationException>, Tagged<TerminationException>> {
        unchecked_cast(self.object_at(RootIndex::TerminationException))
    }

    #[inline(always)]
    pub unsafe fn unchecked_text_info_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtextInfoString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_the_hole_value(self) -> TaggedReadOnly<ReadOnly<TheHole>, Tagged<TheHole>> {
        unchecked_cast(self.object_at(RootIndex::TheHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_then_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KthenString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_thin_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ThinOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_thin_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::ThinTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_this_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KthisString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_three_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KthreeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_throw_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KthrowString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_tilde_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtildeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_style_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtimeStyleString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zone_id_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtimeZoneIdString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zone_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtimeZoneNameString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zone_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtimeZoneString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zones_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtimeZonesString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_timed_out_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtimedOutString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_json_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtoJSONString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_string_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtoStringString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_primitive_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KtoPrimitiveSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_string_tag_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KtoStringTagSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_total_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtotalString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trailing_zero_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtrailingZeroDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_transition_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TransitionArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_true_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtrueString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_true_value(self) -> TaggedReadOnly<ReadOnly<True>, Tagged<True>> {
        unchecked_cast(self.object_at(RootIndex::TrueValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trunc_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtruncString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_byte_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TrustedByteArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TrustedFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_foreign_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TrustedForeignMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_weak_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TrustedWeakFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_tuple2_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::Tuple2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_bitset_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurbofanBitsetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_heap_constant_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurbofanHeapConstantTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_other_number_constant_type_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurbofanOtherNumberConstantTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurbofanRangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_union_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurbofanUnionTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_float64range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurboshaftFloat64RangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_float64set_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurboshaftFloat64SetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word32range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurboshaftWord32RangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word32set_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurboshaftWord32SetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word64range_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurboshaftWord64RangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word64set_type_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TurboshaftWord64SetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_digit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtwoDigitString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_pointer_filler_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::TwoPointerFillerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtwoString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_type_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KtypeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_u_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KuString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_internalized_one_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::UncachedExternalInternalizedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_internalized_two_byte_string_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::UncachedExternalInternalizedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_one_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::UncachedExternalOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_two_byte_string_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::UncachedExternalTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_with_preparse_data_and_job_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::UncompiledDataWithPreparseDataAndJobMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_with_preparse_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::UncompiledDataWithPreparseDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_without_preparse_data_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::UncompiledDataWithoutPreparseDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_without_preparse_data_with_job_map(
        self,
    ) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::UncompiledDataWithoutPreparseDataWithJobMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_undefined_context_cell(self) -> TaggedReadOnly<ReadOnly<ContextCell>, Tagged<ContextCell>> {
        unchecked_cast(self.object_at(RootIndex::UndefinedContextCell))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::UndefinedMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_nan_value(self) -> TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>> {
        unchecked_cast(self.object_at(RootIndex::UndefinedNanValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KundefinedString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_to_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KundefinedToString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_value(self) -> TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>> {
        unchecked_cast(self.object_at(RootIndex::UndefinedValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_underscore_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KunderscoreString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unicode_sets_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KunicodeSetsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unicode_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KunicodeString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_heap_number_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::UninitializedHeapNumberMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KuninitializedSymbol))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_value(
        self,
    ) -> TaggedReadOnly<ReadOnly<UninitializedHole>, Tagged<UninitializedHole>> {
        unchecked_cast(self.object_at(RootIndex::UninitializedValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unit_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KunitDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unit_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KunitString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unknown_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KunknownString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unscopables_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KunscopablesSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_upper_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KupperString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_usage_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KusageString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_use_grouping_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KuseGroupingString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_v_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KvString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_value_of_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KvalueOfString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_value_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KvalueString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_variants_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KvariantsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_w_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KwString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_capi_function_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmCapiFunctionDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_continuation_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmContinuationObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_cross_instance_call_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KwasmCrossInstanceCallSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_debug_proxy_cache_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KwasmDebugProxyCacheSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_debug_proxy_names_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KwasmDebugProxyNamesSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_dispatch_table_for_imports_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmDispatchTableForImportsMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_dispatch_table_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmDispatchTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_tag_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmExceptionTagMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_tag_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KwasmExceptionTagSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_values_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KwasmExceptionValuesSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exported_function_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmExportedFunctionDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_fast_api_call_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmFastApiCallDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_func_ref_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmFuncRefMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_import_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmImportDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_internal_function_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmInternalFunctionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_null(self) -> TaggedReadOnly<ReadOnly<WasmNull>, Tagged<WasmNull>> {
        unchecked_cast(self.object_at(RootIndex::WasmNull))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_null_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmNullMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_resume_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmResumeDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_stack_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmStackObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_string_view_iter_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmStringViewIterMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_suspender_object_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmSuspenderObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_trusted_instance_data_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmTrustedInstanceDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_type_info_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WasmTypeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_uncatchable_symbol(self) -> TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>> {
        unchecked_cast(self.object_at(RootIndex::KwasmUncatchableSymbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_array_list_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WeakArrayListMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_cell_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WeakCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WeakFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_homomorphic_fixed_array_map(self) -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
        unchecked_cast(self.object_at(RootIndex::WeakHomomorphicFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_week_info_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KweekInfoString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_week_of_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KweekOfYearString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KweekString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weekday_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KweekdayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weekend_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KweekendString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weeks_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KweeksDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weeks_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KweeksString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_with_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KwithString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_word_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KwordString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_writable_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KwritableString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_written_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KwrittenString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_x_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KxString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_y_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KyString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_month_from_fields_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KyearMonthFromFieldsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_name_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KyearNameString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_of_week_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KyearOfWeekString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KyearString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_years_display_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KyearsDisplayString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_years_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KyearsString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_z_string_2(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KzString))
    }

    #[inline(always)]
    pub unsafe fn unchecked_zero_string(
        self,
    ) -> TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>> {
        unchecked_cast(self.object_at(RootIndex::KzeroString))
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
            TaggedReadOnly::<ReadOnly<Boolean>, Tagged<Boolean>>::new(self.true_value())
        } else {
            TaggedReadOnly::<ReadOnly<Boolean>, Tagged<Boolean>>::new(self.false_value())
        }
    }

    #[inline(always)]
    pub unsafe fn single_character_string(self, code: i32) -> TaggedReadOnly<ReadOnly<String>, Tagged<String>> {
        unchecked_cast(self.object_at(RootsTable::single_character_string_index(code)))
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
        TaggedObject::with_usize(self.address_at(root_index))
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

pub static ROOT_NAMES: rt::Global<[Ptr<i8>; RootsTable::ENTRIES_COUNT]> = rt::Global::new([
    Ptr::new(c"undefined_value".as_ptr()),
    Ptr::new(c"the_hole_value".as_ptr()),
    Ptr::new(c"null_value".as_ptr()),
    Ptr::new(c"true_value".as_ptr()),
    Ptr::new(c"false_value".as_ptr()),
    Ptr::new(c"empty_string".as_ptr()),
    Ptr::new(c"prototype_string".as_ptr()),
    Ptr::new(c"name_string".as_ptr()),
    Ptr::new(c"length_string".as_ptr()),
    Ptr::new(c"byte_array_map".as_ptr()),
    Ptr::new(c"fixed_array_map".as_ptr()),
    Ptr::new(c"fixed_cow_array_map".as_ptr()),
    Ptr::new(c"fixed_double_array_map".as_ptr()),
    Ptr::new(c"hash_table_map".as_ptr()),
    Ptr::new(c"symbol_map".as_ptr()),
    Ptr::new(c"seq_one_byte_string_map".as_ptr()),
    Ptr::new(c"internalized_one_byte_string_map".as_ptr()),
    Ptr::new(c"shared_function_info_map".as_ptr()),
    Ptr::new(c"cell_map".as_ptr()),
    Ptr::new(c"global_property_cell_map".as_ptr()),
    Ptr::new(c"heap_number_map".as_ptr()),
    Ptr::new(c"transition_array_map".as_ptr()),
    Ptr::new(c"property_array_map".as_ptr()),
    Ptr::new(c"weak_fixed_array_map".as_ptr()),
    Ptr::new(c"empty_enum_cache".as_ptr()),
    Ptr::new(c"empty_scope_info".as_ptr()),
    Ptr::new(c"empty_property_array".as_ptr()),
    Ptr::new(c"empty_fixed_array".as_ptr()),
    Ptr::new(c"empty_descriptor_array".as_ptr()),
    Ptr::new(c"empty_weak_array_list".as_ptr()),
    Ptr::new(c"invalid_prototype_validity_cell".as_ptr()),
    Ptr::new(c"many_closures_cell".as_ptr()),
    Ptr::new(c"arguments_marker".as_ptr()),
    Ptr::new(c"exception".as_ptr()),
    Ptr::new(c"hash_table_hole_value".as_ptr()),
    Ptr::new(c"optimized_out".as_ptr()),
    Ptr::new(c"promise_hole_value".as_ptr()),
    Ptr::new(c"property_cell_hole_value".as_ptr()),
    Ptr::new(c"stale_register".as_ptr()),
    Ptr::new(c"termination_exception".as_ptr()),
    Ptr::new(c"tdz_hole_value".as_ptr()),
    Ptr::new(c"uninitialized_value".as_ptr()),
    Ptr::new(c"meta_map".as_ptr()),
    Ptr::new(c"weak_homomorphic_fixed_array_map".as_ptr()),
    Ptr::new(c"free_space_map".as_ptr()),
    Ptr::new(c"one_pointer_filler_map".as_ptr()),
    Ptr::new(c"two_pointer_filler_map".as_ptr()),
    Ptr::new(c"accessor_info_map".as_ptr()),
    Ptr::new(c"array_list_map".as_ptr()),
    Ptr::new(c"bigint_map".as_ptr()),
    Ptr::new(c"closure_feedback_cell_array_map".as_ptr()),
    Ptr::new(c"context_cell_map".as_ptr()),
    Ptr::new(c"coverage_info_map".as_ptr()),
    Ptr::new(c"dictionary_template_info_map".as_ptr()),
    Ptr::new(c"double_string_cache_map".as_ptr()),
    Ptr::new(c"feedback_metadata_map".as_ptr()),
    Ptr::new(c"feedback_vector_map".as_ptr()),
    Ptr::new(c"foreign_map".as_ptr()),
    Ptr::new(c"hash_seed_wrapper_map".as_ptr()),
    Ptr::new(c"function_template_info_map".as_ptr()),
    Ptr::new(c"global_dictionary_map".as_ptr()),
    Ptr::new(c"interceptor_info_map".as_ptr()),
    Ptr::new(c"many_closures_cell_map".as_ptr()),
    Ptr::new(c"mega_dom_handler_map".as_ptr()),
    Ptr::new(c"module_info_map".as_ptr()),
    Ptr::new(c"name_dictionary_map".as_ptr()),
    Ptr::new(c"name_to_index_hash_table_map".as_ptr()),
    Ptr::new(c"no_closures_cell_map".as_ptr()),
    Ptr::new(c"number_dictionary_map".as_ptr()),
    Ptr::new(c"object_boilerplate_description_map".as_ptr()),
    Ptr::new(c"object_template_info_map".as_ptr()),
    Ptr::new(c"one_closure_cell_map".as_ptr()),
    Ptr::new(c"ordered_hash_map_map".as_ptr()),
    Ptr::new(c"ordered_hash_set_map".as_ptr()),
    Ptr::new(c"ordered_name_dictionary_map".as_ptr()),
    Ptr::new(c"preparse_data_map".as_ptr()),
    Ptr::new(c"regexp_match_info_map".as_ptr()),
    Ptr::new(c"registered_symbol_table_map".as_ptr()),
    Ptr::new(c"scope_info_map".as_ptr()),
    Ptr::new(c"script_context_table_map".as_ptr()),
    Ptr::new(c"sloppy_arguments_elements_map".as_ptr()),
    Ptr::new(c"simple_name_dictionary_map".as_ptr()),
    Ptr::new(c"simple_number_dictionary_map".as_ptr()),
    Ptr::new(c"small_ordered_hash_map_map".as_ptr()),
    Ptr::new(c"small_ordered_hash_set_map".as_ptr()),
    Ptr::new(c"small_ordered_name_dictionary_map".as_ptr()),
    Ptr::new(c"source_text_module_map".as_ptr()),
    Ptr::new(c"swiss_name_dictionary_map".as_ptr()),
    Ptr::new(c"synthetic_module_map".as_ptr()),
    Ptr::new(c"wasm_func_ref_map".as_ptr()),
    Ptr::new(c"wasm_null_map".as_ptr()),
    Ptr::new(c"wasm_resume_data_map".as_ptr()),
    Ptr::new(c"wasm_continuation_object_map".as_ptr()),
    Ptr::new(c"wasm_stack_object_map".as_ptr()),
    Ptr::new(c"wasm_type_info_map".as_ptr()),
    Ptr::new(c"weak_array_list_map".as_ptr()),
    Ptr::new(c"ephemeron_hash_table_map".as_ptr()),
    Ptr::new(c"embedder_data_array_map".as_ptr()),
    Ptr::new(c"weak_cell_map".as_ptr()),
    Ptr::new(c"uninitialized_heap_number_map".as_ptr()),
    Ptr::new(c"atom_regexp_data_map".as_ptr()),
    Ptr::new(c"code_map".as_ptr()),
    Ptr::new(c"debug_info_map".as_ptr()),
    Ptr::new(c"instruction_stream_map".as_ptr()),
    Ptr::new(c"interpreter_data_map".as_ptr()),
    Ptr::new(c"ir_regexp_data_map".as_ptr()),
    Ptr::new(c"protected_fixed_array_map".as_ptr()),
    Ptr::new(c"protected_weak_fixed_array_map".as_ptr()),
    Ptr::new(c"regexp_data_map".as_ptr()),
    Ptr::new(c"shared_function_info_wrapper_map".as_ptr()),
    Ptr::new(c"trusted_foreign_map".as_ptr()),
    Ptr::new(c"trusted_weak_fixed_array_map".as_ptr()),
    Ptr::new(c"wasm_capi_function_data_map".as_ptr()),
    Ptr::new(c"wasm_dispatch_table_map".as_ptr()),
    Ptr::new(c"wasm_dispatch_table_for_imports_map".as_ptr()),
    Ptr::new(c"wasm_exported_function_data_map".as_ptr()),
    Ptr::new(c"wasm_import_data_map".as_ptr()),
    Ptr::new(c"wasm_internal_function_map".as_ptr()),
    Ptr::new(c"wasm_suspender_object_map".as_ptr()),
    Ptr::new(c"wasm_trusted_instance_data_map".as_ptr()),
    Ptr::new(c"bytecode_array_map".as_ptr()),
    Ptr::new(c"trusted_byte_array_map".as_ptr()),
    Ptr::new(c"trusted_fixed_array_map".as_ptr()),
    Ptr::new(c"uncompiled_data_without_preparse_data_map".as_ptr()),
    Ptr::new(c"uncompiled_data_with_preparse_data_map".as_ptr()),
    Ptr::new(c"uncompiled_data_without_preparse_data_with_job_map".as_ptr()),
    Ptr::new(c"uncompiled_data_with_preparse_data_and_job_map".as_ptr()),
    Ptr::new(c"seq_two_byte_string_map".as_ptr()),
    Ptr::new(c"cons_two_byte_string_map".as_ptr()),
    Ptr::new(c"cons_one_byte_string_map".as_ptr()),
    Ptr::new(c"thin_two_byte_string_map".as_ptr()),
    Ptr::new(c"thin_one_byte_string_map".as_ptr()),
    Ptr::new(c"sliced_two_byte_string_map".as_ptr()),
    Ptr::new(c"sliced_one_byte_string_map".as_ptr()),
    Ptr::new(c"external_two_byte_string_map".as_ptr()),
    Ptr::new(c"external_one_byte_string_map".as_ptr()),
    Ptr::new(c"internalized_two_byte_string_map".as_ptr()),
    Ptr::new(c"external_internalized_two_byte_string_map".as_ptr()),
    Ptr::new(c"external_internalized_one_byte_string_map".as_ptr()),
    Ptr::new(c"uncached_external_internalized_two_byte_string_map".as_ptr()),
    Ptr::new(c"uncached_external_internalized_one_byte_string_map".as_ptr()),
    Ptr::new(c"uncached_external_two_byte_string_map".as_ptr()),
    Ptr::new(c"uncached_external_one_byte_string_map".as_ptr()),
    Ptr::new(c"shared_seq_one_byte_string_map".as_ptr()),
    Ptr::new(c"shared_seq_two_byte_string_map".as_ptr()),
    Ptr::new(c"shared_external_one_byte_string_map".as_ptr()),
    Ptr::new(c"shared_external_two_byte_string_map".as_ptr()),
    Ptr::new(c"shared_uncached_external_one_byte_string_map".as_ptr()),
    Ptr::new(c"shared_uncached_external_two_byte_string_map".as_ptr()),
    Ptr::new(c"undefined_map".as_ptr()),
    Ptr::new(c"null_map".as_ptr()),
    Ptr::new(c"boolean_map".as_ptr()),
    Ptr::new(c"hole_map".as_ptr()),
    Ptr::new(c"descriptor_array_map".as_ptr()),
    Ptr::new(c"on_heap_basic_block_profiler_data_map".as_ptr()),
    Ptr::new(c"turbofan_bitset_type_map".as_ptr()),
    Ptr::new(c"turbofan_union_type_map".as_ptr()),
    Ptr::new(c"turbofan_range_type_map".as_ptr()),
    Ptr::new(c"turbofan_heap_constant_type_map".as_ptr()),
    Ptr::new(c"turbofan_other_number_constant_type_map".as_ptr()),
    Ptr::new(c"turboshaft_word32range_type_map".as_ptr()),
    Ptr::new(c"turboshaft_word32set_type_map".as_ptr()),
    Ptr::new(c"turboshaft_word64range_type_map".as_ptr()),
    Ptr::new(c"turboshaft_word64set_type_map".as_ptr()),
    Ptr::new(c"turboshaft_float64range_type_map".as_ptr()),
    Ptr::new(c"turboshaft_float64set_type_map".as_ptr()),
    Ptr::new(c"sort_state_map".as_ptr()),
    Ptr::new(c"wasm_fast_api_call_data_map".as_ptr()),
    Ptr::new(c"wasm_string_view_iter_map".as_ptr()),
    Ptr::new(c"empty_byte_array".as_ptr()),
    Ptr::new(c"empty_object_boilerplate_description".as_ptr()),
    Ptr::new(c"empty_array_boilerplate_description".as_ptr()),
    Ptr::new(c"empty_closure_feedback_cell_array".as_ptr()),
    Ptr::new(c"empty_slow_element_dictionary".as_ptr()),
    Ptr::new(c"empty_ordered_hash_map".as_ptr()),
    Ptr::new(c"empty_ordered_hash_set".as_ptr()),
    Ptr::new(c"empty_feedback_metadata".as_ptr()),
    Ptr::new(c"empty_property_dictionary".as_ptr()),
    Ptr::new(c"empty_ordered_property_dictionary".as_ptr()),
    Ptr::new(c"empty_swiss_property_dictionary".as_ptr()),
    Ptr::new(c"noop_named_interceptor_info".as_ptr()),
    Ptr::new(c"noop_indexed_interceptor_info".as_ptr()),
    Ptr::new(c"empty_array_list".as_ptr()),
    Ptr::new(c"empty_weak_fixed_array".as_ptr()),
    Ptr::new(c"nan_value".as_ptr()),
    Ptr::new(c"undefined_nan_value".as_ptr()),
    Ptr::new(c"hole_nan_value".as_ptr()),
    Ptr::new(c"infinity_value".as_ptr()),
    Ptr::new(c"minus_zero_value".as_ptr()),
    Ptr::new(c"minus_infinity_value".as_ptr()),
    Ptr::new(c"max_safe_integer".as_ptr()),
    Ptr::new(c"max_uint_32".as_ptr()),
    Ptr::new(c"smi_min_value".as_ptr()),
    Ptr::new(c"smi_max_value_plus_one".as_ptr()),
    Ptr::new(c"self_reference_marker".as_ptr()),
    Ptr::new(c"basic_block_counters_marker".as_ptr()),
    Ptr::new(c"global_this_binding_scope_info".as_ptr()),
    Ptr::new(c"empty_function_scope_info".as_ptr()),
    Ptr::new(c"native_scope_info".as_ptr()),
    Ptr::new(c"shadow_realm_scope_info".as_ptr()),
    Ptr::new(c"empty_symbol_table".as_ptr()),
    Ptr::new(c"undefined_context_cell".as_ptr()),
    Ptr::new(c"hash_seed".as_ptr()),
    Ptr::new(c"preallocated_number_string_table".as_ptr()),
    Ptr::new(c"wasm_null".as_ptr()),
    Ptr::new(c"enumerable_string".as_ptr()),
    Ptr::new(c"configurable_string".as_ptr()),
    Ptr::new(c"value_string".as_ptr()),
    Ptr::new(c"writable_string".as_ptr()),
    Ptr::new(c"adoptText_string".as_ptr()),
    Ptr::new(c"approximatelySign_string".as_ptr()),
    Ptr::new(c"baseName_string".as_ptr()),
    Ptr::new(c"accounting_string".as_ptr()),
    Ptr::new(c"breakType_string".as_ptr()),
    Ptr::new(c"calendars_string".as_ptr()),
    Ptr::new(c"cardinal_string".as_ptr()),
    Ptr::new(c"caseFirst_string".as_ptr()),
    Ptr::new(c"ceil_string".as_ptr()),
    Ptr::new(c"compare_string".as_ptr()),
    Ptr::new(c"collation_string".as_ptr()),
    Ptr::new(c"collations_string".as_ptr()),
    Ptr::new(c"compact_string".as_ptr()),
    Ptr::new(c"compactDisplay_string".as_ptr()),
    Ptr::new(c"currency_string".as_ptr()),
    Ptr::new(c"currencyDisplay_string".as_ptr()),
    Ptr::new(c"currencySign_string".as_ptr()),
    Ptr::new(c"dateStyle_string".as_ptr()),
    Ptr::new(c"dateTimeField_string".as_ptr()),
    Ptr::new(c"dayPeriod_string".as_ptr()),
    Ptr::new(c"daysDisplay_string".as_ptr()),
    Ptr::new(c"decimal_string".as_ptr()),
    Ptr::new(c"dialect_string".as_ptr()),
    Ptr::new(c"digital_string".as_ptr()),
    Ptr::new(c"endRange_string".as_ptr()),
    Ptr::new(c"engineering_string".as_ptr()),
    Ptr::new(c"exceptZero_string".as_ptr()),
    Ptr::new(c"expand_string".as_ptr()),
    Ptr::new(c"exponentInteger_string".as_ptr()),
    Ptr::new(c"exponentMinusSign_string".as_ptr()),
    Ptr::new(c"exponentSeparator_string".as_ptr()),
    Ptr::new(c"fallback_string".as_ptr()),
    Ptr::new(c"first_string".as_ptr()),
    Ptr::new(c"firstDay_string".as_ptr()),
    Ptr::new(c"firstDayOfWeek_string".as_ptr()),
    Ptr::new(c"floor_string".as_ptr()),
    Ptr::new(c"format_string".as_ptr()),
    Ptr::new(c"formatMatcher_string".as_ptr()),
    Ptr::new(c"fraction_string".as_ptr()),
    Ptr::new(c"fractionalDigits_string".as_ptr()),
    Ptr::new(c"fractionalSecond_string".as_ptr()),
    Ptr::new(c"full_string".as_ptr()),
    Ptr::new(c"granularity_string".as_ptr()),
    Ptr::new(c"grapheme_string".as_ptr()),
    Ptr::new(c"group_string".as_ptr()),
    Ptr::new(c"h11_string".as_ptr()),
    Ptr::new(c"h12_string".as_ptr()),
    Ptr::new(c"h23_string".as_ptr()),
    Ptr::new(c"h24_string".as_ptr()),
    Ptr::new(c"halfCeil_string".as_ptr()),
    Ptr::new(c"halfEven_string".as_ptr()),
    Ptr::new(c"halfExpand_string".as_ptr()),
    Ptr::new(c"halfFloor_string".as_ptr()),
    Ptr::new(c"halfTrunc_string".as_ptr()),
    Ptr::new(c"hour12_string".as_ptr()),
    Ptr::new(c"hourCycle_string".as_ptr()),
    Ptr::new(c"hourCycles_string".as_ptr()),
    Ptr::new(c"hoursDisplay_string".as_ptr()),
    Ptr::new(c"ideo_string".as_ptr()),
    Ptr::new(c"ignorePunctuation_string".as_ptr()),
    Ptr::new(c"Invalid_Date_string".as_ptr()),
    Ptr::new(c"integer_string".as_ptr()),
    Ptr::new(c"isWordLike_string".as_ptr()),
    Ptr::new(c"kana_string".as_ptr()),
    Ptr::new(c"language_string".as_ptr()),
    Ptr::new(c"languageDisplay_string".as_ptr()),
    Ptr::new(c"lessPrecision_string".as_ptr()),
    Ptr::new(c"letter_string".as_ptr()),
    Ptr::new(c"list_string".as_ptr()),
    Ptr::new(c"literal_string".as_ptr()),
    Ptr::new(c"locale_string".as_ptr()),
    Ptr::new(c"localeMatcher_string".as_ptr()),
    Ptr::new(c"loose_string".as_ptr()),
    Ptr::new(c"lower_string".as_ptr()),
    Ptr::new(c"ltr_string".as_ptr()),
    Ptr::new(c"maximumFractionDigits_string".as_ptr()),
    Ptr::new(c"maximumSignificantDigits_string".as_ptr()),
    Ptr::new(c"microsecondsDisplay_string".as_ptr()),
    Ptr::new(c"millisecondsDisplay_string".as_ptr()),
    Ptr::new(c"min2_string".as_ptr()),
    Ptr::new(c"minimalDays_string".as_ptr()),
    Ptr::new(c"minimumFractionDigits_string".as_ptr()),
    Ptr::new(c"minimumIntegerDigits_string".as_ptr()),
    Ptr::new(c"minimumSignificantDigits_string".as_ptr()),
    Ptr::new(c"minus_0".as_ptr()),
    Ptr::new(c"minusSign_string".as_ptr()),
    Ptr::new(c"minutesDisplay_string".as_ptr()),
    Ptr::new(c"monthsDisplay_string".as_ptr()),
    Ptr::new(c"morePrecision_string".as_ptr()),
    Ptr::new(c"nan_string".as_ptr()),
    Ptr::new(c"nanosecondsDisplay_string".as_ptr()),
    Ptr::new(c"narrowSymbol_string".as_ptr()),
    Ptr::new(c"negative_string".as_ptr()),
    Ptr::new(c"never_string".as_ptr()),
    Ptr::new(c"none_string".as_ptr()),
    Ptr::new(c"notation_string".as_ptr()),
    Ptr::new(c"normal_string".as_ptr()),
    Ptr::new(c"numberingSystem_string".as_ptr()),
    Ptr::new(c"numberingSystems_string".as_ptr()),
    Ptr::new(c"numeric_string".as_ptr()),
    Ptr::new(c"ordinal_string".as_ptr()),
    Ptr::new(c"percentSign_string".as_ptr()),
    Ptr::new(c"plusSign_string".as_ptr()),
    Ptr::new(c"quarter_string".as_ptr()),
    Ptr::new(c"region_string".as_ptr()),
    Ptr::new(c"relatedYear_string".as_ptr()),
    Ptr::new(c"roundingPriority_string".as_ptr()),
    Ptr::new(c"rtl_string".as_ptr()),
    Ptr::new(c"scientific_string".as_ptr()),
    Ptr::new(c"secondsDisplay_string".as_ptr()),
    Ptr::new(c"segment_string".as_ptr()),
    Ptr::new(c"SegmentIterator_string".as_ptr()),
    Ptr::new(c"Segments_string".as_ptr()),
    Ptr::new(c"sensitivity_string".as_ptr()),
    Ptr::new(c"sep_string".as_ptr()),
    Ptr::new(c"shared_string".as_ptr()),
    Ptr::new(c"signDisplay_string".as_ptr()),
    Ptr::new(c"standard_string".as_ptr()),
    Ptr::new(c"startRange_string".as_ptr()),
    Ptr::new(c"strict_string".as_ptr()),
    Ptr::new(c"stripIfInteger_string".as_ptr()),
    Ptr::new(c"style_string".as_ptr()),
    Ptr::new(c"term_string".as_ptr()),
    Ptr::new(c"textInfo_string".as_ptr()),
    Ptr::new(c"timeStyle_string".as_ptr()),
    Ptr::new(c"timeZones_string".as_ptr()),
    Ptr::new(c"trailingZeroDisplay_string".as_ptr()),
    Ptr::new(c"trunc_string".as_ptr()),
    Ptr::new(c"two_digit_string".as_ptr()),
    Ptr::new(c"type_string".as_ptr()),
    Ptr::new(c"unknown_string".as_ptr()),
    Ptr::new(c"upper_string".as_ptr()),
    Ptr::new(c"usage_string".as_ptr()),
    Ptr::new(c"useGrouping_string".as_ptr()),
    Ptr::new(c"unitDisplay_string".as_ptr()),
    Ptr::new(c"variants_string".as_ptr()),
    Ptr::new(c"weekday_string".as_ptr()),
    Ptr::new(c"weekend_string".as_ptr()),
    Ptr::new(c"weeksDisplay_string".as_ptr()),
    Ptr::new(c"weekInfo_string".as_ptr()),
    Ptr::new(c"yearName_string".as_ptr()),
    Ptr::new(c"yearsDisplay_string".as_ptr()),
    Ptr::new(c"ascii_nul_string".as_ptr()),
    Ptr::new(c"ascii_soh_string".as_ptr()),
    Ptr::new(c"ascii_stx_string".as_ptr()),
    Ptr::new(c"ascii_etx_string".as_ptr()),
    Ptr::new(c"ascii_eot_string".as_ptr()),
    Ptr::new(c"ascii_enq_string".as_ptr()),
    Ptr::new(c"ascii_ack_string".as_ptr()),
    Ptr::new(c"ascii_bel_string".as_ptr()),
    Ptr::new(c"ascii_bs_string".as_ptr()),
    Ptr::new(c"ascii_ht_string".as_ptr()),
    Ptr::new(c"ascii_lf_string".as_ptr()),
    Ptr::new(c"ascii_vt_string".as_ptr()),
    Ptr::new(c"ascii_ff_string".as_ptr()),
    Ptr::new(c"ascii_cr_string".as_ptr()),
    Ptr::new(c"ascii_so_string".as_ptr()),
    Ptr::new(c"ascii_si_string".as_ptr()),
    Ptr::new(c"ascii_dle_string".as_ptr()),
    Ptr::new(c"ascii_dc1_string".as_ptr()),
    Ptr::new(c"ascii_dc2_string".as_ptr()),
    Ptr::new(c"ascii_dc3_string".as_ptr()),
    Ptr::new(c"ascii_dc4_string".as_ptr()),
    Ptr::new(c"ascii_nak_string".as_ptr()),
    Ptr::new(c"ascii_syn_string".as_ptr()),
    Ptr::new(c"ascii_etb_string".as_ptr()),
    Ptr::new(c"ascii_can_string".as_ptr()),
    Ptr::new(c"ascii_em_string".as_ptr()),
    Ptr::new(c"ascii_sub_string".as_ptr()),
    Ptr::new(c"ascii_esc_string".as_ptr()),
    Ptr::new(c"ascii_fs_string".as_ptr()),
    Ptr::new(c"ascii_gs_string".as_ptr()),
    Ptr::new(c"ascii_rs_string".as_ptr()),
    Ptr::new(c"ascii_us_string".as_ptr()),
    Ptr::new(c"space_string".as_ptr()),
    Ptr::new(c"exclamation_mark_string".as_ptr()),
    Ptr::new(c"double_quotes_string".as_ptr()),
    Ptr::new(c"hash_string".as_ptr()),
    Ptr::new(c"dollar_string".as_ptr()),
    Ptr::new(c"percent_sign_string".as_ptr()),
    Ptr::new(c"ampersand_string".as_ptr()),
    Ptr::new(c"single_quote_string".as_ptr()),
    Ptr::new(c"open_parenthesis_string".as_ptr()),
    Ptr::new(c"close_parenthesis_string".as_ptr()),
    Ptr::new(c"asterisk_string".as_ptr()),
    Ptr::new(c"plus_string".as_ptr()),
    Ptr::new(c"comma_string".as_ptr()),
    Ptr::new(c"minus_string".as_ptr()),
    Ptr::new(c"dot_string".as_ptr()),
    Ptr::new(c"slash_string".as_ptr()),
    Ptr::new(c"zero_string".as_ptr()),
    Ptr::new(c"one_string".as_ptr()),
    Ptr::new(c"two_string".as_ptr()),
    Ptr::new(c"three_string".as_ptr()),
    Ptr::new(c"four_string".as_ptr()),
    Ptr::new(c"five_string".as_ptr()),
    Ptr::new(c"six_string".as_ptr()),
    Ptr::new(c"seven_string".as_ptr()),
    Ptr::new(c"eight_string".as_ptr()),
    Ptr::new(c"nine_string".as_ptr()),
    Ptr::new(c"colon_string".as_ptr()),
    Ptr::new(c"semicolon_string".as_ptr()),
    Ptr::new(c"less_than_string".as_ptr()),
    Ptr::new(c"equals_string".as_ptr()),
    Ptr::new(c"greater_than_string".as_ptr()),
    Ptr::new(c"question_mark_string".as_ptr()),
    Ptr::new(c"at_sign_string".as_ptr()),
    Ptr::new(c"A_string".as_ptr()),
    Ptr::new(c"B_string".as_ptr()),
    Ptr::new(c"C_string".as_ptr()),
    Ptr::new(c"D_string".as_ptr()),
    Ptr::new(c"E_string".as_ptr()),
    Ptr::new(c"F_string".as_ptr()),
    Ptr::new(c"G_string".as_ptr()),
    Ptr::new(c"H_string".as_ptr()),
    Ptr::new(c"I_string".as_ptr()),
    Ptr::new(c"J_string".as_ptr()),
    Ptr::new(c"K_string".as_ptr()),
    Ptr::new(c"L_string".as_ptr()),
    Ptr::new(c"M_string".as_ptr()),
    Ptr::new(c"N_string".as_ptr()),
    Ptr::new(c"O_string".as_ptr()),
    Ptr::new(c"P_string".as_ptr()),
    Ptr::new(c"Q_string".as_ptr()),
    Ptr::new(c"R_string".as_ptr()),
    Ptr::new(c"S_string".as_ptr()),
    Ptr::new(c"T_string".as_ptr()),
    Ptr::new(c"U_string".as_ptr()),
    Ptr::new(c"V_string".as_ptr()),
    Ptr::new(c"W_string".as_ptr()),
    Ptr::new(c"X_string".as_ptr()),
    Ptr::new(c"Y_string".as_ptr()),
    Ptr::new(c"Z_string".as_ptr()),
    Ptr::new(c"open_bracket_string".as_ptr()),
    Ptr::new(c"backslash_string".as_ptr()),
    Ptr::new(c"close_bracket_string".as_ptr()),
    Ptr::new(c"caret_string".as_ptr()),
    Ptr::new(c"underscore_string".as_ptr()),
    Ptr::new(c"backtick_string".as_ptr()),
    Ptr::new(c"a_string".as_ptr()),
    Ptr::new(c"b_string".as_ptr()),
    Ptr::new(c"c_string".as_ptr()),
    Ptr::new(c"d_string".as_ptr()),
    Ptr::new(c"e_string".as_ptr()),
    Ptr::new(c"f_string".as_ptr()),
    Ptr::new(c"g_string".as_ptr()),
    Ptr::new(c"h_string".as_ptr()),
    Ptr::new(c"i_string".as_ptr()),
    Ptr::new(c"j_string".as_ptr()),
    Ptr::new(c"k_string".as_ptr()),
    Ptr::new(c"l_string".as_ptr()),
    Ptr::new(c"m_string".as_ptr()),
    Ptr::new(c"n_string".as_ptr()),
    Ptr::new(c"o_string".as_ptr()),
    Ptr::new(c"p_string".as_ptr()),
    Ptr::new(c"q_string".as_ptr()),
    Ptr::new(c"r_string".as_ptr()),
    Ptr::new(c"s_string".as_ptr()),
    Ptr::new(c"t_string".as_ptr()),
    Ptr::new(c"u_string".as_ptr()),
    Ptr::new(c"v_string".as_ptr()),
    Ptr::new(c"w_string".as_ptr()),
    Ptr::new(c"x_string".as_ptr()),
    Ptr::new(c"y_string".as_ptr()),
    Ptr::new(c"z_string".as_ptr()),
    Ptr::new(c"open_brace_string".as_ptr()),
    Ptr::new(c"pipe_string".as_ptr()),
    Ptr::new(c"close_brace_string".as_ptr()),
    Ptr::new(c"tilde_string".as_ptr()),
    Ptr::new(c"ascii_del_string".as_ptr()),
    Ptr::new(c"latin1_80_string".as_ptr()),
    Ptr::new(c"latin1_81_string".as_ptr()),
    Ptr::new(c"latin1_82_string".as_ptr()),
    Ptr::new(c"latin1_83_string".as_ptr()),
    Ptr::new(c"latin1_84_string".as_ptr()),
    Ptr::new(c"latin1_85_string".as_ptr()),
    Ptr::new(c"latin1_86_string".as_ptr()),
    Ptr::new(c"latin1_87_string".as_ptr()),
    Ptr::new(c"latin1_88_string".as_ptr()),
    Ptr::new(c"latin1_89_string".as_ptr()),
    Ptr::new(c"latin1_8a_string".as_ptr()),
    Ptr::new(c"latin1_8b_string".as_ptr()),
    Ptr::new(c"latin1_8c_string".as_ptr()),
    Ptr::new(c"latin1_8d_string".as_ptr()),
    Ptr::new(c"latin1_8e_string".as_ptr()),
    Ptr::new(c"latin1_8f_string".as_ptr()),
    Ptr::new(c"latin1_90_string".as_ptr()),
    Ptr::new(c"latin1_91_string".as_ptr()),
    Ptr::new(c"latin1_92_string".as_ptr()),
    Ptr::new(c"latin1_93_string".as_ptr()),
    Ptr::new(c"latin1_94_string".as_ptr()),
    Ptr::new(c"latin1_95_string".as_ptr()),
    Ptr::new(c"latin1_96_string".as_ptr()),
    Ptr::new(c"latin1_97_string".as_ptr()),
    Ptr::new(c"latin1_98_string".as_ptr()),
    Ptr::new(c"latin1_99_string".as_ptr()),
    Ptr::new(c"latin1_9a_string".as_ptr()),
    Ptr::new(c"latin1_9b_string".as_ptr()),
    Ptr::new(c"latin1_9c_string".as_ptr()),
    Ptr::new(c"latin1_9d_string".as_ptr()),
    Ptr::new(c"latin1_9e_string".as_ptr()),
    Ptr::new(c"latin1_9f_string".as_ptr()),
    Ptr::new(c"latin1_a0_string".as_ptr()),
    Ptr::new(c"latin1_a1_string".as_ptr()),
    Ptr::new(c"latin1_a2_string".as_ptr()),
    Ptr::new(c"latin1_a3_string".as_ptr()),
    Ptr::new(c"latin1_a4_string".as_ptr()),
    Ptr::new(c"latin1_a5_string".as_ptr()),
    Ptr::new(c"latin1_a6_string".as_ptr()),
    Ptr::new(c"latin1_a7_string".as_ptr()),
    Ptr::new(c"latin1_a8_string".as_ptr()),
    Ptr::new(c"latin1_a9_string".as_ptr()),
    Ptr::new(c"latin1_aa_string".as_ptr()),
    Ptr::new(c"latin1_ab_string".as_ptr()),
    Ptr::new(c"latin1_ac_string".as_ptr()),
    Ptr::new(c"latin1_ad_string".as_ptr()),
    Ptr::new(c"latin1_ae_string".as_ptr()),
    Ptr::new(c"latin1_af_string".as_ptr()),
    Ptr::new(c"latin1_b0_string".as_ptr()),
    Ptr::new(c"latin1_b1_string".as_ptr()),
    Ptr::new(c"latin1_b2_string".as_ptr()),
    Ptr::new(c"latin1_b3_string".as_ptr()),
    Ptr::new(c"latin1_b4_string".as_ptr()),
    Ptr::new(c"latin1_b5_string".as_ptr()),
    Ptr::new(c"latin1_b6_string".as_ptr()),
    Ptr::new(c"latin1_b7_string".as_ptr()),
    Ptr::new(c"latin1_b8_string".as_ptr()),
    Ptr::new(c"latin1_b9_string".as_ptr()),
    Ptr::new(c"latin1_ba_string".as_ptr()),
    Ptr::new(c"latin1_bb_string".as_ptr()),
    Ptr::new(c"latin1_bc_string".as_ptr()),
    Ptr::new(c"latin1_bd_string".as_ptr()),
    Ptr::new(c"latin1_be_string".as_ptr()),
    Ptr::new(c"latin1_bf_string".as_ptr()),
    Ptr::new(c"latin1_c0_string".as_ptr()),
    Ptr::new(c"latin1_c1_string".as_ptr()),
    Ptr::new(c"latin1_c2_string".as_ptr()),
    Ptr::new(c"latin1_c3_string".as_ptr()),
    Ptr::new(c"latin1_c4_string".as_ptr()),
    Ptr::new(c"latin1_c5_string".as_ptr()),
    Ptr::new(c"latin1_c6_string".as_ptr()),
    Ptr::new(c"latin1_c7_string".as_ptr()),
    Ptr::new(c"latin1_c8_string".as_ptr()),
    Ptr::new(c"latin1_c9_string".as_ptr()),
    Ptr::new(c"latin1_ca_string".as_ptr()),
    Ptr::new(c"latin1_cb_string".as_ptr()),
    Ptr::new(c"latin1_cc_string".as_ptr()),
    Ptr::new(c"latin1_cd_string".as_ptr()),
    Ptr::new(c"latin1_ce_string".as_ptr()),
    Ptr::new(c"latin1_cf_string".as_ptr()),
    Ptr::new(c"latin1_d0_string".as_ptr()),
    Ptr::new(c"latin1_d1_string".as_ptr()),
    Ptr::new(c"latin1_d2_string".as_ptr()),
    Ptr::new(c"latin1_d3_string".as_ptr()),
    Ptr::new(c"latin1_d4_string".as_ptr()),
    Ptr::new(c"latin1_d5_string".as_ptr()),
    Ptr::new(c"latin1_d6_string".as_ptr()),
    Ptr::new(c"latin1_d7_string".as_ptr()),
    Ptr::new(c"latin1_d8_string".as_ptr()),
    Ptr::new(c"latin1_d9_string".as_ptr()),
    Ptr::new(c"latin1_da_string".as_ptr()),
    Ptr::new(c"latin1_db_string".as_ptr()),
    Ptr::new(c"latin1_dc_string".as_ptr()),
    Ptr::new(c"latin1_dd_string".as_ptr()),
    Ptr::new(c"latin1_de_string".as_ptr()),
    Ptr::new(c"latin1_df_string".as_ptr()),
    Ptr::new(c"latin1_e0_string".as_ptr()),
    Ptr::new(c"latin1_e1_string".as_ptr()),
    Ptr::new(c"latin1_e2_string".as_ptr()),
    Ptr::new(c"latin1_e3_string".as_ptr()),
    Ptr::new(c"latin1_e4_string".as_ptr()),
    Ptr::new(c"latin1_e5_string".as_ptr()),
    Ptr::new(c"latin1_e6_string".as_ptr()),
    Ptr::new(c"latin1_e7_string".as_ptr()),
    Ptr::new(c"latin1_e8_string".as_ptr()),
    Ptr::new(c"latin1_e9_string".as_ptr()),
    Ptr::new(c"latin1_ea_string".as_ptr()),
    Ptr::new(c"latin1_eb_string".as_ptr()),
    Ptr::new(c"latin1_ec_string".as_ptr()),
    Ptr::new(c"latin1_ed_string".as_ptr()),
    Ptr::new(c"latin1_ee_string".as_ptr()),
    Ptr::new(c"latin1_ef_string".as_ptr()),
    Ptr::new(c"latin1_f0_string".as_ptr()),
    Ptr::new(c"latin1_f1_string".as_ptr()),
    Ptr::new(c"latin1_f2_string".as_ptr()),
    Ptr::new(c"latin1_f3_string".as_ptr()),
    Ptr::new(c"latin1_f4_string".as_ptr()),
    Ptr::new(c"latin1_f5_string".as_ptr()),
    Ptr::new(c"latin1_f6_string".as_ptr()),
    Ptr::new(c"latin1_f7_string".as_ptr()),
    Ptr::new(c"latin1_f8_string".as_ptr()),
    Ptr::new(c"latin1_f9_string".as_ptr()),
    Ptr::new(c"latin1_fa_string".as_ptr()),
    Ptr::new(c"latin1_fb_string".as_ptr()),
    Ptr::new(c"latin1_fc_string".as_ptr()),
    Ptr::new(c"latin1_fd_string".as_ptr()),
    Ptr::new(c"latin1_fe_string".as_ptr()),
    Ptr::new(c"latin1_ff_string".as_ptr()),
    Ptr::new(c"add_string".as_ptr()),
    Ptr::new(c"AggregateError_string".as_ptr()),
    Ptr::new(c"alphabet_string".as_ptr()),
    Ptr::new(c"always_string".as_ptr()),
    Ptr::new(c"anonymous_string".as_ptr()),
    Ptr::new(c"apply_string".as_ptr()),
    Ptr::new(c"Arguments_string".as_ptr()),
    Ptr::new(c"arguments_string".as_ptr()),
    Ptr::new(c"arguments_to_string".as_ptr()),
    Ptr::new(c"Array_string".as_ptr()),
    Ptr::new(c"array_to_string".as_ptr()),
    Ptr::new(c"ArrayBuffer_string".as_ptr()),
    Ptr::new(c"ArrayIterator_string".as_ptr()),
    Ptr::new(c"as_string".as_ptr()),
    Ptr::new(c"assert_string".as_ptr()),
    Ptr::new(c"async_string".as_ptr()),
    Ptr::new(c"auto_string".as_ptr()),
    Ptr::new(c"BigInt64Array_string".as_ptr()),
    Ptr::new(c"BigInt_string".as_ptr()),
    Ptr::new(c"bigint_string".as_ptr()),
    Ptr::new(c"BigUint64Array_string".as_ptr()),
    Ptr::new(c"bind_string".as_ptr()),
    Ptr::new(c"blank_string".as_ptr()),
    Ptr::new(c"Boolean_string".as_ptr()),
    Ptr::new(c"boolean_string".as_ptr()),
    Ptr::new(c"boolean_to_string".as_ptr()),
    Ptr::new(c"bound__string".as_ptr()),
    Ptr::new(c"buffer_string".as_ptr()),
    Ptr::new(c"byte_length_string".as_ptr()),
    Ptr::new(c"byte_offset_string".as_ptr()),
    Ptr::new(c"calendar_string".as_ptr()),
    Ptr::new(c"calendarId_string".as_ptr()),
    Ptr::new(c"calendarName_string".as_ptr()),
    Ptr::new(c"callee_string".as_ptr()),
    Ptr::new(c"caller_string".as_ptr()),
    Ptr::new(c"cause_string".as_ptr()),
    Ptr::new(c"character_string".as_ptr()),
    Ptr::new(c"code_string".as_ptr()),
    Ptr::new(c"column_string".as_ptr()),
    Ptr::new(c"CompileError_string".as_ptr()),
    Ptr::new(c"computed_string".as_ptr()),
    Ptr::new(c"conjunction_string".as_ptr()),
    Ptr::new(c"console_string".as_ptr()),
    Ptr::new(c"constrain_string".as_ptr()),
    Ptr::new(c"construct_string".as_ptr()),
    Ptr::new(c"current_string".as_ptr()),
    Ptr::new(c"Date_string".as_ptr()),
    Ptr::new(c"date_to_string".as_ptr()),
    Ptr::new(c"dateAdd_string".as_ptr()),
    Ptr::new(c"dateFromFields_string".as_ptr()),
    Ptr::new(c"dateUntil_string".as_ptr()),
    Ptr::new(c"day_string".as_ptr()),
    Ptr::new(c"dayOfWeek_string".as_ptr()),
    Ptr::new(c"dayOfYear_string".as_ptr()),
    Ptr::new(c"days_string".as_ptr()),
    Ptr::new(c"daysInMonth_string".as_ptr()),
    Ptr::new(c"daysInWeek_string".as_ptr()),
    Ptr::new(c"daysInYear_string".as_ptr()),
    Ptr::new(c"default_string".as_ptr()),
    Ptr::new(c"defer_string".as_ptr()),
    Ptr::new(c"Deferred_Module_string".as_ptr()),
    Ptr::new(c"defineProperty_string".as_ptr()),
    Ptr::new(c"deleteProperty_string".as_ptr()),
    Ptr::new(c"detached_string".as_ptr()),
    Ptr::new(c"direction_string".as_ptr()),
    Ptr::new(c"disambiguation_string".as_ptr()),
    Ptr::new(c"disjunction_string".as_ptr()),
    Ptr::new(c"disposed_string".as_ptr()),
    Ptr::new(c"done_string".as_ptr()),
    Ptr::new(c"dot_brand_string".as_ptr()),
    Ptr::new(c"dot_catch_string".as_ptr()),
    Ptr::new(c"dot_default_string".as_ptr()),
    Ptr::new(c"dot_for_string".as_ptr()),
    Ptr::new(c"dot_generator_object_string".as_ptr()),
    Ptr::new(c"dot_home_object_string".as_ptr()),
    Ptr::new(c"dot_new_target_string".as_ptr()),
    Ptr::new(c"dot_repl_result_string".as_ptr()),
    Ptr::new(c"dot_result_string".as_ptr()),
    Ptr::new(c"dot_static_home_object_string".as_ptr()),
    Ptr::new(c"dot_switch_tag_string".as_ptr()),
    Ptr::new(c"dot_this_function_string".as_ptr()),
    Ptr::new(c"dotAll_string".as_ptr()),
    Ptr::new(c"element_string".as_ptr()),
    Ptr::new(c"epochMilliseconds_string".as_ptr()),
    Ptr::new(c"epochNanoseconds_string".as_ptr()),
    Ptr::new(c"era_string".as_ptr()),
    Ptr::new(c"eraYear_string".as_ptr()),
    Ptr::new(c"Error_string".as_ptr()),
    Ptr::new(c"error_string".as_ptr()),
    Ptr::new(c"error_to_string".as_ptr()),
    Ptr::new(c"errors_string".as_ptr()),
    Ptr::new(c"eval_string".as_ptr()),
    Ptr::new(c"EvalError_string".as_ptr()),
    Ptr::new(c"exception_string".as_ptr()),
    Ptr::new(c"exec_string".as_ptr()),
    Ptr::new(c"false_string".as_ptr()),
    Ptr::new(c"fields_string".as_ptr()),
    Ptr::new(c"FinalizationRegistry_string".as_ptr()),
    Ptr::new(c"flags_string".as_ptr()),
    Ptr::new(c"Float16Array_string".as_ptr()),
    Ptr::new(c"Float32Array_string".as_ptr()),
    Ptr::new(c"Float64Array_string".as_ptr()),
    Ptr::new(c"fractionalSecondDigits_string".as_ptr()),
    Ptr::new(c"from_string".as_ptr()),
    Ptr::new(c"function_native_code_string".as_ptr()),
    Ptr::new(c"Function_prototype_apply_string".as_ptr()),
    Ptr::new(c"Function_prototype_call_string".as_ptr()),
    Ptr::new(c"Function_string".as_ptr()),
    Ptr::new(c"function_string".as_ptr()),
    Ptr::new(c"function_to_string".as_ptr()),
    Ptr::new(c"Generator_string".as_ptr()),
    Ptr::new(c"get_space_string".as_ptr()),
    Ptr::new(c"get_string".as_ptr()),
    Ptr::new(c"getOffsetNanosecondsFor_string".as_ptr()),
    Ptr::new(c"getOwnPropertyDescriptor_string".as_ptr()),
    Ptr::new(c"getPossibleInstantsFor_string".as_ptr()),
    Ptr::new(c"getPrototypeOf_string".as_ptr()),
    Ptr::new(c"getTimeZoneTransition_string".as_ptr()),
    Ptr::new(c"global_string".as_ptr()),
    Ptr::new(c"globalThis_string".as_ptr()),
    Ptr::new(c"groups_string".as_ptr()),
    Ptr::new(c"growable_string".as_ptr()),
    Ptr::new(c"has_string".as_ptr()),
    Ptr::new(c"hasIndices_string".as_ptr()),
    Ptr::new(c"hour_string".as_ptr()),
    Ptr::new(c"hours_string".as_ptr()),
    Ptr::new(c"hoursInDay_string".as_ptr()),
    Ptr::new(c"id_string".as_ptr()),
    Ptr::new(c"ignoreCase_string".as_ptr()),
    Ptr::new(c"illegal_access_string".as_ptr()),
    Ptr::new(c"illegal_argument_string".as_ptr()),
    Ptr::new(c"immutable_string".as_ptr()),
    Ptr::new(c"index_string".as_ptr()),
    Ptr::new(c"indices_string".as_ptr()),
    Ptr::new(c"Infinity_string".as_ptr()),
    Ptr::new(c"infinity_string".as_ptr()),
    Ptr::new(c"inLeapYear_string".as_ptr()),
    Ptr::new(c"input_string".as_ptr()),
    Ptr::new(c"instance_members_initializer_string".as_ptr()),
    Ptr::new(c"Int16Array_string".as_ptr()),
    Ptr::new(c"Int32Array_string".as_ptr()),
    Ptr::new(c"Int8Array_string".as_ptr()),
    Ptr::new(c"isExtensible_string".as_ptr()),
    Ptr::new(c"iso8601_string".as_ptr()),
    Ptr::new(c"isoDay_string".as_ptr()),
    Ptr::new(c"isoHour_string".as_ptr()),
    Ptr::new(c"isoMicrosecond_string".as_ptr()),
    Ptr::new(c"isoMillisecond_string".as_ptr()),
    Ptr::new(c"isoMinute_string".as_ptr()),
    Ptr::new(c"isoMonth_string".as_ptr()),
    Ptr::new(c"isoNanosecond_string".as_ptr()),
    Ptr::new(c"isoSecond_string".as_ptr()),
    Ptr::new(c"isoYear_string".as_ptr()),
    Ptr::new(c"Iterator_string".as_ptr()),
    Ptr::new(c"jsMemoryEstimate_string".as_ptr()),
    Ptr::new(c"jsMemoryRange_string".as_ptr()),
    Ptr::new(c"keys_string".as_ptr()),
    Ptr::new(c"largestUnit_string".as_ptr()),
    Ptr::new(c"last_chunk_handling_string".as_ptr()),
    Ptr::new(c"lastIndex_string".as_ptr()),
    Ptr::new(c"let_string".as_ptr()),
    Ptr::new(c"line_string".as_ptr()),
    Ptr::new(c"linear_string".as_ptr()),
    Ptr::new(c"LinkError_string".as_ptr()),
    Ptr::new(c"long_string".as_ptr()),
    Ptr::new(c"Map_string".as_ptr()),
    Ptr::new(c"MapIterator_string".as_ptr()),
    Ptr::new(c"max_byte_length_string".as_ptr()),
    Ptr::new(c"medium_string".as_ptr()),
    Ptr::new(c"mergeFields_string".as_ptr()),
    Ptr::new(c"message_string".as_ptr()),
    Ptr::new(c"meta_string".as_ptr()),
    Ptr::new(c"microsecond_string".as_ptr()),
    Ptr::new(c"microseconds_string".as_ptr()),
    Ptr::new(c"millisecond_string".as_ptr()),
    Ptr::new(c"milliseconds_string".as_ptr()),
    Ptr::new(c"minus_Infinity_string".as_ptr()),
    Ptr::new(c"minute_string".as_ptr()),
    Ptr::new(c"minutes_string".as_ptr()),
    Ptr::new(c"Module_string".as_ptr()),
    Ptr::new(c"month_string".as_ptr()),
    Ptr::new(c"monthCode_string".as_ptr()),
    Ptr::new(c"monthDayFromFields_string".as_ptr()),
    Ptr::new(c"months_string".as_ptr()),
    Ptr::new(c"monthsInYear_string".as_ptr()),
    Ptr::new(c"multiline_string".as_ptr()),
    Ptr::new(c"NaN_string".as_ptr()),
    Ptr::new(c"nanosecond_string".as_ptr()),
    Ptr::new(c"nanoseconds_string".as_ptr()),
    Ptr::new(c"narrow_string".as_ptr()),
    Ptr::new(c"native_string".as_ptr()),
    Ptr::new(c"NFC_string".as_ptr()),
    Ptr::new(c"NFD_string".as_ptr()),
    Ptr::new(c"NFKC_string".as_ptr()),
    Ptr::new(c"NFKD_string".as_ptr()),
    Ptr::new(c"not_equal_string".as_ptr()),
    Ptr::new(c"null_string".as_ptr()),
    Ptr::new(c"null_to_string".as_ptr()),
    Ptr::new(c"Number_string".as_ptr()),
    Ptr::new(c"number_string".as_ptr()),
    Ptr::new(c"number_to_string".as_ptr()),
    Ptr::new(c"Object_prototype_string".as_ptr()),
    Ptr::new(c"Object_string".as_ptr()),
    Ptr::new(c"object_string".as_ptr()),
    Ptr::new(c"object_to_string".as_ptr()),
    Ptr::new(c"offset_string".as_ptr()),
    Ptr::new(c"offsetNanoseconds_string".as_ptr()),
    Ptr::new(c"ok_string".as_ptr()),
    Ptr::new(c"other_string".as_ptr()),
    Ptr::new(c"overflow_string".as_ptr()),
    Ptr::new(c"ownKeys_string".as_ptr()),
    Ptr::new(c"percent_string".as_ptr()),
    Ptr::new(c"plainDate_string".as_ptr()),
    Ptr::new(c"plainTime_string".as_ptr()),
    Ptr::new(c"position_string".as_ptr()),
    Ptr::new(c"preventExtensions_string".as_ptr()),
    Ptr::new(c"private_constructor_string".as_ptr()),
    Ptr::new(c"Promise_string".as_ptr()),
    Ptr::new(c"promise_string".as_ptr()),
    Ptr::new(c"proto_string".as_ptr()),
    Ptr::new(c"proxy_string".as_ptr()),
    Ptr::new(c"Proxy_string".as_ptr()),
    Ptr::new(c"query_colon_string".as_ptr()),
    Ptr::new(c"RangeError_string".as_ptr()),
    Ptr::new(c"raw_json_string".as_ptr()),
    Ptr::new(c"raw_string".as_ptr()),
    Ptr::new(c"read_string".as_ptr()),
    Ptr::new(c"ReferenceError_string".as_ptr()),
    Ptr::new(c"ReflectGet_string".as_ptr()),
    Ptr::new(c"ReflectHas_string".as_ptr()),
    Ptr::new(c"RegExp_string".as_ptr()),
    Ptr::new(c"regexp_to_string".as_ptr()),
    Ptr::new(c"reject_string".as_ptr()),
    Ptr::new(c"relativeTo_string".as_ptr()),
    Ptr::new(c"resizable_string".as_ptr()),
    Ptr::new(c"ResizableArrayBuffer_string".as_ptr()),
    Ptr::new(c"return_string".as_ptr()),
    Ptr::new(c"revoke_string".as_ptr()),
    Ptr::new(c"roundingIncrement_string".as_ptr()),
    Ptr::new(c"roundingMode_string".as_ptr()),
    Ptr::new(c"RuntimeError_string".as_ptr()),
    Ptr::new(c"Script_string".as_ptr()),
    Ptr::new(c"script_string".as_ptr()),
    Ptr::new(c"second_string".as_ptr()),
    Ptr::new(c"seconds_string".as_ptr()),
    Ptr::new(c"sentence_string".as_ptr()),
    Ptr::new(c"set_space_string".as_ptr()),
    Ptr::new(c"Set_string".as_ptr()),
    Ptr::new(c"set_string".as_ptr()),
    Ptr::new(c"SetIterator_string".as_ptr()),
    Ptr::new(c"setPrototypeOf_string".as_ptr()),
    Ptr::new(c"ShadowRealm_string".as_ptr()),
    Ptr::new(c"SharedArrayBuffer_string".as_ptr()),
    Ptr::new(c"short_string".as_ptr()),
    Ptr::new(c"sign_string".as_ptr()),
    Ptr::new(c"size_string".as_ptr()),
    Ptr::new(c"smallestUnit_string".as_ptr()),
    Ptr::new(c"source_string".as_ptr()),
    Ptr::new(c"sourceText_string".as_ptr()),
    Ptr::new(c"stack_string".as_ptr()),
    Ptr::new(c"stackTraceLimit_string".as_ptr()),
    Ptr::new(c"static_initializer_string".as_ptr()),
    Ptr::new(c"sticky_string".as_ptr()),
    Ptr::new(c"String_string".as_ptr()),
    Ptr::new(c"string_string".as_ptr()),
    Ptr::new(c"string_to_string".as_ptr()),
    Ptr::new(c"suppressed_string".as_ptr()),
    Ptr::new(c"SuppressedError_string".as_ptr()),
    Ptr::new(c"SuspendError_string".as_ptr()),
    Ptr::new(c"Symbol_iterator_string".as_ptr()),
    Ptr::new(c"Symbol_match_all_string".as_ptr()),
    Ptr::new(c"Symbol_replace_string".as_ptr()),
    Ptr::new(c"symbol_species_string".as_ptr()),
    Ptr::new(c"Symbol_species_string".as_ptr()),
    Ptr::new(c"Symbol_split_string".as_ptr()),
    Ptr::new(c"Symbol_string".as_ptr()),
    Ptr::new(c"symbol_string".as_ptr()),
    Ptr::new(c"SyntaxError_string".as_ptr()),
    Ptr::new(c"target_string".as_ptr()),
    Ptr::new(c"this_string".as_ptr()),
    Ptr::new(c"throw_string".as_ptr()),
    Ptr::new(c"timed_out_string".as_ptr()),
    Ptr::new(c"timeZone_string".as_ptr()),
    Ptr::new(c"timeZoneId_string".as_ptr()),
    Ptr::new(c"timeZoneName_string".as_ptr()),
    Ptr::new(c"toJSON_string".as_ptr()),
    Ptr::new(c"toString_string".as_ptr()),
    Ptr::new(c"total_string".as_ptr()),
    Ptr::new(c"true_string".as_ptr()),
    Ptr::new(c"TypedArrayLength_string".as_ptr()),
    Ptr::new(c"TypeError_string".as_ptr()),
    Ptr::new(c"Uint16Array_string".as_ptr()),
    Ptr::new(c"Uint32Array_string".as_ptr()),
    Ptr::new(c"Uint8Array_string".as_ptr()),
    Ptr::new(c"Uint8ClampedArray_string".as_ptr()),
    Ptr::new(c"undefined_string".as_ptr()),
    Ptr::new(c"undefined_to_string".as_ptr()),
    Ptr::new(c"unicode_string".as_ptr()),
    Ptr::new(c"unicodeSets_string".as_ptr()),
    Ptr::new(c"unit_string".as_ptr()),
    Ptr::new(c"URIError_string".as_ptr()),
    Ptr::new(c"UTC_string".as_ptr()),
    Ptr::new(c"WeakMap_string".as_ptr()),
    Ptr::new(c"WeakRef_string".as_ptr()),
    Ptr::new(c"WeakSet_string".as_ptr()),
    Ptr::new(c"WebAssemblyException_string".as_ptr()),
    Ptr::new(c"WebAssemblyModule_string".as_ptr()),
    Ptr::new(c"week_string".as_ptr()),
    Ptr::new(c"weekOfYear_string".as_ptr()),
    Ptr::new(c"weeks_string".as_ptr()),
    Ptr::new(c"with_string".as_ptr()),
    Ptr::new(c"word_string".as_ptr()),
    Ptr::new(c"written_string".as_ptr()),
    Ptr::new(c"year_string".as_ptr()),
    Ptr::new(c"yearMonthFromFields_string".as_ptr()),
    Ptr::new(c"yearOfWeek_string".as_ptr()),
    Ptr::new(c"years_string".as_ptr()),
    Ptr::new(c"not_mapped_symbol".as_ptr()),
    Ptr::new(c"uninitialized_symbol".as_ptr()),
    Ptr::new(c"megamorphic_symbol".as_ptr()),
    Ptr::new(c"elements_transition_symbol".as_ptr()),
    Ptr::new(c"mega_dom_symbol".as_ptr()),
    Ptr::new(c"array_buffer_wasm_memory_symbol".as_ptr()),
    Ptr::new(c"call_site_info_symbol".as_ptr()),
    Ptr::new(c"class_fields_symbol".as_ptr()),
    Ptr::new(c"class_positions_symbol".as_ptr()),
    Ptr::new(c"detached_symbol".as_ptr()),
    Ptr::new(c"error_end_pos_symbol".as_ptr()),
    Ptr::new(c"error_message_symbol".as_ptr()),
    Ptr::new(c"error_script_symbol".as_ptr()),
    Ptr::new(c"error_stack_symbol".as_ptr()),
    Ptr::new(c"error_start_pos_symbol".as_ptr()),
    Ptr::new(c"frozen_symbol".as_ptr()),
    Ptr::new(c"interpreter_trampoline_symbol".as_ptr()),
    Ptr::new(c"native_context_index_symbol".as_ptr()),
    Ptr::new(c"nonextensible_symbol".as_ptr()),
    Ptr::new(c"promise_debug_message_symbol".as_ptr()),
    Ptr::new(c"promise_forwarding_handler_symbol".as_ptr()),
    Ptr::new(c"promise_handled_by_symbol".as_ptr()),
    Ptr::new(c"promise_awaited_by_symbol".as_ptr()),
    Ptr::new(c"regexp_result_regexp_input_symbol".as_ptr()),
    Ptr::new(c"regexp_result_regexp_last_index_symbol".as_ptr()),
    Ptr::new(c"sealed_symbol".as_ptr()),
    Ptr::new(c"template_literal_function_literal_id_symbol".as_ptr()),
    Ptr::new(c"template_literal_slot_id_symbol".as_ptr()),
    Ptr::new(c"wasm_cross_instance_call_symbol".as_ptr()),
    Ptr::new(c"wasm_exception_tag_symbol".as_ptr()),
    Ptr::new(c"wasm_exception_values_symbol".as_ptr()),
    Ptr::new(c"wasm_uncatchable_symbol".as_ptr()),
    Ptr::new(c"wasm_debug_proxy_cache_symbol".as_ptr()),
    Ptr::new(c"wasm_debug_proxy_names_symbol".as_ptr()),
    Ptr::new(c"async_iterator_symbol".as_ptr()),
    Ptr::new(c"intl_fallback_symbol".as_ptr()),
    Ptr::new(c"match_symbol".as_ptr()),
    Ptr::new(c"search_symbol".as_ptr()),
    Ptr::new(c"unscopables_symbol".as_ptr()),
    Ptr::new(c"dispose_symbol".as_ptr()),
    Ptr::new(c"async_dispose_symbol".as_ptr()),
    Ptr::new(c"has_instance_symbol".as_ptr()),
    Ptr::new(c"to_string_tag_symbol".as_ptr()),
    Ptr::new(c"promise_fulfill_reaction_job_task_map".as_ptr()),
    Ptr::new(c"promise_reject_reaction_job_task_map".as_ptr()),
    Ptr::new(c"async_resume_task_map".as_ptr()),
    Ptr::new(c"callable_task_map".as_ptr()),
    Ptr::new(c"callback_task_map".as_ptr()),
    Ptr::new(c"promise_resolve_thenable_job_task_map".as_ptr()),
    Ptr::new(c"access_check_info_map".as_ptr()),
    Ptr::new(c"accessor_pair_map".as_ptr()),
    Ptr::new(c"aliased_arguments_entry_map".as_ptr()),
    Ptr::new(c"array_boilerplate_description_map".as_ptr()),
    Ptr::new(c"async_generator_request_map".as_ptr()),
    Ptr::new(c"break_point_map".as_ptr()),
    Ptr::new(c"break_point_info_map".as_ptr()),
    Ptr::new(c"bytecode_wrapper_map".as_ptr()),
    Ptr::new(c"call_site_info_map".as_ptr()),
    Ptr::new(c"class_boilerplate_map".as_ptr()),
    Ptr::new(c"class_positions_map".as_ptr()),
    Ptr::new(c"code_wrapper_map".as_ptr()),
    Ptr::new(c"debug_script_scope_info_map".as_ptr()),
    Ptr::new(c"enum_cache_map".as_ptr()),
    Ptr::new(c"error_stack_data_map".as_ptr()),
    Ptr::new(c"for_in_enumerator_holder_map".as_ptr()),
    Ptr::new(c"function_template_rare_data_map".as_ptr()),
    Ptr::new(c"module_request_map".as_ptr()),
    Ptr::new(c"promise_capability_map".as_ptr()),
    Ptr::new(c"promise_reaction_map".as_ptr()),
    Ptr::new(c"property_descriptor_object_map".as_ptr()),
    Ptr::new(c"prototype_info_map".as_ptr()),
    Ptr::new(c"prototype_shared_closure_info_map".as_ptr()),
    Ptr::new(c"regexp_boilerplate_description_map".as_ptr()),
    Ptr::new(c"regexp_data_wrapper_map".as_ptr()),
    Ptr::new(c"script_map".as_ptr()),
    Ptr::new(c"script_or_module_map".as_ptr()),
    Ptr::new(c"module_info_entry_map".as_ptr()),
    Ptr::new(c"stack_frame_info_map".as_ptr()),
    Ptr::new(c"stack_trace_info_map".as_ptr()),
    Ptr::new(c"template_object_description_map".as_ptr()),
    Ptr::new(c"tuple2_map".as_ptr()),
    Ptr::new(c"wasm_exception_tag_map".as_ptr()),
    Ptr::new(c"allocation_site_map".as_ptr()),
    Ptr::new(c"constructor_string".as_ptr()),
    Ptr::new(c"next_string".as_ptr()),
    Ptr::new(c"resolve_string".as_ptr()),
    Ptr::new(c"then_string".as_ptr()),
    Ptr::new(c"valueOf_string".as_ptr()),
    Ptr::new(c"iterator_symbol".as_ptr()),
    Ptr::new(c"match_all_symbol".as_ptr()),
    Ptr::new(c"replace_symbol".as_ptr()),
    Ptr::new(c"species_symbol".as_ptr()),
    Ptr::new(c"split_symbol".as_ptr()),
    Ptr::new(c"to_primitive_symbol".as_ptr()),
    Ptr::new(c"is_concat_spreadable_symbol".as_ptr()),
    Ptr::new(c"load_handler1_map".as_ptr()),
    Ptr::new(c"load_handler2_map".as_ptr()),
    Ptr::new(c"load_handler3_map".as_ptr()),
    Ptr::new(c"load_handler4_map".as_ptr()),
    Ptr::new(c"load_handler5_map".as_ptr()),
    Ptr::new(c"store_handler0_map".as_ptr()),
    Ptr::new(c"store_handler1_map".as_ptr()),
    Ptr::new(c"store_handler2_map".as_ptr()),
    Ptr::new(c"store_handler3_map".as_ptr()),
    Ptr::new(c"external_map".as_ptr()),
    Ptr::new(c"message_object_map".as_ptr()),
    Ptr::new(c"cpp_heap_external_map".as_ptr()),
    Ptr::new(c"cpp_gc_managed_base_map".as_ptr()),
    Ptr::new(c"arguments_iterator_accessor".as_ptr()),
    Ptr::new(c"array_length_accessor".as_ptr()),
    Ptr::new(c"bound_function_length_accessor".as_ptr()),
    Ptr::new(c"bound_function_name_accessor".as_ptr()),
    Ptr::new(c"function_name_accessor".as_ptr()),
    Ptr::new(c"function_length_accessor".as_ptr()),
    Ptr::new(c"function_prototype_accessor".as_ptr()),
    Ptr::new(c"module_namespace_property_accessor".as_ptr()),
    Ptr::new(c"string_length_accessor".as_ptr()),
    Ptr::new(c"value_unavailable_accessor".as_ptr()),
    Ptr::new(c"wrapped_function_length_accessor".as_ptr()),
    Ptr::new(c"wrapped_function_name_accessor".as_ptr()),
    Ptr::new(c"lazy_closure_accessor".as_ptr()),
    Ptr::new(c"empty_script".as_ptr()),
    Ptr::new(c"no_elements_protector".as_ptr()),
    Ptr::new(c"mega_dom_protector".as_ptr()),
    Ptr::new(c"no_profiling_protector".as_ptr()),
    Ptr::new(c"no_undetectable_objects_protector".as_ptr()),
    Ptr::new(c"is_concat_spreadable_protector".as_ptr()),
    Ptr::new(c"array_species_protector".as_ptr()),
    Ptr::new(c"typed_array_species_protector".as_ptr()),
    Ptr::new(c"no_date_time_configuration_change_protector".as_ptr()),
    Ptr::new(c"promise_species_protector".as_ptr()),
    Ptr::new(c"regexp_species_protector".as_ptr()),
    Ptr::new(c"string_length_protector".as_ptr()),
    Ptr::new(c"array_iterator_protector".as_ptr()),
    Ptr::new(c"array_buffer_detaching_protector".as_ptr()),
    Ptr::new(c"array_buffer_mutable_protector".as_ptr()),
    Ptr::new(c"promise_hook_protector".as_ptr()),
    Ptr::new(c"promise_resolve_protector".as_ptr()),
    Ptr::new(c"map_iterator_protector".as_ptr()),
    Ptr::new(c"promise_then_protector".as_ptr()),
    Ptr::new(c"set_iterator_protector".as_ptr()),
    Ptr::new(c"string_iterator_protector".as_ptr()),
    Ptr::new(c"string_wrapper_to_primitive_protector".as_ptr()),
    Ptr::new(c"number_string_not_regexp_like_protector".as_ptr()),
    Ptr::new(c"short_string_cache".as_ptr()),
    Ptr::new(c"string_split_cache".as_ptr()),
    Ptr::new(c"regexp_multiple_cache".as_ptr()),
    Ptr::new(c"regexp_match_global_atom_cache".as_ptr()),
    Ptr::new(c"builtins_constants_table".as_ptr()),
    Ptr::new(c"source_text_module_execute_async_module_fulfilled_sfi".as_ptr()),
    Ptr::new(c"source_text_module_execute_async_module_rejected_sfi".as_ptr()),
    Ptr::new(c"async_disposable_stack_on_fulfilled_shared_fun".as_ptr()),
    Ptr::new(c"async_disposable_stack_on_rejected_shared_fun".as_ptr()),
    Ptr::new(c"async_dispose_from_sync_dispose_shared_fun".as_ptr()),
    Ptr::new(c"proxy_revoke_shared_fun".as_ptr()),
    Ptr::new(c"async_from_sync_iterator_close_sync_and_rethrow_shared_fun".as_ptr()),
    Ptr::new(c"async_function_await_reject_closure_shared_fun".as_ptr()),
    Ptr::new(c"async_function_await_resolve_closure_shared_fun".as_ptr()),
    Ptr::new(c"async_generator_await_reject_closure_shared_fun".as_ptr()),
    Ptr::new(c"async_generator_await_resolve_closure_shared_fun".as_ptr()),
    Ptr::new(c"async_generator_yield_with_await_resolve_closure_shared_fun".as_ptr()),
    Ptr::new(c"async_generator_return_closed_resolve_closure_shared_fun".as_ptr()),
    Ptr::new(c"async_generator_return_closed_reject_closure_shared_fun".as_ptr()),
    Ptr::new(c"async_generator_return_resolve_closure_shared_fun".as_ptr()),
    Ptr::new(c"async_iterator_value_unwrap_shared_fun".as_ptr()),
    Ptr::new(c"array_from_async_array_like_on_fulfilled_shared_fun".as_ptr()),
    Ptr::new(c"array_from_async_array_like_on_rejected_shared_fun".as_ptr()),
    Ptr::new(c"array_from_async_iterable_on_fulfilled_shared_fun".as_ptr()),
    Ptr::new(c"array_from_async_iterable_on_rejected_shared_fun".as_ptr()),
    Ptr::new(c"promise_capability_default_resolve_shared_fun".as_ptr()),
    Ptr::new(c"promise_capability_default_reject_shared_fun".as_ptr()),
    Ptr::new(c"promise_get_capabilities_executor_shared_fun".as_ptr()),
    Ptr::new(c"promise_all_settled_resolve_element_closure_shared_fun".as_ptr()),
    Ptr::new(c"promise_all_settled_reject_element_closure_shared_fun".as_ptr()),
    Ptr::new(c"promise_all_resolve_element_closure_shared_fun".as_ptr()),
    Ptr::new(c"promise_any_reject_element_closure_shared_fun".as_ptr()),
    Ptr::new(c"promise_thrower_finally_shared_fun".as_ptr()),
    Ptr::new(c"promise_value_thunk_finally_shared_fun".as_ptr()),
    Ptr::new(c"promise_then_finally_shared_fun".as_ptr()),
    Ptr::new(c"promise_catch_finally_shared_fun".as_ptr()),
    Ptr::new(c"shadow_realm_import_value_fulfilled_shared_fun".as_ptr()),
    Ptr::new(c"async_iterator_prototype_async_dispose_resolve_closure_shared_fun".as_ptr()),
    Ptr::new(c"empty_trusted_byte_array".as_ptr()),
    Ptr::new(c"empty_trusted_fixed_array".as_ptr()),
    Ptr::new(c"empty_trusted_weak_fixed_array".as_ptr()),
    Ptr::new(c"empty_protected_fixed_array".as_ptr()),
    Ptr::new(c"empty_protected_weak_fixed_array".as_ptr()),
    Ptr::new(c"empty_wasm_dispatch_table".as_ptr()),
    Ptr::new(c"smi_string_cache".as_ptr()),
    Ptr::new(c"double_string_cache".as_ptr()),
    Ptr::new(c"regexp_split_cache".as_ptr()),
    Ptr::new(c"cached_bigint_divisor".as_ptr()),
    Ptr::new(c"next_cached_bigint_divisor".as_ptr()),
    Ptr::new(c"public_symbol_table".as_ptr()),
    Ptr::new(c"api_symbol_table".as_ptr()),
    Ptr::new(c"api_private_symbol_table".as_ptr()),
    Ptr::new(c"script_list".as_ptr()),
    Ptr::new(c"materialized_objects".as_ptr()),
    Ptr::new(c"detached_contexts".as_ptr()),
    Ptr::new(c"feedback_vectors_for_profiling_tools".as_ptr()),
    Ptr::new(c"serialized_objects".as_ptr()),
    Ptr::new(c"serialized_global_proxy_sizes".as_ptr()),
    Ptr::new(c"message_listeners".as_ptr()),
    Ptr::new(c"current_microtask".as_ptr()),
    Ptr::new(c"weak_refs_keep_during_job".as_ptr()),
    Ptr::new(c"functions_marked_for_manual_optimization".as_ptr()),
    Ptr::new(c"functions_marked_for_disabled_eager_inlining".as_ptr()),
    Ptr::new(c"basic_block_profiling_data".as_ptr()),
    Ptr::new(c"shared_wasm_memories".as_ptr()),
    Ptr::new(c"locals_block_list_cache".as_ptr()),
    Ptr::new(c"js_to_wasm_wrappers".as_ptr()),
    Ptr::new(c"wasm_canonical_rtts".as_ptr()),
    Ptr::new(c"wasm_shared_canonical_rtts".as_ptr()),
    Ptr::new(c"error_stack_getter_fun_template".as_ptr()),
    Ptr::new(c"error_stack_setter_fun_template".as_ptr()),
    Ptr::new(c"last_script_id".as_ptr()),
    Ptr::new(c"last_debugging_id".as_ptr()),
    Ptr::new(c"last_stack_trace_id".as_ptr()),
    Ptr::new(c"next_template_serial_number".as_ptr()),
    Ptr::new(c"construct_stub_create_deopt_pc_offset".as_ptr()),
    Ptr::new(c"construct_stub_invoke_deopt_pc_offset".as_ptr()),
    Ptr::new(c"deopt_pc_offset_after_adapt_shadow_stack".as_ptr()),
    Ptr::new(c"interpreter_entry_return_pc_offset".as_ptr()),
]);

impl RootsTable {
    /// Returns heap number with identical value if it already exists or the empty
    /// handle otherwise.
    pub unsafe fn find_heap_number(&self, value: f64) -> Handle_2<HeapNumber> {
        let bits = bit_cast::<usize, _>(value.p());
        let mut pos = RootIndex::FIRST_HEAP_NUMBER_ROOT;
        while pos as u16 <= RootIndex::LAST_HEAP_NUMBER_ROOT as u16 {
            let root =
                cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(TaggedObject::with_usize(*self.index_mut(pos)));
            if bit_cast::<usize, _>(Ptr::to(&mut root.value())) == bits {
                return Handle_2::with_location(self.index_mut(pos));
            }
            inc(pos.p());
        }
        Handle_2::new()
    }
}

impl ReadOnlyRoots {
    /// For `v8_enable_map_packing=true`, this will return a packed (also untagged)
    /// map-word instead of a tagged heap pointer.
    pub unsafe fn one_pointer_filler_map_word(&self) -> MapWord {
        MapWord::from_map(Tagged::from_tagged_read_only(self.one_pointer_filler_map()))
    }

    /// Iterate over all the read-only roots. This is not necessary for garbage
    /// collection and is usually only performed as part of (de)serialization or
    /// heap verification.
    pub unsafe fn iterate(&self, visitor: Ptr<RootVisitor>) {
        visitor.visit_root_pointers(
            Root::ReadOnlyRootList,
            Ptr::null(),
            FullObjectSlot::with_ptr_ptr(self.read_only_roots),
            FullObjectSlot::with_ptr_ptr(self.read_only_roots.add(Self::ENTRIES_COUNT)),
        );
        visitor.dyn_synchronize(SyncTag::ReadOnlyRootList);
    }

    pub unsafe fn verify_name_for_protectors_pages(&self) {
        // The symbols and strings that can cause protector invalidation should
        // reside on the same page so we can do a fast range check.
        check_eq!(
            BasePage::from_address(self.first_name_for_protector()),
            BasePage::from_address(self.last_name_for_protector()),
            c"BasePage::FromAddress(first_name_for_protector()) == BasePage::FromAddress(last_name_for_protector())"
        );
    }

    /// Uncompress pointers in the static roots table and store them into the
    /// actual roots table.
    pub unsafe fn init_from_static_roots_table(&self, cage_base: usize) {
        check!(true, c"V8_STATIC_ROOTS_BOOL");
        let mut pos = RootIndex::FIRST_READ_ONLY_ROOT;
        while pos as u16 <= RootIndex::LAST_READ_ONLY_ROOT as u16 {
            let ptr = V8HeapCompressionScheme::decompress_tagged(crate::static_roots::AddressOf(pos));
            // DCHECK(!is_initialized(pos));
            *self.read_only_roots.add(pos as usize).m() = ptr;
            inc(pos.p());
        }
    }
}
