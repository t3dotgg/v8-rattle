// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/setup-heap-internal.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::SMI_MIN_VALUE;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_script::UnboundScript;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional;
use crate::lib::string_view::string_view;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_29, BitField};
use crate::src::base::logging::{check_eq_3, check_lt, v8_fatal};
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::base::vector::{Vector, one_byte_vector_with_length};
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::copies::src::base::logging::cmp_eq_impl;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::common::globals::{
    ADAPT, AllocationAlignment, AllocationHint, AllocationType, HOLE_NAN_INT64, HeapObjectReferenceType,
    INITIAL_GC_EPOCH, InterceptorKind, LanguageMode, MAX_SAFE_INTEGER, MAX_UINT32, MinimumCapacity,
    PREALLOCATED_NUMBER_STRING_TABLE_SIZE, RELAXED_STORE, SYSTEM_POINTER_SIZE, ScriptEventType, TAGGED_SIZE,
    UNDEFINED_NAN_INT64,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::{AllocationRetryMode, HeapAllocator};
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use crate::src::numbers::conversions::int_to_string_view;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::AliasedArgumentsEntry;
use crate::src::objects::bytecode_array::BytecodeWrapper;
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{cast, unchecked_cast, unchecked_cast_2, unchecked_cast_heap_object};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::{ContextCell, ContextField};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, DebugInfo, DebugScriptScopeInfo, ErrorStackData, StackFrameInfo, StackTraceInfo,
};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache, FastIterableState};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary, NumberDictionaryShape};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::fixed_array::{
    ArrayList, DEFAULT_MODE, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{HashTable, RegisteredSymbolTable, RegisteredSymbolTableShape};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, Hole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_generator::AsyncGeneratorRequest;
use crate::src::objects::js_objects::{JSExternalObject, JSMessageObject};
use crate::src::objects::js_regexp::{AtomRegExpData, IrRegExpData, RegExpData, RegExpDataWrapper};
use crate::src::objects::js_weak_refs::WeakCell;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ClassBoilerplate, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
    RegExpBoilerplateDescription,
};
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::{Map, MapBits1, MapBits2, MapBits3};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{AsyncResumeTask, CallableTask, CallbackTask};
use crate::src::objects::module::ScriptOrModule;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::{Object, VARIABLE_SIZE_SENTINEL, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, False, Null, Oddball, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::promise::{
    PromiseCapability, PromiseFulfillReactionJobTask, PromiseReaction, PromiseRejectReactionJobTask,
    PromiseResolveThenableJobTask,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::property_details::INVALID_ENUM_CACHE_SENTINEL;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::{ScopeInfo, ScopeInfoFlags};
use crate::src::objects::script::{Script, ScriptType};
use crate::src::objects::shared_function_info::{
    InterpreterData, OnHeapBasicBlockProfilerData, SharedFunctionInfo, SharedFunctionInfoWrapper,
    UncompiledDataWithPreparseData, UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData,
    UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::sort_state::SortState;
use crate::src::objects::source_text_module::{ModuleRequest, SourceTextModule, SourceTextModuleInfoEntry};
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalTwoByteString, InternalizedString, SeqOneByteString, SlicedString,
    String, ThinString, UncachedExternalString,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::struct_::{AccessorPair, ClassPositions, ForInEnumeratorHolder, Tuple2};
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::{
    DictionaryTemplateInfo, FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo, TemplateInfo,
};
use crate::src::objects::turbofan_types::{
    TurbofanBitsetType, TurbofanHeapConstantType, TurbofanOtherNumberConstantType, TurbofanRangeType, TurbofanUnionType,
};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftWord32RangeType, TurboshaftWord64RangeType,
};
use crate::src::objects::union::{JSAny, MaybeObject, Number, Union, UnionTransitionArray};
use crate::src::regexp::regexp::{ResultsCache, ResultsCacheMatchGlobalAtom};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::wasm::value_type::WASM_FUNC_REF;
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmContinuationObject, WasmExceptionTag, WasmExportedFunctionData, WasmFastApiCallData,
    WasmFuncRef, WasmImportData, WasmInternalFunction, WasmNull, WasmResumeData, WasmStackObject, WasmStringViewIter,
    WasmSuspenderObject, WasmTrustedInstanceData,
};
use rt::offset_of;

pub unsafe fn create_shared_function_info(
    isolate: *mut Isolate,
    builtin: Builtin,
    len: i32,
    kind: FunctionKind,
) -> DirectHandle<SharedFunctionInfo> {
    let shared = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
        Isolate::factory(isolate),
        MaybeDirectHandle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin,
        len,
        ADAPT,
        kind,
    ));
    SharedFunctionInfo::set_language_mode(shared.arrow().arrow().arrow(), LanguageMode::Strict);
    shared
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantStringInit {
    pub contents: string_view,
    pub index: RootIndex,
}

pub static IMPORTANT_CONSTANT_STRING_TABLE: rt::Const<initializer_list<ConstantStringInit>> =
    rt::Const::new(initializer_list::<ConstantStringInit>::of(IMPORTANT_CONSTANT_STRING_TABLE_VALUE.p()));

pub static IMPORTANT_CONSTANT_STRING_TABLE_VALUE: rt::Const<[ConstantStringInit; 8]> = rt::Const::new([
    ConstantStringInit {
        contents: string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        index: RootIndex::KemptyString,
    },
    ConstantStringInit { contents: string_view::of(c"prototype"), index: RootIndex::KprototypeString },
    ConstantStringInit { contents: string_view::of(c"name"), index: RootIndex::KnameString },
    ConstantStringInit { contents: string_view::of(c"length"), index: RootIndex::KlengthString },
    ConstantStringInit { contents: string_view::of(c"enumerable"), index: RootIndex::KenumerableString },
    ConstantStringInit { contents: string_view::of(c"configurable"), index: RootIndex::KconfigurableString },
    ConstantStringInit { contents: string_view::of(c"value"), index: RootIndex::KvalueString },
    ConstantStringInit { contents: string_view::of(c"writable"), index: RootIndex::KwritableString },
]);

pub static NOT_IMPORTANT_CONSTANT_STRING_TABLE: rt::Const<initializer_list<ConstantStringInit>> =
    rt::Const::new(initializer_list::<ConstantStringInit>::of(NOT_IMPORTANT_CONSTANT_STRING_TABLE_VALUE.p()));

pub static NOT_IMPORTANT_CONSTANT_STRING_TABLE_VALUE: rt::Const<[ConstantStringInit; 715]> = rt::Const::new([
    ConstantStringInit { contents: string_view::of(c"adoptText"), index: RootIndex::KadoptTextString },
    ConstantStringInit { contents: string_view::of(c"approximatelySign"), index: RootIndex::KapproximatelySignString },
    ConstantStringInit { contents: string_view::of(c"baseName"), index: RootIndex::KbaseNameString },
    ConstantStringInit { contents: string_view::of(c"accounting"), index: RootIndex::KaccountingString },
    ConstantStringInit { contents: string_view::of(c"breakType"), index: RootIndex::KbreakTypeString },
    ConstantStringInit { contents: string_view::of(c"calendars"), index: RootIndex::KcalendarsString },
    ConstantStringInit { contents: string_view::of(c"cardinal"), index: RootIndex::KcardinalString },
    ConstantStringInit { contents: string_view::of(c"caseFirst"), index: RootIndex::KcaseFirstString },
    ConstantStringInit { contents: string_view::of(c"ceil"), index: RootIndex::KceilString },
    ConstantStringInit { contents: string_view::of(c"compare"), index: RootIndex::KcompareString },
    ConstantStringInit { contents: string_view::of(c"collation"), index: RootIndex::KcollationString },
    ConstantStringInit { contents: string_view::of(c"collations"), index: RootIndex::KcollationsString },
    ConstantStringInit { contents: string_view::of(c"compact"), index: RootIndex::KcompactString },
    ConstantStringInit { contents: string_view::of(c"compactDisplay"), index: RootIndex::KcompactDisplayString },
    ConstantStringInit { contents: string_view::of(c"currency"), index: RootIndex::KcurrencyString },
    ConstantStringInit { contents: string_view::of(c"currencyDisplay"), index: RootIndex::KcurrencyDisplayString },
    ConstantStringInit { contents: string_view::of(c"currencySign"), index: RootIndex::KcurrencySignString },
    ConstantStringInit { contents: string_view::of(c"dateStyle"), index: RootIndex::KdateStyleString },
    ConstantStringInit { contents: string_view::of(c"dateTimeField"), index: RootIndex::KdateTimeFieldString },
    ConstantStringInit { contents: string_view::of(c"dayPeriod"), index: RootIndex::KdayPeriodString },
    ConstantStringInit { contents: string_view::of(c"daysDisplay"), index: RootIndex::KdaysDisplayString },
    ConstantStringInit { contents: string_view::of(c"decimal"), index: RootIndex::KdecimalString },
    ConstantStringInit { contents: string_view::of(c"dialect"), index: RootIndex::KdialectString },
    ConstantStringInit { contents: string_view::of(c"digital"), index: RootIndex::KdigitalString },
    ConstantStringInit { contents: string_view::of(c"endRange"), index: RootIndex::KendRangeString },
    ConstantStringInit { contents: string_view::of(c"engineering"), index: RootIndex::KengineeringString },
    ConstantStringInit { contents: string_view::of(c"exceptZero"), index: RootIndex::KexceptZeroString },
    ConstantStringInit { contents: string_view::of(c"expand"), index: RootIndex::KexpandString },
    ConstantStringInit { contents: string_view::of(c"exponentInteger"), index: RootIndex::KexponentIntegerString },
    ConstantStringInit { contents: string_view::of(c"exponentMinusSign"), index: RootIndex::KexponentMinusSignString },
    ConstantStringInit { contents: string_view::of(c"exponentSeparator"), index: RootIndex::KexponentSeparatorString },
    ConstantStringInit { contents: string_view::of(c"fallback"), index: RootIndex::KfallbackString },
    ConstantStringInit { contents: string_view::of(c"first"), index: RootIndex::KfirstString },
    ConstantStringInit { contents: string_view::of(c"firstDay"), index: RootIndex::KfirstDayString },
    ConstantStringInit { contents: string_view::of(c"firstDayOfWeek"), index: RootIndex::KfirstDayOfWeekString },
    ConstantStringInit { contents: string_view::of(c"floor"), index: RootIndex::KfloorString },
    ConstantStringInit { contents: string_view::of(c"format"), index: RootIndex::KformatString },
    ConstantStringInit { contents: string_view::of(c"formatMatcher"), index: RootIndex::KformatMatcherString },
    ConstantStringInit { contents: string_view::of(c"fraction"), index: RootIndex::KfractionString },
    ConstantStringInit { contents: string_view::of(c"fractionalDigits"), index: RootIndex::KfractionalDigitsString },
    ConstantStringInit { contents: string_view::of(c"fractionalSecond"), index: RootIndex::KfractionalSecondString },
    ConstantStringInit { contents: string_view::of(c"full"), index: RootIndex::KfullString },
    ConstantStringInit { contents: string_view::of(c"granularity"), index: RootIndex::KgranularityString },
    ConstantStringInit { contents: string_view::of(c"grapheme"), index: RootIndex::KgraphemeString },
    ConstantStringInit { contents: string_view::of(c"group"), index: RootIndex::KgroupString },
    ConstantStringInit { contents: string_view::of(c"h11"), index: RootIndex::Kh11String },
    ConstantStringInit { contents: string_view::of(c"h12"), index: RootIndex::Kh12String },
    ConstantStringInit { contents: string_view::of(c"h23"), index: RootIndex::Kh23String },
    ConstantStringInit { contents: string_view::of(c"h24"), index: RootIndex::Kh24String },
    ConstantStringInit { contents: string_view::of(c"halfCeil"), index: RootIndex::KhalfCeilString },
    ConstantStringInit { contents: string_view::of(c"halfEven"), index: RootIndex::KhalfEvenString },
    ConstantStringInit { contents: string_view::of(c"halfExpand"), index: RootIndex::KhalfExpandString },
    ConstantStringInit { contents: string_view::of(c"halfFloor"), index: RootIndex::KhalfFloorString },
    ConstantStringInit { contents: string_view::of(c"halfTrunc"), index: RootIndex::KhalfTruncString },
    ConstantStringInit { contents: string_view::of(c"hour12"), index: RootIndex::Khour12String },
    ConstantStringInit { contents: string_view::of(c"hourCycle"), index: RootIndex::KhourCycleString },
    ConstantStringInit { contents: string_view::of(c"hourCycles"), index: RootIndex::KhourCyclesString },
    ConstantStringInit { contents: string_view::of(c"hoursDisplay"), index: RootIndex::KhoursDisplayString },
    ConstantStringInit { contents: string_view::of(c"ideo"), index: RootIndex::KideoString },
    ConstantStringInit { contents: string_view::of(c"ignorePunctuation"), index: RootIndex::KignorePunctuationString },
    ConstantStringInit { contents: string_view::of(c"Invalid Date"), index: RootIndex::Invalid_Date_string },
    ConstantStringInit { contents: string_view::of(c"integer"), index: RootIndex::KintegerString },
    ConstantStringInit { contents: string_view::of(c"isWordLike"), index: RootIndex::KisWordLikeString },
    ConstantStringInit { contents: string_view::of(c"kana"), index: RootIndex::KkanaString },
    ConstantStringInit { contents: string_view::of(c"language"), index: RootIndex::KlanguageString },
    ConstantStringInit { contents: string_view::of(c"languageDisplay"), index: RootIndex::KlanguageDisplayString },
    ConstantStringInit { contents: string_view::of(c"lessPrecision"), index: RootIndex::KlessPrecisionString },
    ConstantStringInit { contents: string_view::of(c"letter"), index: RootIndex::KletterString },
    ConstantStringInit { contents: string_view::of(c"list"), index: RootIndex::KlistString },
    ConstantStringInit { contents: string_view::of(c"literal"), index: RootIndex::KliteralString },
    ConstantStringInit { contents: string_view::of(c"locale"), index: RootIndex::KlocaleString },
    ConstantStringInit { contents: string_view::of(c"localeMatcher"), index: RootIndex::KlocaleMatcherString },
    ConstantStringInit { contents: string_view::of(c"loose"), index: RootIndex::KlooseString },
    ConstantStringInit { contents: string_view::of(c"lower"), index: RootIndex::KlowerString },
    ConstantStringInit { contents: string_view::of(c"ltr"), index: RootIndex::KltrString },
    ConstantStringInit {
        contents: string_view::of(c"maximumFractionDigits"),
        index: RootIndex::KmaximumFractionDigitsString,
    },
    ConstantStringInit {
        contents: string_view::of(c"maximumSignificantDigits"),
        index: RootIndex::KmaximumSignificantDigitsString,
    },
    ConstantStringInit {
        contents: string_view::of(c"microsecondsDisplay"),
        index: RootIndex::KmicrosecondsDisplayString,
    },
    ConstantStringInit {
        contents: string_view::of(c"millisecondsDisplay"),
        index: RootIndex::KmillisecondsDisplayString,
    },
    ConstantStringInit { contents: string_view::of(c"min2"), index: RootIndex::Kmin2String },
    ConstantStringInit { contents: string_view::of(c"minimalDays"), index: RootIndex::KminimalDaysString },
    ConstantStringInit {
        contents: string_view::of(c"minimumFractionDigits"),
        index: RootIndex::KminimumFractionDigitsString,
    },
    ConstantStringInit {
        contents: string_view::of(c"minimumIntegerDigits"),
        index: RootIndex::KminimumIntegerDigitsString,
    },
    ConstantStringInit {
        contents: string_view::of(c"minimumSignificantDigits"),
        index: RootIndex::KminimumSignificantDigitsString,
    },
    ConstantStringInit { contents: string_view::of(c"-0"), index: RootIndex::Kminus0 },
    ConstantStringInit { contents: string_view::of(c"minusSign"), index: RootIndex::KminusSignString },
    ConstantStringInit { contents: string_view::of(c"minutesDisplay"), index: RootIndex::KminutesDisplayString },
    ConstantStringInit { contents: string_view::of(c"monthsDisplay"), index: RootIndex::KmonthsDisplayString },
    ConstantStringInit { contents: string_view::of(c"morePrecision"), index: RootIndex::KmorePrecisionString },
    ConstantStringInit { contents: string_view::of(c"nan"), index: RootIndex::KnanString },
    ConstantStringInit {
        contents: string_view::of(c"nanosecondsDisplay"),
        index: RootIndex::KnanosecondsDisplayString,
    },
    ConstantStringInit { contents: string_view::of(c"narrowSymbol"), index: RootIndex::KnarrowSymbolString },
    ConstantStringInit { contents: string_view::of(c"negative"), index: RootIndex::KnegativeString },
    ConstantStringInit { contents: string_view::of(c"never"), index: RootIndex::KneverString },
    ConstantStringInit { contents: string_view::of(c"none"), index: RootIndex::KnoneString },
    ConstantStringInit { contents: string_view::of(c"notation"), index: RootIndex::KnotationString },
    ConstantStringInit { contents: string_view::of(c"normal"), index: RootIndex::KnormalString },
    ConstantStringInit { contents: string_view::of(c"numberingSystem"), index: RootIndex::KnumberingSystemString },
    ConstantStringInit { contents: string_view::of(c"numberingSystems"), index: RootIndex::KnumberingSystemsString },
    ConstantStringInit { contents: string_view::of(c"numeric"), index: RootIndex::KnumericString },
    ConstantStringInit { contents: string_view::of(c"ordinal"), index: RootIndex::KordinalString },
    ConstantStringInit { contents: string_view::of(c"percentSign"), index: RootIndex::KpercentSignString },
    ConstantStringInit { contents: string_view::of(c"plusSign"), index: RootIndex::KplusSignString },
    ConstantStringInit { contents: string_view::of(c"quarter"), index: RootIndex::KquarterString },
    ConstantStringInit { contents: string_view::of(c"region"), index: RootIndex::KregionString },
    ConstantStringInit { contents: string_view::of(c"relatedYear"), index: RootIndex::KrelatedYearString },
    ConstantStringInit { contents: string_view::of(c"roundingPriority"), index: RootIndex::KroundingPriorityString },
    ConstantStringInit { contents: string_view::of(c"rtl"), index: RootIndex::KrtlString },
    ConstantStringInit { contents: string_view::of(c"scientific"), index: RootIndex::KscientificString },
    ConstantStringInit { contents: string_view::of(c"secondsDisplay"), index: RootIndex::KsecondsDisplayString },
    ConstantStringInit { contents: string_view::of(c"segment"), index: RootIndex::KsegmentString },
    ConstantStringInit { contents: string_view::of(c"Segment Iterator"), index: RootIndex::SegmentIterator_string },
    ConstantStringInit { contents: string_view::of(c"Segments"), index: RootIndex::Segments_string },
    ConstantStringInit { contents: string_view::of(c"sensitivity"), index: RootIndex::KsensitivityString },
    ConstantStringInit { contents: string_view::of(c"sep"), index: RootIndex::KsepString },
    ConstantStringInit { contents: string_view::of(c"shared"), index: RootIndex::KsharedString },
    ConstantStringInit { contents: string_view::of(c"signDisplay"), index: RootIndex::KsignDisplayString },
    ConstantStringInit { contents: string_view::of(c"standard"), index: RootIndex::KstandardString },
    ConstantStringInit { contents: string_view::of(c"startRange"), index: RootIndex::KstartRangeString },
    ConstantStringInit { contents: string_view::of(c"strict"), index: RootIndex::KstrictString },
    ConstantStringInit { contents: string_view::of(c"stripIfInteger"), index: RootIndex::KstripIfIntegerString },
    ConstantStringInit { contents: string_view::of(c"style"), index: RootIndex::KstyleString },
    ConstantStringInit { contents: string_view::of(c"term"), index: RootIndex::KtermString },
    ConstantStringInit { contents: string_view::of(c"textInfo"), index: RootIndex::KtextInfoString },
    ConstantStringInit { contents: string_view::of(c"timeStyle"), index: RootIndex::KtimeStyleString },
    ConstantStringInit { contents: string_view::of(c"timeZones"), index: RootIndex::KtimeZonesString },
    ConstantStringInit {
        contents: string_view::of(c"trailingZeroDisplay"),
        index: RootIndex::KtrailingZeroDisplayString,
    },
    ConstantStringInit { contents: string_view::of(c"trunc"), index: RootIndex::KtruncString },
    ConstantStringInit { contents: string_view::of(c"2-digit"), index: RootIndex::KtwoDigitString },
    ConstantStringInit { contents: string_view::of(c"type"), index: RootIndex::KtypeString },
    ConstantStringInit { contents: string_view::of(c"unknown"), index: RootIndex::KunknownString },
    ConstantStringInit { contents: string_view::of(c"upper"), index: RootIndex::KupperString },
    ConstantStringInit { contents: string_view::of(c"usage"), index: RootIndex::KusageString },
    ConstantStringInit { contents: string_view::of(c"useGrouping"), index: RootIndex::KuseGroupingString },
    ConstantStringInit { contents: string_view::of(c"unitDisplay"), index: RootIndex::KunitDisplayString },
    ConstantStringInit { contents: string_view::of(c"variants"), index: RootIndex::KvariantsString },
    ConstantStringInit { contents: string_view::of(c"weekday"), index: RootIndex::KweekdayString },
    ConstantStringInit { contents: string_view::of(c"weekend"), index: RootIndex::KweekendString },
    ConstantStringInit { contents: string_view::of(c"weeksDisplay"), index: RootIndex::KweeksDisplayString },
    ConstantStringInit { contents: string_view::of(c"weekInfo"), index: RootIndex::KweekInfoString },
    ConstantStringInit { contents: string_view::of(c"yearName"), index: RootIndex::KyearNameString },
    ConstantStringInit { contents: string_view::of(c"yearsDisplay"), index: RootIndex::KyearsDisplayString },
    ConstantStringInit {
        contents: string_view { __data: b"\0\0".as_ptr() as *const i8, __size: 1, _of: std::marker::PhantomData },
        index: RootIndex::KasciiNulString,
    },
    ConstantStringInit { contents: string_view::of(c"\x01"), index: RootIndex::KasciiSohString },
    ConstantStringInit { contents: string_view::of(c"\x02"), index: RootIndex::KasciiStxString },
    ConstantStringInit { contents: string_view::of(c"\x03"), index: RootIndex::KasciiEtxString },
    ConstantStringInit { contents: string_view::of(c"\x04"), index: RootIndex::KasciiEotString },
    ConstantStringInit { contents: string_view::of(c"\x05"), index: RootIndex::KasciiEnqString },
    ConstantStringInit { contents: string_view::of(c"\x06"), index: RootIndex::KasciiAckString },
    ConstantStringInit { contents: string_view::of(c"\x07"), index: RootIndex::KasciiBelString },
    ConstantStringInit { contents: string_view::of(c"\x08"), index: RootIndex::KasciiBsString },
    ConstantStringInit { contents: string_view::of(c"\t"), index: RootIndex::KasciiHtString },
    ConstantStringInit { contents: string_view::of(c"\n"), index: RootIndex::KasciiLfString },
    ConstantStringInit { contents: string_view::of(c"\x0b"), index: RootIndex::KasciiVtString },
    ConstantStringInit { contents: string_view::of(c"\x0c"), index: RootIndex::KasciiFfString },
    ConstantStringInit { contents: string_view::of(c"\r"), index: RootIndex::KasciiCrString },
    ConstantStringInit { contents: string_view::of(c"\x0e"), index: RootIndex::KasciiSoString },
    ConstantStringInit { contents: string_view::of(c"\x0f"), index: RootIndex::KasciiSiString },
    ConstantStringInit { contents: string_view::of(c"\x10"), index: RootIndex::KasciiDleString },
    ConstantStringInit { contents: string_view::of(c"\x11"), index: RootIndex::KasciiDc1String },
    ConstantStringInit { contents: string_view::of(c"\x12"), index: RootIndex::KasciiDc2String },
    ConstantStringInit { contents: string_view::of(c"\x13"), index: RootIndex::KasciiDc3String },
    ConstantStringInit { contents: string_view::of(c"\x14"), index: RootIndex::KasciiDc4String },
    ConstantStringInit { contents: string_view::of(c"\x15"), index: RootIndex::KasciiNakString },
    ConstantStringInit { contents: string_view::of(c"\x16"), index: RootIndex::KasciiSynString },
    ConstantStringInit { contents: string_view::of(c"\x17"), index: RootIndex::KasciiEtbString },
    ConstantStringInit { contents: string_view::of(c"\x18"), index: RootIndex::KasciiCanString },
    ConstantStringInit { contents: string_view::of(c"\x19"), index: RootIndex::KasciiEmString },
    ConstantStringInit { contents: string_view::of(c"\x1a"), index: RootIndex::KasciiSubString },
    ConstantStringInit { contents: string_view::of(c"\x1b"), index: RootIndex::KasciiEscString },
    ConstantStringInit { contents: string_view::of(c"\x1c"), index: RootIndex::KasciiFsString },
    ConstantStringInit { contents: string_view::of(c"\x1d"), index: RootIndex::KasciiGsString },
    ConstantStringInit { contents: string_view::of(c"\x1e"), index: RootIndex::KasciiRsString },
    ConstantStringInit { contents: string_view::of(c"\x1f"), index: RootIndex::KasciiUsString },
    ConstantStringInit { contents: string_view::of(c" "), index: RootIndex::KspaceString },
    ConstantStringInit { contents: string_view::of(c"!"), index: RootIndex::KexclamationMarkString },
    ConstantStringInit { contents: string_view::of(c"\""), index: RootIndex::KdoubleQuotesString },
    ConstantStringInit { contents: string_view::of(c"#"), index: RootIndex::KhashString },
    ConstantStringInit { contents: string_view::of(c"$"), index: RootIndex::KdollarString },
    ConstantStringInit { contents: string_view::of(c"%"), index: RootIndex::KpercentSignString_ },
    ConstantStringInit { contents: string_view::of(c"&"), index: RootIndex::KampersandString },
    ConstantStringInit { contents: string_view::of(c"'"), index: RootIndex::KsingleQuoteString },
    ConstantStringInit { contents: string_view::of(c"("), index: RootIndex::KopenParenthesisString },
    ConstantStringInit { contents: string_view::of(c")"), index: RootIndex::KcloseParenthesisString },
    ConstantStringInit { contents: string_view::of(c"*"), index: RootIndex::KasteriskString },
    ConstantStringInit { contents: string_view::of(c"+"), index: RootIndex::KplusString },
    ConstantStringInit { contents: string_view::of(c","), index: RootIndex::KcommaString },
    ConstantStringInit { contents: string_view::of(c"-"), index: RootIndex::KminusString },
    ConstantStringInit { contents: string_view::of(c"."), index: RootIndex::KdotString },
    ConstantStringInit { contents: string_view::of(c"/"), index: RootIndex::KslashString },
    ConstantStringInit { contents: string_view::of(c"0"), index: RootIndex::KzeroString },
    ConstantStringInit { contents: string_view::of(c"1"), index: RootIndex::KoneString },
    ConstantStringInit { contents: string_view::of(c"2"), index: RootIndex::KtwoString },
    ConstantStringInit { contents: string_view::of(c"3"), index: RootIndex::KthreeString },
    ConstantStringInit { contents: string_view::of(c"4"), index: RootIndex::KfourString },
    ConstantStringInit { contents: string_view::of(c"5"), index: RootIndex::KfiveString },
    ConstantStringInit { contents: string_view::of(c"6"), index: RootIndex::KsixString },
    ConstantStringInit { contents: string_view::of(c"7"), index: RootIndex::KsevenString },
    ConstantStringInit { contents: string_view::of(c"8"), index: RootIndex::KeightString },
    ConstantStringInit { contents: string_view::of(c"9"), index: RootIndex::KnineString },
    ConstantStringInit { contents: string_view::of(c":"), index: RootIndex::KcolonString },
    ConstantStringInit { contents: string_view::of(c";"), index: RootIndex::KsemicolonString },
    ConstantStringInit { contents: string_view::of(c"<"), index: RootIndex::KlessThanString },
    ConstantStringInit { contents: string_view::of(c"="), index: RootIndex::KequalsString },
    ConstantStringInit { contents: string_view::of(c">"), index: RootIndex::KgreaterThanString },
    ConstantStringInit { contents: string_view::of(c"?"), index: RootIndex::KquestionMarkString },
    ConstantStringInit { contents: string_view::of(c"@"), index: RootIndex::KatSignString },
    ConstantStringInit { contents: string_view::of(c"A"), index: RootIndex::A_string },
    ConstantStringInit { contents: string_view::of(c"B"), index: RootIndex::B_string },
    ConstantStringInit { contents: string_view::of(c"C"), index: RootIndex::C_string },
    ConstantStringInit { contents: string_view::of(c"D"), index: RootIndex::D_string },
    ConstantStringInit { contents: string_view::of(c"E"), index: RootIndex::E_string },
    ConstantStringInit { contents: string_view::of(c"F"), index: RootIndex::F_string },
    ConstantStringInit { contents: string_view::of(c"G"), index: RootIndex::G_string },
    ConstantStringInit { contents: string_view::of(c"H"), index: RootIndex::H_string },
    ConstantStringInit { contents: string_view::of(c"I"), index: RootIndex::I_string },
    ConstantStringInit { contents: string_view::of(c"J"), index: RootIndex::J_string },
    ConstantStringInit { contents: string_view::of(c"K"), index: RootIndex::K_string },
    ConstantStringInit { contents: string_view::of(c"L"), index: RootIndex::L_string },
    ConstantStringInit { contents: string_view::of(c"M"), index: RootIndex::M_string },
    ConstantStringInit { contents: string_view::of(c"N"), index: RootIndex::N_string },
    ConstantStringInit { contents: string_view::of(c"O"), index: RootIndex::O_string },
    ConstantStringInit { contents: string_view::of(c"P"), index: RootIndex::P_string },
    ConstantStringInit { contents: string_view::of(c"Q"), index: RootIndex::Q_string },
    ConstantStringInit { contents: string_view::of(c"R"), index: RootIndex::R_string },
    ConstantStringInit { contents: string_view::of(c"S"), index: RootIndex::S_string },
    ConstantStringInit { contents: string_view::of(c"T"), index: RootIndex::T_string },
    ConstantStringInit { contents: string_view::of(c"U"), index: RootIndex::U_string },
    ConstantStringInit { contents: string_view::of(c"V"), index: RootIndex::V_string },
    ConstantStringInit { contents: string_view::of(c"W"), index: RootIndex::W_string },
    ConstantStringInit { contents: string_view::of(c"X"), index: RootIndex::X_string },
    ConstantStringInit { contents: string_view::of(c"Y"), index: RootIndex::Y_string },
    ConstantStringInit { contents: string_view::of(c"Z"), index: RootIndex::Z_string },
    ConstantStringInit { contents: string_view::of(c"["), index: RootIndex::KopenBracketString },
    ConstantStringInit { contents: string_view::of(c"\\"), index: RootIndex::KbackslashString },
    ConstantStringInit { contents: string_view::of(c"]"), index: RootIndex::KcloseBracketString },
    ConstantStringInit { contents: string_view::of(c"^"), index: RootIndex::KcaretString },
    ConstantStringInit { contents: string_view::of(c"_"), index: RootIndex::KunderscoreString },
    ConstantStringInit { contents: string_view::of(c"`"), index: RootIndex::KbacktickString },
    ConstantStringInit { contents: string_view::of(c"a"), index: RootIndex::KaString },
    ConstantStringInit { contents: string_view::of(c"b"), index: RootIndex::KbString },
    ConstantStringInit { contents: string_view::of(c"c"), index: RootIndex::KcString },
    ConstantStringInit { contents: string_view::of(c"d"), index: RootIndex::KdString },
    ConstantStringInit { contents: string_view::of(c"e"), index: RootIndex::KeString },
    ConstantStringInit { contents: string_view::of(c"f"), index: RootIndex::KfString },
    ConstantStringInit { contents: string_view::of(c"g"), index: RootIndex::KgString },
    ConstantStringInit { contents: string_view::of(c"h"), index: RootIndex::KhString },
    ConstantStringInit { contents: string_view::of(c"i"), index: RootIndex::KiString },
    ConstantStringInit { contents: string_view::of(c"j"), index: RootIndex::KjString },
    ConstantStringInit { contents: string_view::of(c"k"), index: RootIndex::KkString },
    ConstantStringInit { contents: string_view::of(c"l"), index: RootIndex::KlString },
    ConstantStringInit { contents: string_view::of(c"m"), index: RootIndex::KmString },
    ConstantStringInit { contents: string_view::of(c"n"), index: RootIndex::KnString },
    ConstantStringInit { contents: string_view::of(c"o"), index: RootIndex::KoString },
    ConstantStringInit { contents: string_view::of(c"p"), index: RootIndex::KpString },
    ConstantStringInit { contents: string_view::of(c"q"), index: RootIndex::KqString },
    ConstantStringInit { contents: string_view::of(c"r"), index: RootIndex::KrString },
    ConstantStringInit { contents: string_view::of(c"s"), index: RootIndex::KsString },
    ConstantStringInit { contents: string_view::of(c"t"), index: RootIndex::KtString },
    ConstantStringInit { contents: string_view::of(c"u"), index: RootIndex::KuString },
    ConstantStringInit { contents: string_view::of(c"v"), index: RootIndex::KvString },
    ConstantStringInit { contents: string_view::of(c"w"), index: RootIndex::KwString },
    ConstantStringInit { contents: string_view::of(c"x"), index: RootIndex::KxString },
    ConstantStringInit { contents: string_view::of(c"y"), index: RootIndex::KyString },
    ConstantStringInit { contents: string_view::of(c"z"), index: RootIndex::KzString },
    ConstantStringInit { contents: string_view::of(c"{"), index: RootIndex::KopenBraceString },
    ConstantStringInit { contents: string_view::of(c"|"), index: RootIndex::KpipeString },
    ConstantStringInit { contents: string_view::of(c"}"), index: RootIndex::KcloseBraceString },
    ConstantStringInit { contents: string_view::of(c"~"), index: RootIndex::KtildeString },
    ConstantStringInit { contents: string_view::of(c"\x7f"), index: RootIndex::KasciiDelString },
    ConstantStringInit { contents: string_view::of(c"\x80"), index: RootIndex::Klatin1_80String },
    ConstantStringInit { contents: string_view::of(c"\x81"), index: RootIndex::Klatin1_81String },
    ConstantStringInit { contents: string_view::of(c"\x82"), index: RootIndex::Klatin1_82String },
    ConstantStringInit { contents: string_view::of(c"\x83"), index: RootIndex::Klatin1_83String },
    ConstantStringInit { contents: string_view::of(c"\x84"), index: RootIndex::Klatin1_84String },
    ConstantStringInit { contents: string_view::of(c"\x85"), index: RootIndex::Klatin1_85String },
    ConstantStringInit { contents: string_view::of(c"\x86"), index: RootIndex::Klatin1_86String },
    ConstantStringInit { contents: string_view::of(c"\x87"), index: RootIndex::Klatin1_87String },
    ConstantStringInit { contents: string_view::of(c"\x88"), index: RootIndex::Klatin1_88String },
    ConstantStringInit { contents: string_view::of(c"\x89"), index: RootIndex::Klatin1_89String },
    ConstantStringInit { contents: string_view::of(c"\x8a"), index: RootIndex::Klatin1_8aString },
    ConstantStringInit { contents: string_view::of(c"\x8b"), index: RootIndex::Klatin1_8bString },
    ConstantStringInit { contents: string_view::of(c"\x8c"), index: RootIndex::Klatin1_8cString },
    ConstantStringInit { contents: string_view::of(c"\x8d"), index: RootIndex::Klatin1_8dString },
    ConstantStringInit { contents: string_view::of(c"\x8e"), index: RootIndex::Klatin1_8eString },
    ConstantStringInit { contents: string_view::of(c"\x8f"), index: RootIndex::Klatin1_8fString },
    ConstantStringInit { contents: string_view::of(c"\x90"), index: RootIndex::Klatin1_90String },
    ConstantStringInit { contents: string_view::of(c"\x91"), index: RootIndex::Klatin1_91String },
    ConstantStringInit { contents: string_view::of(c"\x92"), index: RootIndex::Klatin1_92String },
    ConstantStringInit { contents: string_view::of(c"\x93"), index: RootIndex::Klatin1_93String },
    ConstantStringInit { contents: string_view::of(c"\x94"), index: RootIndex::Klatin1_94String },
    ConstantStringInit { contents: string_view::of(c"\x95"), index: RootIndex::Klatin1_95String },
    ConstantStringInit { contents: string_view::of(c"\x96"), index: RootIndex::Klatin1_96String },
    ConstantStringInit { contents: string_view::of(c"\x97"), index: RootIndex::Klatin1_97String },
    ConstantStringInit { contents: string_view::of(c"\x98"), index: RootIndex::Klatin1_98String },
    ConstantStringInit { contents: string_view::of(c"\x99"), index: RootIndex::Klatin1_99String },
    ConstantStringInit { contents: string_view::of(c"\x9a"), index: RootIndex::Klatin1_9aString },
    ConstantStringInit { contents: string_view::of(c"\x9b"), index: RootIndex::Klatin1_9bString },
    ConstantStringInit { contents: string_view::of(c"\x9c"), index: RootIndex::Klatin1_9cString },
    ConstantStringInit { contents: string_view::of(c"\x9d"), index: RootIndex::Klatin1_9dString },
    ConstantStringInit { contents: string_view::of(c"\x9e"), index: RootIndex::Klatin1_9eString },
    ConstantStringInit { contents: string_view::of(c"\x9f"), index: RootIndex::Klatin1_9fString },
    ConstantStringInit { contents: string_view::of(c"\xa0"), index: RootIndex::Klatin1A0String },
    ConstantStringInit { contents: string_view::of(c"\xa1"), index: RootIndex::Klatin1A1String },
    ConstantStringInit { contents: string_view::of(c"\xa2"), index: RootIndex::Klatin1A2String },
    ConstantStringInit { contents: string_view::of(c"\xa3"), index: RootIndex::Klatin1A3String },
    ConstantStringInit { contents: string_view::of(c"\xa4"), index: RootIndex::Klatin1A4String },
    ConstantStringInit { contents: string_view::of(c"\xa5"), index: RootIndex::Klatin1A5String },
    ConstantStringInit { contents: string_view::of(c"\xa6"), index: RootIndex::Klatin1A6String },
    ConstantStringInit { contents: string_view::of(c"\xa7"), index: RootIndex::Klatin1A7String },
    ConstantStringInit { contents: string_view::of(c"\xa8"), index: RootIndex::Klatin1A8String },
    ConstantStringInit { contents: string_view::of(c"\xa9"), index: RootIndex::Klatin1A9String },
    ConstantStringInit { contents: string_view::of(c"\xaa"), index: RootIndex::Klatin1AaString },
    ConstantStringInit { contents: string_view::of(c"\xab"), index: RootIndex::Klatin1AbString },
    ConstantStringInit { contents: string_view::of(c"\xac"), index: RootIndex::Klatin1AcString },
    ConstantStringInit { contents: string_view::of(c"\xad"), index: RootIndex::Klatin1AdString },
    ConstantStringInit { contents: string_view::of(c"\xae"), index: RootIndex::Klatin1AeString },
    ConstantStringInit { contents: string_view::of(c"\xaf"), index: RootIndex::Klatin1AfString },
    ConstantStringInit { contents: string_view::of(c"\xb0"), index: RootIndex::Klatin1B0String },
    ConstantStringInit { contents: string_view::of(c"\xb1"), index: RootIndex::Klatin1B1String },
    ConstantStringInit { contents: string_view::of(c"\xb2"), index: RootIndex::Klatin1B2String },
    ConstantStringInit { contents: string_view::of(c"\xb3"), index: RootIndex::Klatin1B3String },
    ConstantStringInit { contents: string_view::of(c"\xb4"), index: RootIndex::Klatin1B4String },
    ConstantStringInit { contents: string_view::of(c"\xb5"), index: RootIndex::Klatin1B5String },
    ConstantStringInit { contents: string_view::of(c"\xb6"), index: RootIndex::Klatin1B6String },
    ConstantStringInit { contents: string_view::of(c"\xb7"), index: RootIndex::Klatin1B7String },
    ConstantStringInit { contents: string_view::of(c"\xb8"), index: RootIndex::Klatin1B8String },
    ConstantStringInit { contents: string_view::of(c"\xb9"), index: RootIndex::Klatin1B9String },
    ConstantStringInit { contents: string_view::of(c"\xba"), index: RootIndex::Klatin1BaString },
    ConstantStringInit { contents: string_view::of(c"\xbb"), index: RootIndex::Klatin1BbString },
    ConstantStringInit { contents: string_view::of(c"\xbc"), index: RootIndex::Klatin1BcString },
    ConstantStringInit { contents: string_view::of(c"\xbd"), index: RootIndex::Klatin1BdString },
    ConstantStringInit { contents: string_view::of(c"\xbe"), index: RootIndex::Klatin1BeString },
    ConstantStringInit { contents: string_view::of(c"\xbf"), index: RootIndex::Klatin1BfString },
    ConstantStringInit { contents: string_view::of(c"\xc0"), index: RootIndex::Klatin1C0String },
    ConstantStringInit { contents: string_view::of(c"\xc1"), index: RootIndex::Klatin1C1String },
    ConstantStringInit { contents: string_view::of(c"\xc2"), index: RootIndex::Klatin1C2String },
    ConstantStringInit { contents: string_view::of(c"\xc3"), index: RootIndex::Klatin1C3String },
    ConstantStringInit { contents: string_view::of(c"\xc4"), index: RootIndex::Klatin1C4String },
    ConstantStringInit { contents: string_view::of(c"\xc5"), index: RootIndex::Klatin1C5String },
    ConstantStringInit { contents: string_view::of(c"\xc6"), index: RootIndex::Klatin1C6String },
    ConstantStringInit { contents: string_view::of(c"\xc7"), index: RootIndex::Klatin1C7String },
    ConstantStringInit { contents: string_view::of(c"\xc8"), index: RootIndex::Klatin1C8String },
    ConstantStringInit { contents: string_view::of(c"\xc9"), index: RootIndex::Klatin1C9String },
    ConstantStringInit { contents: string_view::of(c"\xca"), index: RootIndex::Klatin1CaString },
    ConstantStringInit { contents: string_view::of(c"\xcb"), index: RootIndex::Klatin1CbString },
    ConstantStringInit { contents: string_view::of(c"\xcc"), index: RootIndex::Klatin1CcString },
    ConstantStringInit { contents: string_view::of(c"\xcd"), index: RootIndex::Klatin1CdString },
    ConstantStringInit { contents: string_view::of(c"\xce"), index: RootIndex::Klatin1CeString },
    ConstantStringInit { contents: string_view::of(c"\xcf"), index: RootIndex::Klatin1CfString },
    ConstantStringInit { contents: string_view::of(c"\xd0"), index: RootIndex::Klatin1D0String },
    ConstantStringInit { contents: string_view::of(c"\xd1"), index: RootIndex::Klatin1D1String },
    ConstantStringInit { contents: string_view::of(c"\xd2"), index: RootIndex::Klatin1D2String },
    ConstantStringInit { contents: string_view::of(c"\xd3"), index: RootIndex::Klatin1D3String },
    ConstantStringInit { contents: string_view::of(c"\xd4"), index: RootIndex::Klatin1D4String },
    ConstantStringInit { contents: string_view::of(c"\xd5"), index: RootIndex::Klatin1D5String },
    ConstantStringInit { contents: string_view::of(c"\xd6"), index: RootIndex::Klatin1D6String },
    ConstantStringInit { contents: string_view::of(c"\xd7"), index: RootIndex::Klatin1D7String },
    ConstantStringInit { contents: string_view::of(c"\xd8"), index: RootIndex::Klatin1D8String },
    ConstantStringInit { contents: string_view::of(c"\xd9"), index: RootIndex::Klatin1D9String },
    ConstantStringInit { contents: string_view::of(c"\xda"), index: RootIndex::Klatin1DaString },
    ConstantStringInit { contents: string_view::of(c"\xdb"), index: RootIndex::Klatin1DbString },
    ConstantStringInit { contents: string_view::of(c"\xdc"), index: RootIndex::Klatin1DcString },
    ConstantStringInit { contents: string_view::of(c"\xdd"), index: RootIndex::Klatin1DdString },
    ConstantStringInit { contents: string_view::of(c"\xde"), index: RootIndex::Klatin1DeString },
    ConstantStringInit { contents: string_view::of(c"\xdf"), index: RootIndex::Klatin1DfString },
    ConstantStringInit { contents: string_view::of(c"\xe0"), index: RootIndex::Klatin1E0String },
    ConstantStringInit { contents: string_view::of(c"\xe1"), index: RootIndex::Klatin1E1String },
    ConstantStringInit { contents: string_view::of(c"\xe2"), index: RootIndex::Klatin1E2String },
    ConstantStringInit { contents: string_view::of(c"\xe3"), index: RootIndex::Klatin1E3String },
    ConstantStringInit { contents: string_view::of(c"\xe4"), index: RootIndex::Klatin1E4String },
    ConstantStringInit { contents: string_view::of(c"\xe5"), index: RootIndex::Klatin1E5String },
    ConstantStringInit { contents: string_view::of(c"\xe6"), index: RootIndex::Klatin1E6String },
    ConstantStringInit { contents: string_view::of(c"\xe7"), index: RootIndex::Klatin1E7String },
    ConstantStringInit { contents: string_view::of(c"\xe8"), index: RootIndex::Klatin1E8String },
    ConstantStringInit { contents: string_view::of(c"\xe9"), index: RootIndex::Klatin1E9String },
    ConstantStringInit { contents: string_view::of(c"\xea"), index: RootIndex::Klatin1EaString },
    ConstantStringInit { contents: string_view::of(c"\xeb"), index: RootIndex::Klatin1EbString },
    ConstantStringInit { contents: string_view::of(c"\xec"), index: RootIndex::Klatin1EcString },
    ConstantStringInit { contents: string_view::of(c"\xed"), index: RootIndex::Klatin1EdString },
    ConstantStringInit { contents: string_view::of(c"\xee"), index: RootIndex::Klatin1EeString },
    ConstantStringInit { contents: string_view::of(c"\xef"), index: RootIndex::Klatin1EfString },
    ConstantStringInit { contents: string_view::of(c"\xf0"), index: RootIndex::Klatin1F0String },
    ConstantStringInit { contents: string_view::of(c"\xf1"), index: RootIndex::Klatin1F1String },
    ConstantStringInit { contents: string_view::of(c"\xf2"), index: RootIndex::Klatin1F2String },
    ConstantStringInit { contents: string_view::of(c"\xf3"), index: RootIndex::Klatin1F3String },
    ConstantStringInit { contents: string_view::of(c"\xf4"), index: RootIndex::Klatin1F4String },
    ConstantStringInit { contents: string_view::of(c"\xf5"), index: RootIndex::Klatin1F5String },
    ConstantStringInit { contents: string_view::of(c"\xf6"), index: RootIndex::Klatin1F6String },
    ConstantStringInit { contents: string_view::of(c"\xf7"), index: RootIndex::Klatin1F7String },
    ConstantStringInit { contents: string_view::of(c"\xf8"), index: RootIndex::Klatin1F8String },
    ConstantStringInit { contents: string_view::of(c"\xf9"), index: RootIndex::Klatin1F9String },
    ConstantStringInit { contents: string_view::of(c"\xfa"), index: RootIndex::Klatin1FaString },
    ConstantStringInit { contents: string_view::of(c"\xfb"), index: RootIndex::Klatin1FbString },
    ConstantStringInit { contents: string_view::of(c"\xfc"), index: RootIndex::Klatin1FcString },
    ConstantStringInit { contents: string_view::of(c"\xfd"), index: RootIndex::Klatin1FdString },
    ConstantStringInit { contents: string_view::of(c"\xfe"), index: RootIndex::Klatin1FeString },
    ConstantStringInit { contents: string_view::of(c"\xff"), index: RootIndex::Klatin1FfString },
    ConstantStringInit { contents: string_view::of(c"add"), index: RootIndex::KaddString },
    ConstantStringInit { contents: string_view::of(c"AggregateError"), index: RootIndex::AggregateError_string },
    ConstantStringInit { contents: string_view::of(c"alphabet"), index: RootIndex::KalphabetString },
    ConstantStringInit { contents: string_view::of(c"always"), index: RootIndex::KalwaysString },
    ConstantStringInit { contents: string_view::of(c"anonymous"), index: RootIndex::KanonymousString },
    ConstantStringInit { contents: string_view::of(c"apply"), index: RootIndex::KapplyString },
    ConstantStringInit { contents: string_view::of(c"Arguments"), index: RootIndex::Arguments_string },
    ConstantStringInit { contents: string_view::of(c"arguments"), index: RootIndex::KargumentsString },
    ConstantStringInit { contents: string_view::of(c"[object Arguments]"), index: RootIndex::KargumentsToString },
    ConstantStringInit { contents: string_view::of(c"Array"), index: RootIndex::Array_string },
    ConstantStringInit { contents: string_view::of(c"[object Array]"), index: RootIndex::KarrayToString },
    ConstantStringInit { contents: string_view::of(c"ArrayBuffer"), index: RootIndex::ArrayBuffer_string },
    ConstantStringInit { contents: string_view::of(c"Array Iterator"), index: RootIndex::ArrayIterator_string },
    ConstantStringInit { contents: string_view::of(c"as"), index: RootIndex::KasString },
    ConstantStringInit { contents: string_view::of(c"assert"), index: RootIndex::KassertString },
    ConstantStringInit { contents: string_view::of(c"async"), index: RootIndex::KasyncString },
    ConstantStringInit { contents: string_view::of(c"auto"), index: RootIndex::KautoString },
    ConstantStringInit { contents: string_view::of(c"BigInt64Array"), index: RootIndex::BigInt64Array_string },
    ConstantStringInit { contents: string_view::of(c"BigInt"), index: RootIndex::BigInt_string },
    ConstantStringInit { contents: string_view::of(c"bigint"), index: RootIndex::KbigintString },
    ConstantStringInit { contents: string_view::of(c"BigUint64Array"), index: RootIndex::BigUint64Array_string },
    ConstantStringInit { contents: string_view::of(c"bind"), index: RootIndex::KbindString },
    ConstantStringInit { contents: string_view::of(c"blank"), index: RootIndex::KblankString },
    ConstantStringInit { contents: string_view::of(c"Boolean"), index: RootIndex::Boolean_string },
    ConstantStringInit { contents: string_view::of(c"boolean"), index: RootIndex::KbooleanString },
    ConstantStringInit { contents: string_view::of(c"[object Boolean]"), index: RootIndex::KbooleanToString },
    ConstantStringInit { contents: string_view::of(c"bound "), index: RootIndex::KboundString },
    ConstantStringInit { contents: string_view::of(c"buffer"), index: RootIndex::KbufferString },
    ConstantStringInit { contents: string_view::of(c"byteLength"), index: RootIndex::KbyteLengthString },
    ConstantStringInit { contents: string_view::of(c"byteOffset"), index: RootIndex::KbyteOffsetString },
    ConstantStringInit { contents: string_view::of(c"calendar"), index: RootIndex::KcalendarString },
    ConstantStringInit { contents: string_view::of(c"calendarId"), index: RootIndex::KcalendarIdString },
    ConstantStringInit { contents: string_view::of(c"calendarName"), index: RootIndex::KcalendarNameString },
    ConstantStringInit { contents: string_view::of(c"callee"), index: RootIndex::KcalleeString },
    ConstantStringInit { contents: string_view::of(c"caller"), index: RootIndex::KcallerString },
    ConstantStringInit { contents: string_view::of(c"cause"), index: RootIndex::KcauseString },
    ConstantStringInit { contents: string_view::of(c"character"), index: RootIndex::KcharacterString },
    ConstantStringInit { contents: string_view::of(c"code"), index: RootIndex::KcodeString },
    ConstantStringInit { contents: string_view::of(c"column"), index: RootIndex::KcolumnString },
    ConstantStringInit { contents: string_view::of(c"CompileError"), index: RootIndex::CompileError_string },
    ConstantStringInit { contents: string_view::of(c"<computed>"), index: RootIndex::KcomputedString },
    ConstantStringInit { contents: string_view::of(c"conjunction"), index: RootIndex::KconjunctionString },
    ConstantStringInit { contents: string_view::of(c"console"), index: RootIndex::KconsoleString },
    ConstantStringInit { contents: string_view::of(c"constrain"), index: RootIndex::KconstrainString },
    ConstantStringInit { contents: string_view::of(c"construct"), index: RootIndex::KconstructString },
    ConstantStringInit { contents: string_view::of(c"current"), index: RootIndex::KcurrentString },
    ConstantStringInit { contents: string_view::of(c"Date"), index: RootIndex::Date_string },
    ConstantStringInit { contents: string_view::of(c"[object Date]"), index: RootIndex::KdateToString },
    ConstantStringInit { contents: string_view::of(c"dateAdd"), index: RootIndex::KdateAddString },
    ConstantStringInit { contents: string_view::of(c"dateFromFields"), index: RootIndex::KdateFromFieldsString },
    ConstantStringInit { contents: string_view::of(c"dateUntil"), index: RootIndex::KdateUntilString },
    ConstantStringInit { contents: string_view::of(c"day"), index: RootIndex::KdayString },
    ConstantStringInit { contents: string_view::of(c"dayOfWeek"), index: RootIndex::KdayOfWeekString },
    ConstantStringInit { contents: string_view::of(c"dayOfYear"), index: RootIndex::KdayOfYearString },
    ConstantStringInit { contents: string_view::of(c"days"), index: RootIndex::KdaysString },
    ConstantStringInit { contents: string_view::of(c"daysInMonth"), index: RootIndex::KdaysInMonthString },
    ConstantStringInit { contents: string_view::of(c"daysInWeek"), index: RootIndex::KdaysInWeekString },
    ConstantStringInit { contents: string_view::of(c"daysInYear"), index: RootIndex::KdaysInYearString },
    ConstantStringInit { contents: string_view::of(c"default"), index: RootIndex::KdefaultString },
    ConstantStringInit { contents: string_view::of(c"defer"), index: RootIndex::KdeferString },
    ConstantStringInit { contents: string_view::of(c"Deferred Module"), index: RootIndex::Deferred_Module_string },
    ConstantStringInit { contents: string_view::of(c"defineProperty"), index: RootIndex::KdefinePropertyString },
    ConstantStringInit { contents: string_view::of(c"deleteProperty"), index: RootIndex::KdeletePropertyString },
    ConstantStringInit { contents: string_view::of(c"detached"), index: RootIndex::KdetachedString },
    ConstantStringInit { contents: string_view::of(c"direction"), index: RootIndex::KdirectionString },
    ConstantStringInit { contents: string_view::of(c"disambiguation"), index: RootIndex::KdisambiguationString },
    ConstantStringInit { contents: string_view::of(c"disjunction"), index: RootIndex::KdisjunctionString },
    ConstantStringInit { contents: string_view::of(c"disposed"), index: RootIndex::KdisposedString },
    ConstantStringInit { contents: string_view::of(c"done"), index: RootIndex::KdoneString },
    ConstantStringInit { contents: string_view::of(c".brand"), index: RootIndex::KdotBrandString },
    ConstantStringInit { contents: string_view::of(c".catch"), index: RootIndex::KdotCatchString },
    ConstantStringInit { contents: string_view::of(c".default"), index: RootIndex::KdotDefaultString },
    ConstantStringInit { contents: string_view::of(c".for"), index: RootIndex::KdotForString },
    ConstantStringInit { contents: string_view::of(c".generator_object"), index: RootIndex::KdotGeneratorObjectString },
    ConstantStringInit { contents: string_view::of(c".home_object"), index: RootIndex::KdotHomeObjectString },
    ConstantStringInit { contents: string_view::of(c".new.target"), index: RootIndex::KdotNewTargetString },
    ConstantStringInit { contents: string_view::of(c".repl_result"), index: RootIndex::KdotReplResultString },
    ConstantStringInit { contents: string_view::of(c".result"), index: RootIndex::KdotResultString },
    ConstantStringInit {
        contents: string_view::of(c".static_home_object"),
        index: RootIndex::KdotStaticHomeObjectString,
    },
    ConstantStringInit { contents: string_view::of(c".switch_tag"), index: RootIndex::KdotSwitchTagString },
    ConstantStringInit { contents: string_view::of(c".this_function"), index: RootIndex::KdotThisFunctionString },
    ConstantStringInit { contents: string_view::of(c"dotAll"), index: RootIndex::KdotAllString },
    ConstantStringInit { contents: string_view::of(c"element"), index: RootIndex::KelementString },
    ConstantStringInit { contents: string_view::of(c"epochMilliseconds"), index: RootIndex::KepochMillisecondsString },
    ConstantStringInit { contents: string_view::of(c"epochNanoseconds"), index: RootIndex::KepochNanosecondsString },
    ConstantStringInit { contents: string_view::of(c"era"), index: RootIndex::KeraString },
    ConstantStringInit { contents: string_view::of(c"eraYear"), index: RootIndex::KeraYearString },
    ConstantStringInit { contents: string_view::of(c"Error"), index: RootIndex::Error_string },
    ConstantStringInit { contents: string_view::of(c"error"), index: RootIndex::KerrorString },
    ConstantStringInit { contents: string_view::of(c"[object Error]"), index: RootIndex::KerrorToString },
    ConstantStringInit { contents: string_view::of(c"errors"), index: RootIndex::KerrorsString },
    ConstantStringInit { contents: string_view::of(c"eval"), index: RootIndex::KevalString },
    ConstantStringInit { contents: string_view::of(c"EvalError"), index: RootIndex::EvalError_string },
    ConstantStringInit { contents: string_view::of(c"exception"), index: RootIndex::KexceptionString },
    ConstantStringInit { contents: string_view::of(c"exec"), index: RootIndex::KexecString },
    ConstantStringInit { contents: string_view::of(c"false"), index: RootIndex::KfalseString },
    ConstantStringInit { contents: string_view::of(c"fields"), index: RootIndex::KfieldsString },
    ConstantStringInit {
        contents: string_view::of(c"FinalizationRegistry"),
        index: RootIndex::FinalizationRegistry_string,
    },
    ConstantStringInit { contents: string_view::of(c"flags"), index: RootIndex::KflagsString },
    ConstantStringInit { contents: string_view::of(c"Float16Array"), index: RootIndex::Float16Array_string },
    ConstantStringInit { contents: string_view::of(c"Float32Array"), index: RootIndex::Float32Array_string },
    ConstantStringInit { contents: string_view::of(c"Float64Array"), index: RootIndex::Float64Array_string },
    ConstantStringInit {
        contents: string_view::of(c"fractionalSecondDigits"),
        index: RootIndex::KfractionalSecondDigitsString,
    },
    ConstantStringInit { contents: string_view::of(c"from"), index: RootIndex::KfromString },
    ConstantStringInit {
        contents: string_view::of(c"function () { [native code] }"),
        index: RootIndex::KfunctionNativeCodeString,
    },
    ConstantStringInit {
        contents: string_view::of(c"Function.prototype.apply"),
        index: RootIndex::Function_prototype_apply_string,
    },
    ConstantStringInit {
        contents: string_view::of(c"Function.prototype.call"),
        index: RootIndex::Function_prototype_call_string,
    },
    ConstantStringInit { contents: string_view::of(c"Function"), index: RootIndex::Function_string },
    ConstantStringInit { contents: string_view::of(c"function"), index: RootIndex::KfunctionString },
    ConstantStringInit { contents: string_view::of(c"[object Function]"), index: RootIndex::KfunctionToString },
    ConstantStringInit { contents: string_view::of(c"Generator"), index: RootIndex::Generator_string },
    ConstantStringInit { contents: string_view::of(c"get "), index: RootIndex::KgetSpaceString },
    ConstantStringInit { contents: string_view::of(c"get"), index: RootIndex::KgetString },
    ConstantStringInit {
        contents: string_view::of(c"getOffsetNanosecondsFor"),
        index: RootIndex::KgetOffsetNanosecondsForString,
    },
    ConstantStringInit {
        contents: string_view::of(c"getOwnPropertyDescriptor"),
        index: RootIndex::KgetOwnPropertyDescriptorString,
    },
    ConstantStringInit {
        contents: string_view::of(c"getPossibleInstantsFor"),
        index: RootIndex::KgetPossibleInstantsForString,
    },
    ConstantStringInit { contents: string_view::of(c"getPrototypeOf"), index: RootIndex::KgetPrototypeOfString },
    ConstantStringInit {
        contents: string_view::of(c"getTimeZoneTransition"),
        index: RootIndex::KgetTimeZoneTransitionString,
    },
    ConstantStringInit { contents: string_view::of(c"global"), index: RootIndex::KglobalString },
    ConstantStringInit { contents: string_view::of(c"globalThis"), index: RootIndex::KglobalThisString },
    ConstantStringInit { contents: string_view::of(c"groups"), index: RootIndex::KgroupsString },
    ConstantStringInit { contents: string_view::of(c"growable"), index: RootIndex::KgrowableString },
    ConstantStringInit { contents: string_view::of(c"has"), index: RootIndex::KhasString },
    ConstantStringInit { contents: string_view::of(c"hasIndices"), index: RootIndex::KhasIndicesString },
    ConstantStringInit { contents: string_view::of(c"hour"), index: RootIndex::KhourString },
    ConstantStringInit { contents: string_view::of(c"hours"), index: RootIndex::KhoursString },
    ConstantStringInit { contents: string_view::of(c"hoursInDay"), index: RootIndex::KhoursInDayString },
    ConstantStringInit { contents: string_view::of(c"id"), index: RootIndex::KidString },
    ConstantStringInit { contents: string_view::of(c"ignoreCase"), index: RootIndex::KignoreCaseString },
    ConstantStringInit { contents: string_view::of(c"illegal access"), index: RootIndex::KillegalAccessString },
    ConstantStringInit { contents: string_view::of(c"illegal argument"), index: RootIndex::KillegalArgumentString },
    ConstantStringInit { contents: string_view::of(c"immutable"), index: RootIndex::KimmutableString },
    ConstantStringInit { contents: string_view::of(c"index"), index: RootIndex::KindexString },
    ConstantStringInit { contents: string_view::of(c"indices"), index: RootIndex::KindicesString },
    ConstantStringInit { contents: string_view::of(c"Infinity"), index: RootIndex::Infinity_string },
    ConstantStringInit { contents: string_view::of(c"infinity"), index: RootIndex::KinfinityString },
    ConstantStringInit { contents: string_view::of(c"inLeapYear"), index: RootIndex::KinLeapYearString },
    ConstantStringInit { contents: string_view::of(c"input"), index: RootIndex::KinputString },
    ConstantStringInit {
        contents: string_view::of(c"<instance_members_initializer>"),
        index: RootIndex::KinstanceMembersInitializerString,
    },
    ConstantStringInit { contents: string_view::of(c"Int16Array"), index: RootIndex::Int16Array_string },
    ConstantStringInit { contents: string_view::of(c"Int32Array"), index: RootIndex::Int32Array_string },
    ConstantStringInit { contents: string_view::of(c"Int8Array"), index: RootIndex::Int8Array_string },
    ConstantStringInit { contents: string_view::of(c"isExtensible"), index: RootIndex::KisExtensibleString },
    ConstantStringInit { contents: string_view::of(c"iso8601"), index: RootIndex::Kiso8601String },
    ConstantStringInit { contents: string_view::of(c"isoDay"), index: RootIndex::KisoDayString },
    ConstantStringInit { contents: string_view::of(c"isoHour"), index: RootIndex::KisoHourString },
    ConstantStringInit { contents: string_view::of(c"isoMicrosecond"), index: RootIndex::KisoMicrosecondString },
    ConstantStringInit { contents: string_view::of(c"isoMillisecond"), index: RootIndex::KisoMillisecondString },
    ConstantStringInit { contents: string_view::of(c"isoMinute"), index: RootIndex::KisoMinuteString },
    ConstantStringInit { contents: string_view::of(c"isoMonth"), index: RootIndex::KisoMonthString },
    ConstantStringInit { contents: string_view::of(c"isoNanosecond"), index: RootIndex::KisoNanosecondString },
    ConstantStringInit { contents: string_view::of(c"isoSecond"), index: RootIndex::KisoSecondString },
    ConstantStringInit { contents: string_view::of(c"isoYear"), index: RootIndex::KisoYearString },
    ConstantStringInit { contents: string_view::of(c"Iterator"), index: RootIndex::Iterator_string },
    ConstantStringInit { contents: string_view::of(c"jsMemoryEstimate"), index: RootIndex::KjsMemoryEstimateString },
    ConstantStringInit { contents: string_view::of(c"jsMemoryRange"), index: RootIndex::KjsMemoryRangeString },
    ConstantStringInit { contents: string_view::of(c"keys"), index: RootIndex::KkeysString },
    ConstantStringInit { contents: string_view::of(c"largestUnit"), index: RootIndex::KlargestUnitString },
    ConstantStringInit { contents: string_view::of(c"lastChunkHandling"), index: RootIndex::KlastChunkHandlingString },
    ConstantStringInit { contents: string_view::of(c"lastIndex"), index: RootIndex::KlastIndexString },
    ConstantStringInit { contents: string_view::of(c"let"), index: RootIndex::KletString },
    ConstantStringInit { contents: string_view::of(c"line"), index: RootIndex::KlineString },
    ConstantStringInit { contents: string_view::of(c"linear"), index: RootIndex::KlinearString },
    ConstantStringInit { contents: string_view::of(c"LinkError"), index: RootIndex::LinkError_string },
    ConstantStringInit { contents: string_view::of(c"long"), index: RootIndex::KlongString },
    ConstantStringInit { contents: string_view::of(c"Map"), index: RootIndex::Map_string },
    ConstantStringInit { contents: string_view::of(c"Map Iterator"), index: RootIndex::MapIterator_string },
    ConstantStringInit { contents: string_view::of(c"maxByteLength"), index: RootIndex::KmaxByteLengthString },
    ConstantStringInit { contents: string_view::of(c"medium"), index: RootIndex::KmediumString },
    ConstantStringInit { contents: string_view::of(c"mergeFields"), index: RootIndex::KmergeFieldsString },
    ConstantStringInit { contents: string_view::of(c"message"), index: RootIndex::KmessageString },
    ConstantStringInit { contents: string_view::of(c"meta"), index: RootIndex::KmetaString },
    ConstantStringInit { contents: string_view::of(c"microsecond"), index: RootIndex::KmicrosecondString },
    ConstantStringInit { contents: string_view::of(c"microseconds"), index: RootIndex::KmicrosecondsString },
    ConstantStringInit { contents: string_view::of(c"millisecond"), index: RootIndex::KmillisecondString },
    ConstantStringInit { contents: string_view::of(c"milliseconds"), index: RootIndex::KmillisecondsString },
    ConstantStringInit { contents: string_view::of(c"-Infinity"), index: RootIndex::KminusInfinityString },
    ConstantStringInit { contents: string_view::of(c"minute"), index: RootIndex::KminuteString },
    ConstantStringInit { contents: string_view::of(c"minutes"), index: RootIndex::KminutesString },
    ConstantStringInit { contents: string_view::of(c"Module"), index: RootIndex::Module_string },
    ConstantStringInit { contents: string_view::of(c"month"), index: RootIndex::KmonthString },
    ConstantStringInit { contents: string_view::of(c"monthCode"), index: RootIndex::KmonthCodeString },
    ConstantStringInit {
        contents: string_view::of(c"monthDayFromFields"),
        index: RootIndex::KmonthDayFromFieldsString,
    },
    ConstantStringInit { contents: string_view::of(c"months"), index: RootIndex::KmonthsString },
    ConstantStringInit { contents: string_view::of(c"monthsInYear"), index: RootIndex::KmonthsInYearString },
    ConstantStringInit { contents: string_view::of(c"multiline"), index: RootIndex::KmultilineString },
    ConstantStringInit { contents: string_view::of(c"NaN"), index: RootIndex::NaN_string },
    ConstantStringInit { contents: string_view::of(c"nanosecond"), index: RootIndex::KnanosecondString },
    ConstantStringInit { contents: string_view::of(c"nanoseconds"), index: RootIndex::KnanosecondsString },
    ConstantStringInit { contents: string_view::of(c"narrow"), index: RootIndex::KnarrowString },
    ConstantStringInit { contents: string_view::of(c"native"), index: RootIndex::KnativeString },
    ConstantStringInit { contents: string_view::of(c"NFC"), index: RootIndex::NFC_string },
    ConstantStringInit { contents: string_view::of(c"NFD"), index: RootIndex::NFD_string },
    ConstantStringInit { contents: string_view::of(c"NFKC"), index: RootIndex::NFKC_string },
    ConstantStringInit { contents: string_view::of(c"NFKD"), index: RootIndex::NFKD_string },
    ConstantStringInit { contents: string_view::of(c"not-equal"), index: RootIndex::KnotEqualString },
    ConstantStringInit { contents: string_view::of(c"null"), index: RootIndex::KnullString },
    ConstantStringInit { contents: string_view::of(c"[object Null]"), index: RootIndex::KnullToString },
    ConstantStringInit { contents: string_view::of(c"Number"), index: RootIndex::Number_string },
    ConstantStringInit { contents: string_view::of(c"number"), index: RootIndex::KnumberString },
    ConstantStringInit { contents: string_view::of(c"[object Number]"), index: RootIndex::KnumberToString },
    ConstantStringInit { contents: string_view::of(c"Object.prototype"), index: RootIndex::Object_prototype_string },
    ConstantStringInit { contents: string_view::of(c"Object"), index: RootIndex::Object_string },
    ConstantStringInit { contents: string_view::of(c"object"), index: RootIndex::KobjectString },
    ConstantStringInit { contents: string_view::of(c"[object Object]"), index: RootIndex::KobjectToString },
    ConstantStringInit { contents: string_view::of(c"offset"), index: RootIndex::KoffsetString },
    ConstantStringInit { contents: string_view::of(c"offsetNanoseconds"), index: RootIndex::KoffsetNanosecondsString },
    ConstantStringInit { contents: string_view::of(c"ok"), index: RootIndex::KokString },
    ConstantStringInit { contents: string_view::of(c"other"), index: RootIndex::KotherString },
    ConstantStringInit { contents: string_view::of(c"overflow"), index: RootIndex::KoverflowString },
    ConstantStringInit { contents: string_view::of(c"ownKeys"), index: RootIndex::KownKeysString },
    ConstantStringInit { contents: string_view::of(c"percent"), index: RootIndex::KpercentString },
    ConstantStringInit { contents: string_view::of(c"plainDate"), index: RootIndex::KplainDateString },
    ConstantStringInit { contents: string_view::of(c"plainTime"), index: RootIndex::KplainTimeString },
    ConstantStringInit { contents: string_view::of(c"position"), index: RootIndex::KpositionString },
    ConstantStringInit { contents: string_view::of(c"preventExtensions"), index: RootIndex::KpreventExtensionsString },
    ConstantStringInit { contents: string_view::of(c"#constructor"), index: RootIndex::KprivateConstructorString },
    ConstantStringInit { contents: string_view::of(c"Promise"), index: RootIndex::Promise_string },
    ConstantStringInit { contents: string_view::of(c"promise"), index: RootIndex::KpromiseString },
    ConstantStringInit { contents: string_view::of(c"__proto__"), index: RootIndex::KprotoString },
    ConstantStringInit { contents: string_view::of(c"proxy"), index: RootIndex::KproxyString },
    ConstantStringInit { contents: string_view::of(c"Proxy"), index: RootIndex::Proxy_string },
    ConstantStringInit { contents: string_view::of(c"(?:)"), index: RootIndex::KqueryColonString },
    ConstantStringInit { contents: string_view::of(c"RangeError"), index: RootIndex::RangeError_string },
    ConstantStringInit { contents: string_view::of(c"rawJSON"), index: RootIndex::KrawJsonString },
    ConstantStringInit { contents: string_view::of(c"raw"), index: RootIndex::KrawString },
    ConstantStringInit { contents: string_view::of(c"read"), index: RootIndex::KreadString },
    ConstantStringInit { contents: string_view::of(c"ReferenceError"), index: RootIndex::ReferenceError_string },
    ConstantStringInit { contents: string_view::of(c"Reflect.get"), index: RootIndex::ReflectGet_string },
    ConstantStringInit { contents: string_view::of(c"Reflect.has"), index: RootIndex::ReflectHas_string },
    ConstantStringInit { contents: string_view::of(c"RegExp"), index: RootIndex::RegExp_string },
    ConstantStringInit { contents: string_view::of(c"[object RegExp]"), index: RootIndex::KregexpToString },
    ConstantStringInit { contents: string_view::of(c"reject"), index: RootIndex::KrejectString },
    ConstantStringInit { contents: string_view::of(c"relativeTo"), index: RootIndex::KrelativeToString },
    ConstantStringInit { contents: string_view::of(c"resizable"), index: RootIndex::KresizableString },
    ConstantStringInit {
        contents: string_view::of(c"ResizableArrayBuffer"),
        index: RootIndex::ResizableArrayBuffer_string,
    },
    ConstantStringInit { contents: string_view::of(c"return"), index: RootIndex::KreturnString },
    ConstantStringInit { contents: string_view::of(c"revoke"), index: RootIndex::KrevokeString },
    ConstantStringInit { contents: string_view::of(c"roundingIncrement"), index: RootIndex::KroundingIncrementString },
    ConstantStringInit { contents: string_view::of(c"roundingMode"), index: RootIndex::KroundingModeString },
    ConstantStringInit { contents: string_view::of(c"RuntimeError"), index: RootIndex::RuntimeError_string },
    ConstantStringInit { contents: string_view::of(c"Script"), index: RootIndex::Script_string },
    ConstantStringInit { contents: string_view::of(c"script"), index: RootIndex::KscriptString },
    ConstantStringInit { contents: string_view::of(c"second"), index: RootIndex::KsecondString },
    ConstantStringInit { contents: string_view::of(c"seconds"), index: RootIndex::KsecondsString },
    ConstantStringInit { contents: string_view::of(c"sentence"), index: RootIndex::KsentenceString },
    ConstantStringInit { contents: string_view::of(c"set "), index: RootIndex::KsetSpaceString },
    ConstantStringInit { contents: string_view::of(c"Set"), index: RootIndex::Set_string },
    ConstantStringInit { contents: string_view::of(c"set"), index: RootIndex::KsetString },
    ConstantStringInit { contents: string_view::of(c"Set Iterator"), index: RootIndex::SetIterator_string },
    ConstantStringInit { contents: string_view::of(c"setPrototypeOf"), index: RootIndex::KsetPrototypeOfString },
    ConstantStringInit { contents: string_view::of(c"ShadowRealm"), index: RootIndex::ShadowRealm_string },
    ConstantStringInit { contents: string_view::of(c"SharedArrayBuffer"), index: RootIndex::SharedArrayBuffer_string },
    ConstantStringInit { contents: string_view::of(c"short"), index: RootIndex::KshortString },
    ConstantStringInit { contents: string_view::of(c"sign"), index: RootIndex::KsignString },
    ConstantStringInit { contents: string_view::of(c"size"), index: RootIndex::KsizeString },
    ConstantStringInit { contents: string_view::of(c"smallestUnit"), index: RootIndex::KsmallestUnitString },
    ConstantStringInit { contents: string_view::of(c"source"), index: RootIndex::KsourceString },
    ConstantStringInit { contents: string_view::of(c"sourceText"), index: RootIndex::KsourceTextString },
    ConstantStringInit { contents: string_view::of(c"stack"), index: RootIndex::KstackString },
    ConstantStringInit { contents: string_view::of(c"stackTraceLimit"), index: RootIndex::KstackTraceLimitString },
    ConstantStringInit {
        contents: string_view::of(c"<static_initializer>"),
        index: RootIndex::KstaticInitializerString,
    },
    ConstantStringInit { contents: string_view::of(c"sticky"), index: RootIndex::KstickyString },
    ConstantStringInit { contents: string_view::of(c"String"), index: RootIndex::String_string },
    ConstantStringInit { contents: string_view::of(c"string"), index: RootIndex::KstringString },
    ConstantStringInit { contents: string_view::of(c"[object String]"), index: RootIndex::KstringToString },
    ConstantStringInit { contents: string_view::of(c"suppressed"), index: RootIndex::KsuppressedString },
    ConstantStringInit { contents: string_view::of(c"SuppressedError"), index: RootIndex::SuppressedError_string },
    ConstantStringInit { contents: string_view::of(c"SuspendError"), index: RootIndex::SuspendError_string },
    ConstantStringInit { contents: string_view::of(c"Symbol.iterator"), index: RootIndex::Symbol_iterator_string },
    ConstantStringInit { contents: string_view::of(c"Symbol.matchAll"), index: RootIndex::Symbol_match_all_string },
    ConstantStringInit { contents: string_view::of(c"Symbol.replace"), index: RootIndex::Symbol_replace_string },
    ConstantStringInit { contents: string_view::of(c"[Symbol.species]"), index: RootIndex::KsymbolSpeciesString },
    ConstantStringInit { contents: string_view::of(c"Symbol.species"), index: RootIndex::Symbol_species_string },
    ConstantStringInit { contents: string_view::of(c"Symbol.split"), index: RootIndex::Symbol_split_string },
    ConstantStringInit { contents: string_view::of(c"Symbol"), index: RootIndex::Symbol_string },
    ConstantStringInit { contents: string_view::of(c"symbol"), index: RootIndex::KsymbolString },
    ConstantStringInit { contents: string_view::of(c"SyntaxError"), index: RootIndex::SyntaxError_string },
    ConstantStringInit { contents: string_view::of(c"target"), index: RootIndex::KtargetString },
    ConstantStringInit { contents: string_view::of(c"this"), index: RootIndex::KthisString },
    ConstantStringInit { contents: string_view::of(c"throw"), index: RootIndex::KthrowString },
    ConstantStringInit { contents: string_view::of(c"timed-out"), index: RootIndex::KtimedOutString },
    ConstantStringInit { contents: string_view::of(c"timeZone"), index: RootIndex::KtimeZoneString },
    ConstantStringInit { contents: string_view::of(c"timeZoneId"), index: RootIndex::KtimeZoneIdString },
    ConstantStringInit { contents: string_view::of(c"timeZoneName"), index: RootIndex::KtimeZoneNameString },
    ConstantStringInit { contents: string_view::of(c"toJSON"), index: RootIndex::KtoJSONString },
    ConstantStringInit { contents: string_view::of(c"toString"), index: RootIndex::KtoStringString },
    ConstantStringInit { contents: string_view::of(c"total"), index: RootIndex::KtotalString },
    ConstantStringInit { contents: string_view::of(c"true"), index: RootIndex::KtrueString },
    ConstantStringInit {
        contents: string_view::of(c"get TypedArray.prototype.length"),
        index: RootIndex::TypedArrayLength_string,
    },
    ConstantStringInit { contents: string_view::of(c"TypeError"), index: RootIndex::TypeError_string },
    ConstantStringInit { contents: string_view::of(c"Uint16Array"), index: RootIndex::Uint16Array_string },
    ConstantStringInit { contents: string_view::of(c"Uint32Array"), index: RootIndex::Uint32Array_string },
    ConstantStringInit { contents: string_view::of(c"Uint8Array"), index: RootIndex::Uint8Array_string },
    ConstantStringInit { contents: string_view::of(c"Uint8ClampedArray"), index: RootIndex::Uint8ClampedArray_string },
    ConstantStringInit { contents: string_view::of(c"undefined"), index: RootIndex::KundefinedString },
    ConstantStringInit { contents: string_view::of(c"[object Undefined]"), index: RootIndex::KundefinedToString },
    ConstantStringInit { contents: string_view::of(c"unicode"), index: RootIndex::KunicodeString },
    ConstantStringInit { contents: string_view::of(c"unicodeSets"), index: RootIndex::KunicodeSetsString },
    ConstantStringInit { contents: string_view::of(c"unit"), index: RootIndex::KunitString },
    ConstantStringInit { contents: string_view::of(c"URIError"), index: RootIndex::URIError_string },
    ConstantStringInit { contents: string_view::of(c"UTC"), index: RootIndex::UTC_string },
    ConstantStringInit { contents: string_view::of(c"WeakMap"), index: RootIndex::WeakMap_string },
    ConstantStringInit { contents: string_view::of(c"WeakRef"), index: RootIndex::WeakRef_string },
    ConstantStringInit { contents: string_view::of(c"WeakSet"), index: RootIndex::WeakSet_string },
    ConstantStringInit {
        contents: string_view::of(c"WebAssembly.Exception"),
        index: RootIndex::WebAssemblyException_string,
    },
    ConstantStringInit { contents: string_view::of(c"WebAssembly.Module"), index: RootIndex::WebAssemblyModule_string },
    ConstantStringInit { contents: string_view::of(c"week"), index: RootIndex::KweekString },
    ConstantStringInit { contents: string_view::of(c"weekOfYear"), index: RootIndex::KweekOfYearString },
    ConstantStringInit { contents: string_view::of(c"weeks"), index: RootIndex::KweeksString },
    ConstantStringInit { contents: string_view::of(c"with"), index: RootIndex::KwithString },
    ConstantStringInit { contents: string_view::of(c"word"), index: RootIndex::KwordString },
    ConstantStringInit { contents: string_view::of(c"written"), index: RootIndex::KwrittenString },
    ConstantStringInit { contents: string_view::of(c"year"), index: RootIndex::KyearString },
    ConstantStringInit {
        contents: string_view::of(c"yearMonthFromFields"),
        index: RootIndex::KyearMonthFromFieldsString,
    },
    ConstantStringInit { contents: string_view::of(c"yearOfWeek"), index: RootIndex::KyearOfWeekString },
    ConstantStringInit { contents: string_view::of(c"years"), index: RootIndex::KyearsString },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTypeInit {
    pub type_: InstanceType,
    pub size: i32,
    pub index: RootIndex,
}

pub static STRING_TYPE_TABLE: rt::Const<initializer_list<StringTypeInit>> =
    rt::Const::new(initializer_list::<StringTypeInit>::of(STRING_TYPE_TABLE_VALUE.p()));

pub static STRING_TYPE_TABLE_VALUE: rt::Const<[StringTypeInit; 24]> = rt::Const::new([
    StringTypeInit {
        type_: instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::SharedSeqTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::SharedSeqOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SEQ_TWO_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::SeqTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SEQ_ONE_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::SeqOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::InternalizedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::InternalizedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE,
        size: size_of::<ExternalTwoByteString>() as i32,
        index: RootIndex::ExternalInternalizedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE,
        size: size_of::<ExternalOneByteString>() as i32,
        index: RootIndex::ExternalInternalizedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::UncachedExternalInternalizedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::UncachedExternalInternalizedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::UncachedExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::UncachedExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::SharedUncachedExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::SharedUncachedExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<ExternalTwoByteString>() as i32,
        index: RootIndex::SharedExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<ExternalOneByteString>() as i32,
        index: RootIndex::SharedExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<ExternalTwoByteString>() as i32,
        index: RootIndex::ExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<ExternalOneByteString>() as i32,
        index: RootIndex::ExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::CONS_TWO_BYTE_STRING_TYPE,
        size: size_of::<ConsString>() as i32,
        index: RootIndex::ConsTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::CONS_ONE_BYTE_STRING_TYPE,
        size: size_of::<ConsString>() as i32,
        index: RootIndex::ConsOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SLICED_TWO_BYTE_STRING_TYPE,
        size: size_of::<SlicedString>() as i32,
        index: RootIndex::SlicedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SLICED_ONE_BYTE_STRING_TYPE,
        size: size_of::<SlicedString>() as i32,
        index: RootIndex::SlicedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::THIN_TWO_BYTE_STRING_TYPE,
        size: size_of::<ThinString>() as i32,
        index: RootIndex::ThinTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::THIN_ONE_BYTE_STRING_TYPE,
        size: size_of::<ThinString>() as i32,
        index: RootIndex::ThinOneByteStringMap,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructInit {
    pub type_: InstanceType,
    pub size: i32,
    pub index: RootIndex,
}

#[inline]
pub unsafe fn is_important_struct(type_: InstanceType) -> bool {
    type_ == instance_types::ENUM_CACHE_TYPE || type_ == instance_types::CALL_SITE_INFO_TYPE
}

pub static STRUCT_TABLE: rt::Const<initializer_list<StructInit>> =
    rt::Const::new(initializer_list::<StructInit>::of(STRUCT_TABLE_VALUE.p()));

pub static STRUCT_TABLE_VALUE: rt::Const<[StructInit; 49]> = rt::Const::new([
    StructInit {
        type_: instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE,
        size: size_of::<PromiseFulfillReactionJobTask>() as i32,
        index: RootIndex::PromiseFulfillReactionJobTaskMap,
    },
    StructInit {
        type_: instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE,
        size: size_of::<PromiseRejectReactionJobTask>() as i32,
        index: RootIndex::PromiseRejectReactionJobTaskMap,
    },
    StructInit {
        type_: instance_types::ASYNC_RESUME_TASK_TYPE,
        size: size_of::<AsyncResumeTask>() as i32,
        index: RootIndex::AsyncResumeTaskMap,
    },
    StructInit {
        type_: instance_types::CALLABLE_TASK_TYPE,
        size: size_of::<CallableTask>() as i32,
        index: RootIndex::CallableTaskMap,
    },
    StructInit {
        type_: instance_types::CALLBACK_TASK_TYPE,
        size: size_of::<CallbackTask>() as i32,
        index: RootIndex::CallbackTaskMap,
    },
    StructInit {
        type_: instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE,
        size: size_of::<PromiseResolveThenableJobTask>() as i32,
        index: RootIndex::PromiseResolveThenableJobTaskMap,
    },
    StructInit {
        type_: instance_types::ACCESS_CHECK_INFO_TYPE,
        size: size_of::<AccessCheckInfo>() as i32,
        index: RootIndex::AccessCheckInfoMap,
    },
    StructInit {
        type_: instance_types::ACCESSOR_PAIR_TYPE,
        size: size_of::<AccessorPair>() as i32,
        index: RootIndex::AccessorPairMap,
    },
    StructInit {
        type_: instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE,
        size: size_of::<AliasedArgumentsEntry>() as i32,
        index: RootIndex::AliasedArgumentsEntryMap,
    },
    StructInit {
        type_: instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE,
        size: size_of::<ArrayBoilerplateDescription>() as i32,
        index: RootIndex::ArrayBoilerplateDescriptionMap,
    },
    StructInit {
        type_: instance_types::ASYNC_GENERATOR_REQUEST_TYPE,
        size: size_of::<AsyncGeneratorRequest>() as i32,
        index: RootIndex::AsyncGeneratorRequestMap,
    },
    StructInit {
        type_: instance_types::BREAK_POINT_TYPE,
        size: size_of::<BreakPoint>() as i32,
        index: RootIndex::BreakPointMap,
    },
    StructInit {
        type_: instance_types::BREAK_POINT_INFO_TYPE,
        size: size_of::<BreakPointInfo>() as i32,
        index: RootIndex::BreakPointInfoMap,
    },
    StructInit {
        type_: instance_types::BYTECODE_WRAPPER_TYPE,
        size: size_of::<BytecodeWrapper>() as i32,
        index: RootIndex::BytecodeWrapperMap,
    },
    StructInit {
        type_: instance_types::CALL_SITE_INFO_TYPE,
        size: size_of::<CallSiteInfo>() as i32,
        index: RootIndex::CallSiteInfoMap,
    },
    StructInit {
        type_: instance_types::CLASS_BOILERPLATE_TYPE,
        size: size_of::<ClassBoilerplate>() as i32,
        index: RootIndex::ClassBoilerplateMap,
    },
    StructInit {
        type_: instance_types::CLASS_POSITIONS_TYPE,
        size: size_of::<ClassPositions>() as i32,
        index: RootIndex::ClassPositionsMap,
    },
    StructInit {
        type_: instance_types::CODE_WRAPPER_TYPE,
        size: size_of::<CodeWrapper>() as i32,
        index: RootIndex::CodeWrapperMap,
    },
    StructInit {
        type_: instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE,
        size: size_of::<DebugScriptScopeInfo>() as i32,
        index: RootIndex::DebugScriptScopeInfoMap,
    },
    StructInit {
        type_: instance_types::ENUM_CACHE_TYPE,
        size: size_of::<EnumCache>() as i32,
        index: RootIndex::EnumCacheMap,
    },
    StructInit {
        type_: instance_types::ERROR_STACK_DATA_TYPE,
        size: size_of::<ErrorStackData>() as i32,
        index: RootIndex::ErrorStackDataMap,
    },
    StructInit {
        type_: instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE,
        size: size_of::<ForInEnumeratorHolder>() as i32,
        index: RootIndex::ForInEnumeratorHolderMap,
    },
    StructInit {
        type_: instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE,
        size: size_of::<FunctionTemplateRareData>() as i32,
        index: RootIndex::FunctionTemplateRareDataMap,
    },
    StructInit {
        type_: instance_types::MODULE_REQUEST_TYPE,
        size: size_of::<ModuleRequest>() as i32,
        index: RootIndex::ModuleRequestMap,
    },
    StructInit {
        type_: instance_types::PROMISE_CAPABILITY_TYPE,
        size: size_of::<PromiseCapability>() as i32,
        index: RootIndex::PromiseCapabilityMap,
    },
    StructInit {
        type_: instance_types::PROMISE_REACTION_TYPE,
        size: size_of::<PromiseReaction>() as i32,
        index: RootIndex::PromiseReactionMap,
    },
    StructInit {
        type_: instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE,
        size: size_of::<PropertyDescriptorObject>() as i32,
        index: RootIndex::PropertyDescriptorObjectMap,
    },
    StructInit {
        type_: instance_types::PROTOTYPE_INFO_TYPE,
        size: size_of::<PrototypeInfo>() as i32,
        index: RootIndex::PrototypeInfoMap,
    },
    StructInit {
        type_: instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE,
        size: size_of::<PrototypeSharedClosureInfo>() as i32,
        index: RootIndex::PrototypeSharedClosureInfoMap,
    },
    StructInit {
        type_: instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE,
        size: size_of::<RegExpBoilerplateDescription>() as i32,
        index: RootIndex::RegExpBoilerplateDescriptionMap,
    },
    StructInit {
        type_: instance_types::REG_EXP_DATA_WRAPPER_TYPE,
        size: size_of::<RegExpDataWrapper>() as i32,
        index: RootIndex::RegExpDataWrapperMap,
    },
    StructInit { type_: instance_types::SCRIPT_TYPE, size: size_of::<Script>() as i32, index: RootIndex::ScriptMap },
    StructInit {
        type_: instance_types::SCRIPT_OR_MODULE_TYPE,
        size: size_of::<ScriptOrModule>() as i32,
        index: RootIndex::ScriptOrModuleMap,
    },
    StructInit {
        type_: instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE,
        size: size_of::<SourceTextModuleInfoEntry>() as i32,
        index: RootIndex::SourceTextModuleInfoEntryMap,
    },
    StructInit {
        type_: instance_types::STACK_FRAME_INFO_TYPE,
        size: size_of::<StackFrameInfo>() as i32,
        index: RootIndex::StackFrameInfoMap,
    },
    StructInit {
        type_: instance_types::STACK_TRACE_INFO_TYPE,
        size: size_of::<StackTraceInfo>() as i32,
        index: RootIndex::StackTraceInfoMap,
    },
    StructInit {
        type_: instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE,
        size: size_of::<TemplateObjectDescription>() as i32,
        index: RootIndex::TemplateObjectDescriptionMap,
    },
    StructInit { type_: instance_types::TUPLE2_TYPE, size: size_of::<Tuple2>() as i32, index: RootIndex::Tuple2Map },
    StructInit {
        type_: instance_types::WASM_EXCEPTION_TAG_TYPE,
        size: size_of::<WasmExceptionTag>() as i32,
        index: RootIndex::WasmExceptionTagMap,
    },
    StructInit {
        type_: instance_types::ALLOCATION_SITE_TYPE,
        size: size_of::<AllocationSite>() as i32,
        index: RootIndex::AllocationSiteMap,
    },
    StructInit {
        type_: instance_types::LOAD_HANDLER_TYPE,
        size: (offset_of!(DataHandler, flexible_array_member_data) as i32 as usize
            + 1 * size_of::<TaggedMember<MaybeObject>>()) as i32,
        index: RootIndex::LoadHandler1Map,
    },
    StructInit {
        type_: instance_types::LOAD_HANDLER_TYPE,
        size: (offset_of!(DataHandler, flexible_array_member_data) as i32 as usize
            + 2 * size_of::<TaggedMember<MaybeObject>>()) as i32,
        index: RootIndex::LoadHandler2Map,
    },
    StructInit {
        type_: instance_types::LOAD_HANDLER_TYPE,
        size: (offset_of!(DataHandler, flexible_array_member_data) as i32 as usize
            + 3 * size_of::<TaggedMember<MaybeObject>>()) as i32,
        index: RootIndex::LoadHandler3Map,
    },
    StructInit {
        type_: instance_types::LOAD_HANDLER_TYPE,
        size: (offset_of!(DataHandler, flexible_array_member_data) as i32 as usize
            + 4 * size_of::<TaggedMember<MaybeObject>>()) as i32,
        index: RootIndex::LoadHandler4Map,
    },
    StructInit {
        type_: instance_types::LOAD_HANDLER_TYPE,
        size: (offset_of!(DataHandler, flexible_array_member_data) as i32 as usize
            + 5 * size_of::<TaggedMember<MaybeObject>>()) as i32,
        index: RootIndex::LoadHandler5Map,
    },
    StructInit {
        type_: instance_types::STORE_HANDLER_TYPE,
        size: (offset_of!(DataHandler, flexible_array_member_data) as i32 as usize
            + 0 * size_of::<TaggedMember<MaybeObject>>()) as i32,
        index: RootIndex::StoreHandler0Map,
    },
    StructInit {
        type_: instance_types::STORE_HANDLER_TYPE,
        size: (offset_of!(DataHandler, flexible_array_member_data) as i32 as usize
            + 1 * size_of::<TaggedMember<MaybeObject>>()) as i32,
        index: RootIndex::StoreHandler1Map,
    },
    StructInit {
        type_: instance_types::STORE_HANDLER_TYPE,
        size: (offset_of!(DataHandler, flexible_array_member_data) as i32 as usize
            + 2 * size_of::<TaggedMember<MaybeObject>>()) as i32,
        index: RootIndex::StoreHandler2Map,
    },
    StructInit {
        type_: instance_types::STORE_HANDLER_TYPE,
        size: (offset_of!(DataHandler, flexible_array_member_data) as i32 as usize
            + 3 * size_of::<TaggedMember<MaybeObject>>()) as i32,
        index: RootIndex::StoreHandler3Map,
    },
]);

pub static WRITE_STATIC_ROOTS: rt::Global<Option<unsafe fn(*mut Isolate)>> = rt::Global::new(None);

impl SetupIsolateDelegate {
    pub unsafe fn setup_heap_internal(isolate: *mut Isolate) -> bool {
        let heap = Isolate::heap_mut(isolate);
        if !ReadOnlyHeap::roots_init_complete(Isolate::read_only_heap(isolate)) {
            if !Heap::create_read_only_heap_objects(heap) {
                return false;
            }
            if (*WRITE_STATIC_ROOTS.p()).is_some() {
                rt::known(*WRITE_STATIC_ROOTS.p())(isolate);
            }
            Isolate::verify_static_roots(isolate);
            ReadOnlyHeap::on_create_roots_complete(Isolate::read_only_heap(isolate), isolate);
        }
        ReadOnlySpace::size(Heap::read_only_space(heap));
        let res = Heap::create_mutable_heap_objects(heap);
        res
    }
}

impl Heap {
    /// Bootstraps the object heap with the core set of objects required to run.
    /// Returns whether it succeeded.
    pub unsafe fn create_read_only_heap_objects(this: *mut Self) -> bool {
        // Create initial maps and important objects.
        if !Self::create_early_read_only_maps_and_objects(this) {
            return false;
        }
        if !Self::create_important_read_only_objects(this) {
            return false;
        }
        // The read only heap is sorted such that often used objects are allocated
        // early for their compressed address to fit into 12bit arm immediates.
        if !Self::create_late_read_only_non_js_receiver_maps(this) {
            return false;
        }
        if !Self::create_read_only_objects(this) {
            return false;
        }
        // Order is important. JSReceiver maps must come after all non-JSReceiver maps
        // in RO space with a sufficiently large gap in address. Currently there are
        // no JSReceiver instances in RO space.
        //
        // See InstanceTypeChecker::kNonJsReceiverMapLimit.
        if !Self::create_late_read_only_js_receiver_maps(this) {
            return false;
        }
        Self::create_read_only_api_objects(this);
        true
    }

    pub unsafe fn create_mutable_heap_objects(this: *mut Self) -> bool {
        let roots = ReadOnlyRoots::from_heap(this);
        // Ensure that all young generation pages are iterable. It must be after heap
        // setup, so that the maps have been created.
        if !Self::new_space(this).is_null() {
            NewSpace::make_iterable(Self::new_space(this));
        }
        Self::create_mutable_api_objects(this);
        // Create initial objects
        Self::create_initial_mutable_objects(this);
        Self::create_internal_accessor_info_objects(this);
        let _cmp = cmp_eq_impl(INITIAL_GC_EPOCH, (*this).gc_count);
        rt::check!(_cmp, v8_fatal, c"kInitialGCEpoch == gc_count_");
        Self::set_native_contexts_list(this, TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base));
        Self::set_dirty_js_finalization_registries_list(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        Self::set_dirty_js_finalization_registries_list_tail(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        true
    }

    // ===========================================================================
    // Allocation methods. =======================================================
    // ===========================================================================

    /// Allocates a JS Map in the heap.
    /// Allocates contextless map in read-only or map (old) space.
    pub unsafe fn allocate_map(
        this: *mut Self,
        allocation_type: AllocationType,
        instance_type: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
    ) -> AllocationResult {
        const { assert!(instance_types::LAST_JS_OBJECT_TYPE as i32 == instance_types::LAST_TYPE as i32) };
        let mut result = TaggedHeapObject::new();
        let allocation = Self::allocate_raw(
            this,
            Map::SIZE,
            allocation_type,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !allocation.to::<TaggedHeapObject, HeapObject>(&raw mut result) {
            return allocation;
        }
        let roots = ReadOnlyRoots::from_heap(this);
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.meta_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let map = Factory::initialize_map(
            Isolate::factory(Self::isolate(this)),
            cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(result),
            instance_type,
            instance_size,
            elements_kind,
            inobject_properties,
            roots,
            /* during_bootstrap= */ true,
        );
        AllocationResult::from_object(map.base)
    }
}

pub unsafe fn initialize_partial_map(
    isolate: *mut Isolate,
    map: Tagged<Map>,
    meta_map: Tagged<Map>,
    instance_type: InstanceType,
    instance_size: i32,
) {
    HeapObject::set_map_after_allocation::<Isolate>(
        map.arrow() as *mut HeapObject,
        isolate,
        meta_map,
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    Map::set_instance_type(map.arrow(), instance_type);
    Map::set_instance_size(map.arrow(), instance_size);
    Map::set_visitor_id(map.arrow(), Map::get_visitor_id(map));
    Map::set_inobject_properties_start_or_constructor_function_index(map.arrow(), 0);
    Map::set_prototype_validity_cell(
        map.arrow(),
        TaggedUnion::<Union<Smi, Cell>, TaggedObject>::from_tagged_smi(Map::NO_VALIDITY_CELL_SENTINEL),
        RELAXED_STORE,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    Map::set_in_object_unused_property_fields(map.arrow(), 0);
    Map::set_bit_field(map.arrow(), MapBits1::new(0));
    Map::set_bit_field2(map.arrow(), MapBits2::from_u8(0));
    let bit_field3 = (<BitField<i32, 0, 10>>::encode::<{ <BitField<i32, 0, 10>>::MAX }, { BIT_FIELD_SHIFT_0 }>(
        INVALID_ENUM_CACHE_SENTINEL,
    ) | <BitField<bool, 22, 1>>::encode::<{ BIT_FIELD_SHIFT_22 }>(true)
        | <BitField<i32, 29, 3>>::encode::<{ <BitField<i32, 29, 3>>::MAX }, { BIT_FIELD_SHIFT_29 }>(
            Map::NO_SLACK_TRACKING,
        )) as i32;
    Map::set_bit_field3(map.arrow(), MapBits3::from_u32(bit_field3 as u32));
    Map::set_elements_kind(map.arrow(), ElementsKind::TERMINAL_FAST_ELEMENTS_KIND);
}

impl Heap {
    /// Allocates a partial map for bootstrapping.
    pub unsafe fn allocate_partial_map(
        this: *mut Self,
        instance_type: InstanceType,
        instance_size: i32,
    ) -> AllocationResult {
        let mut result = TaggedObject::new();
        let allocation = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !allocation.to::<TaggedObject, Object>(&raw mut result) {
            return allocation;
        }
        // Cast<Map> cannot be used due to uninitialized map field.
        let map = unchecked_cast::<Tagged<Map>>(result);
        initialize_partial_map(
            Self::isolate(this),
            map,
            unchecked_cast::<Tagged<Map>>(Isolate::root(Self::isolate(this), RootIndex::MetaMap)),
            instance_type,
            instance_size,
        );
        AllocationResult::from_object(map.base)
    }

    pub unsafe fn finalize_partial_map(this: *mut Self, map: Tagged<Map>) {
        let roots = ReadOnlyRoots::from_heap(this);
        Map::set_dependent_code(
            map.arrow(),
            DependentCode::empty_dependent_code(&raw const roots),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_raw_transitions(map.arrow(), TaggedUnion::<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(Smi::zero()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Map::set_instance_descriptors_i32(
            map.arrow(),
            <Tagged<DescriptorArray>>::from_tagged_read_only(roots.empty_descriptor_array()),
            0,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Map::init_prototype_and_constructor_or_back_pointer_during_bootstrap(map.arrow(), roots);
    }

    /// Allocates a heap object based on the map.
    pub unsafe fn allocate(
        this: *mut Self,
        map: DirectHandle<Map>,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        let size = Map::instance_size(map.arrow().arrow().arrow());
        let mut result = TaggedHeapObject::new();
        let allocation = Self::allocate_raw(
            this,
            size,
            allocation_type,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !allocation.to::<TaggedHeapObject, HeapObject>(&raw mut result) {
            return allocation;
        }
        // New space objects are allocated white.
        let write_barrier_mode: WriteBarrierMode = if matches!(allocation_type, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Self::isolate(this),
            map.deref(),
            write_barrier_mode,
        );
        AllocationResult::from_object(result)
    }

    pub unsafe fn create_early_read_only_maps_and_objects(this: *mut Self) -> bool {
        // Setup maps and objects which are used often, or used in
        // create_important_read_only_objects.
        let roots = ReadOnlyRoots::from_heap(this);
        // First create the following, in the following order:
        //   - Undefined value
        //   - Null value
        //   - Empty string
        //   - False value
        //   - True value
        //   - /String maps
        //     \...
        //   - Symbol map
        //   - Meta-map
        //   - Undefined map
        //   - Null map
        //   - Boolean map
        //
        // This is so that:
        //   1. The falsy values are the first in the space, allowing ToBoolean false
        //      checks to be a single less-than.
        //   2. The true value is immediately after the falsy values, so that we can
        //      use a single compare's condition flags to check both falsy and true.
        //   3. The string maps are all together, and are the first maps, allowing
        //      them to be checked with a single less-than if we know we have a map.
        //   4. The symbol map is with the string maps, for similarly fast Name
        //      checks.

        let mut obj = TaggedHeapObject::new();
        // We're a bit loose with raw pointers here for readability -- this is all
        // guaranteed to be safe anyway since the allocations can't cause a GC, so
        // disable gcmole in this range.
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<Undefined>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let undefined_value = unchecked_cast_heap_object::<Tagged<Undefined>>(obj);
        Self::set_undefined_value(this, undefined_value);
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<Null>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let null_value = unchecked_cast_heap_object::<Tagged<Null>>(obj);
        Self::set_null_value(this, null_value);
        let alloc_ = Self::allocate_raw(
            this,
            SeqOneByteString::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let empty_string = unchecked_cast_heap_object::<Tagged<InternalizedString>>(obj);
        Self::set_empty_string(this, empty_string);
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<False>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let false_value = unchecked_cast_heap_object::<Tagged<False>>(obj);
        Self::set_false_value(this, false_value);
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<True>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let true_value = unchecked_cast_heap_object::<Tagged<True>>(obj);
        Self::set_true_value(this, true_value);
        for entry in rt::each((*STRING_TYPE_TABLE.p()).begin(), (*STRING_TYPE_TABLE.p()).end()) {
            let alloc_ = Self::allocate_raw(
                this,
                Map::SIZE,
                AllocationType::ReadOnly,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
            );
            if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
                return false;
            }
            let mut map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
            *RootsTable::index_mut(Self::roots_table(this), (*entry).index) = map.base.base.ptr();
        }
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let symbol_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_symbol_map(this, symbol_map);
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let meta_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_meta_map(this, meta_map);
        // Keep HeapNumber and Oddball maps together for cheap number_or_oddball
        // checks.
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let undefined_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_undefined_map(this, undefined_map);
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let null_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_null_map(this, null_map);
        // Keep HeapNumber and Boolean maps together for cheap NumberOrBoolean
        // checks.
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let boolean_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_boolean_map(this, boolean_map);
        // Keep HeapNumber and BigInt maps together for cheaper numerics checks.
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let heap_number_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_heap_number_map(this, heap_number_map);
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let bigint_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_bigint_map(this, bigint_map);
        // Keep FreeSpace and filler maps together for cheap
        // `is_free_space_or_filler()`.
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let free_space_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_free_space_map(this, free_space_map);
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let one_pointer_filler_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_one_pointer_filler_map(this, one_pointer_filler_map);
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let two_pointer_filler_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_two_pointer_filler_map(this, two_pointer_filler_map);
        // Then, initialise the initial maps.
        initialize_partial_map(
            Self::isolate(this),
            meta_map,
            meta_map,
            instance_types::MAP_TYPE,
            VARIABLE_SIZE_SENTINEL,
        );
        initialize_partial_map(
            Self::isolate(this),
            undefined_map,
            meta_map,
            instance_types::ODDBALL_TYPE,
            size_of::<Undefined>() as i32,
        );
        initialize_partial_map(
            Self::isolate(this),
            null_map,
            meta_map,
            instance_types::ODDBALL_TYPE,
            size_of::<Null>() as i32,
        );
        initialize_partial_map(
            Self::isolate(this),
            boolean_map,
            meta_map,
            instance_types::ODDBALL_TYPE,
            size_of::<Boolean>() as i32,
        );
        Map::set_constructor_function_index(boolean_map.arrow(), ContextField::BOOLEAN_FUNCTION_INDEX as i32);
        initialize_partial_map(
            Self::isolate(this),
            heap_number_map,
            meta_map,
            instance_types::HEAP_NUMBER_TYPE,
            size_of::<HeapNumber>() as i32,
        );
        Map::set_constructor_function_index(heap_number_map.arrow(), ContextField::NUMBER_FUNCTION_INDEX as i32);
        initialize_partial_map(
            Self::isolate(this),
            bigint_map,
            meta_map,
            instance_types::BIGINT_TYPE,
            VARIABLE_SIZE_SENTINEL,
        );
        initialize_partial_map(
            Self::isolate(this),
            free_space_map,
            meta_map,
            instance_types::FREE_SPACE_TYPE,
            VARIABLE_SIZE_SENTINEL,
        );
        initialize_partial_map(
            Self::isolate(this),
            one_pointer_filler_map,
            meta_map,
            instance_types::FILLER_TYPE,
            TAGGED_SIZE,
        );
        initialize_partial_map(
            Self::isolate(this),
            two_pointer_filler_map,
            meta_map,
            instance_types::FILLER_TYPE,
            2 * TAGGED_SIZE,
        );
        for entry in rt::each((*STRING_TYPE_TABLE.p()).begin(), (*STRING_TYPE_TABLE.p()).end()) {
            let mut map = unchecked_cast::<Tagged<Map>>(roots.object_at((*entry).index));
            initialize_partial_map(Self::isolate(this), map, meta_map, (*entry).type_, (*entry).size);
            Map::set_constructor_function_index(map.arrow(), ContextField::STRING_FUNCTION_INDEX as i32);
            // Strings change maps in-place (e.g., when internalizing them). Thus they
            // are marked unstable to let the compilers not depend on them not
            // changing.
            Map::mark_unstable(map.arrow());
        }
        initialize_partial_map(
            Self::isolate(this),
            symbol_map,
            meta_map,
            instance_types::SYMBOL_TYPE,
            size_of::<Symbol>() as i32,
        );
        Map::set_constructor_function_index(symbol_map.arrow(), ContextField::SYMBOL_FUNCTION_INDEX as i32);
        // Finally, initialise the non-map objects using those maps.
        let witness = AllocationWitness::new(undefined_value.base, roots, AllocationType::ReadOnly);
        Undefined::construct(
            HeapObject::operator_new(size_of::<Undefined>(), &raw const witness) as *mut Undefined,
            &raw const witness,
        );
        let witness = AllocationWitness::new(null_value.base, roots, AllocationType::ReadOnly);
        Null::construct(
            HeapObject::operator_new(size_of::<Null>(), &raw const witness) as *mut Null,
            &raw const witness,
        );
        let witness = AllocationWitness::new(true_value.base, roots, AllocationType::ReadOnly);
        True::construct(
            HeapObject::operator_new(size_of::<True>(), &raw const witness) as *mut True,
            &raw const witness,
        );
        let witness = AllocationWitness::new(false_value.base, roots, AllocationType::ReadOnly);
        False::construct(
            HeapObject::operator_new(size_of::<False>(), &raw const witness) as *mut False,
            &raw const witness,
        );
        // The empty string is initialised with an empty hash despite being
        // internalized -- this will be calculated once the hashseed is available.
        // TODO(leszeks): Unify this initialisation with normal string
        // initialisation.
        HeapObject::set_map_after_allocation::<Isolate>(
            empty_string.arrow() as *mut HeapObject,
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.unchecked_internalized_one_byte_string_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        SeqOneByteString::clear_padding_destructively(
            cast::<Tagged<InternalizedString>, Tagged<SeqOneByteString>, SeqOneByteString, InternalizedString>(
                empty_string,
            )
            .arrow(),
            0,
        );
        String::set_length(empty_string.arrow() as *mut String, 0);
        Name::set_raw_hash_field(empty_string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        // Partial map allocation
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::TRUSTED_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::PROTECTED_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_protected_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::WEAK_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_homomorphic_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_weak_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_protected_weak_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::WEAK_ARRAY_LIST_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_array_list_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_fixed_cow_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::DESCRIPTOR_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_descriptor_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::HOLE_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_hole_map(this, map);
        // Some struct maps which we need for later dependencies
        for entry in rt::each((*STRUCT_TABLE.p()).begin(), (*STRUCT_TABLE.p()).end()) {
            if !is_important_struct((*entry).type_) {
                continue;
            }
            let mut map = <Tagged<Map>>::new();
            if !Self::allocate_partial_map(this, (*entry).type_, (*entry).size).to::<Tagged<Map>, Map>(&raw mut map) {
                return false;
            }
            *RootsTable::index_mut(Self::roots_table(this), (*entry).index) = map.base.base.ptr();
        }
        let alloc_ = Self::allocate_raw(
            this,
            <TaggedArrayBase<FixedArray, Object>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.fixed_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(obj).arrow() as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_fixed_array(this, cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(obj));
        let alloc_ = Self::allocate_raw(
            this,
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.weak_fixed_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            cast::<TaggedHeapObject, Tagged<WeakFixedArray>, WeakFixedArray, HeapObject>(obj).arrow()
                as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_weak_fixed_array(
            this,
            cast::<TaggedHeapObject, Tagged<WeakFixedArray>, WeakFixedArray, HeapObject>(obj),
        );
        let allocation = Self::allocate_raw(
            this,
            WeakArrayList::size_for_capacity(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !allocation.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.weak_array_list_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::set_capacity(
            cast::<TaggedHeapObject, Tagged<WeakArrayList>, WeakArrayList, HeapObject>(obj).arrow()
                as *mut TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
            0,
        );
        WeakArrayList::set_length(
            cast::<TaggedHeapObject, Tagged<WeakArrayList>, WeakArrayList, HeapObject>(obj).arrow(),
            0,
        );
        Self::set_empty_weak_array_list(
            this,
            cast::<TaggedHeapObject, Tagged<WeakArrayList>, WeakArrayList, HeapObject>(obj),
        );
        // Allocate the empty enum cache.
        if !Self::allocate_raw(
            this,
            size_of::<EnumCache>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut obj)
        {
            return false;
        }
        let witness = AllocationWitness::new(obj, roots, AllocationType::ReadOnly);
        let p = HeapObject::operator_new(size_of::<EnumCache>(), &raw const witness) as *mut EnumCache;
        EnumCache::construct(
            p,
            &raw const witness,
            <Tagged<FixedArray>>::from_tagged_read_only(roots.empty_fixed_array()),
            <Tagged<FixedArray>>::from_tagged_read_only(roots.empty_fixed_array()),
        );
        Self::set_empty_enum_cache(this, <Tagged<EnumCache>>::from_ptr(p));
        // Allocate the empty descriptor array.
        let size = DescriptorArray::size_for(0);
        if !Self::allocate_raw(
            this,
            size,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.descriptor_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<TaggedHeapObject, Tagged<DescriptorArray>, DescriptorArray, HeapObject>(obj);
        DescriptorArray::initialize(
            array.arrow(),
            <Tagged<EnumCache>>::from_tagged_read_only(roots.empty_enum_cache()),
            roots.undefined_value().base.base,
            0,
            0,
        );
        DescriptorArray::set_fast_iterable(array.arrow(), FastIterableState::JsonFast);
        Self::set_empty_descriptor_array(
            this,
            cast::<TaggedHeapObject, Tagged<DescriptorArray>, DescriptorArray, HeapObject>(obj),
        );
        // Fix the instance_descriptors for the existing maps.
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.meta_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.fixed_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.trusted_fixed_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.protected_fixed_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.weak_fixed_array_map()));
        Self::finalize_partial_map(
            this,
            <Tagged<Map>>::from_tagged_read_only(roots.weak_homomorphic_fixed_array_map()),
        );
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.weak_array_list_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.trusted_weak_fixed_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.protected_weak_fixed_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.fixed_cow_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.descriptor_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.undefined_map()));
        Map::set_is_undetectable(roots.undefined_map().base.arrow(), true);
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.null_map()));
        Map::set_is_undetectable(roots.null_map().base.arrow(), true);
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.boolean_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.heap_number_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.bigint_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.hole_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.symbol_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.free_space_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.one_pointer_filler_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.two_pointer_filler_map()));
        for entry in rt::each((*STRUCT_TABLE.p()).begin(), (*STRUCT_TABLE.p()).end()) {
            if !is_important_struct((*entry).type_) {
                continue;
            }
            Self::finalize_partial_map(
                this,
                cast::<TaggedObject, Tagged<Map>, Map, Object>(roots.object_at((*entry).index)),
            );
        }
        for entry in rt::each((*STRING_TYPE_TABLE.p()).begin(), (*STRING_TYPE_TABLE.p()).end()) {
            Self::finalize_partial_map(
                this,
                cast::<TaggedObject, Tagged<Map>, Map, Object>(roots.object_at((*entry).index)),
            );
        }
        // Map allocation
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SCOPE_INFO_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_scope_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FIXED_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_module_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_closure_feedback_cell_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FEEDBACK_VECTOR_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_feedback_vector_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FOREIGN_TYPE,
            size_of::<Foreign>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_foreign_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TRUSTED_FOREIGN_TYPE,
            size_of::<TrustedForeign>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_foreign_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::HASH_SEED_WRAPPER_TYPE,
            size_of::<HashSeedWrapper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_hash_seed_wrapper_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::MEGA_DOM_HANDLER_TYPE,
            size_of::<MegaDomHandler>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_mega_dom_handler_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FIXED_DOUBLE_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_fixed_double_array_map(this, map);
        Map::set_elements_kind(roots.fixed_double_array_map().base.arrow(), ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FEEDBACK_METADATA_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_feedback_metadata_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::BYTE_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_byte_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TRUSTED_BYTE_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_byte_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::BYTECODE_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_bytecode_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::PROPERTY_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_property_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_small_ordered_hash_map_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SMALL_ORDERED_HASH_SET_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_small_ordered_hash_set_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_small_ordered_name_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::INSTRUCTION_STREAM_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_instruction_stream_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CELL_TYPE,
            size_of::<Cell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_cell_map(this, map);
        // The invalid_prototype_validity_cell is needed for JSObject maps.
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<Cell>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let witness = AllocationWitness::new(obj, roots, AllocationType::ReadOnly);
        let p_2 = HeapObject::operator_new(size_of::<Cell>(), &raw const witness) as *mut Cell;
        Cell::construct_with_value_cleared_weak_value(p_2, &raw const witness, Map::PROTOTYPE_CHAIN_INVALID);
        Self::set_invalid_prototype_validity_cell(this, <Tagged<Cell>>::from_ptr(p_2));
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::PROPERTY_CELL_TYPE,
            size_of::<PropertyCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_global_property_cell_map(this, map);
        // Allocated early so that its address fits an arm64 compare immediate;
        // optimized code compares context slots against it.
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CONTEXT_CELL_TYPE,
            size_of::<ContextCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_context_cell_map(this, map);
        // The "no closures" and "one closure" FeedbackCell maps need
        // to be marked unstable because their objects can change maps.
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FEEDBACK_CELL_TYPE,
            size_of::<FeedbackCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_no_closures_cell_map(this, map);
        Map::mark_unstable(roots.no_closures_cell_map().base.arrow());
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FEEDBACK_CELL_TYPE,
            size_of::<FeedbackCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_one_closure_cell_map(this, map);
        Map::mark_unstable(roots.one_closure_cell_map().base.arrow());
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FEEDBACK_CELL_TYPE,
            size_of::<FeedbackCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_many_closures_cell_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TRANSITION_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_transition_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::HASH_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_hash_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ORDERED_NAME_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ordered_name_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::NAME_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_name_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SWISS_NAME_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_swiss_name_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::GLOBAL_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_global_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::NUMBER_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_number_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_registered_symbol_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ARRAY_LIST_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_array_list_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ACCESSOR_INFO_TYPE,
            AccessorInfo::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_accessor_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::INTERCEPTOR_INFO_TYPE,
            InterceptorInfo::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_interceptor_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::PREPARSE_DATA_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_preparse_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SHARED_FUNCTION_INFO_TYPE,
            SharedFunctionInfo::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_shared_function_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CODE_TYPE,
            Code::SIZE as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_code_map(this, map);
        true
    }

    pub unsafe fn create_late_read_only_non_js_receiver_maps(this: *mut Self) -> bool {
        // Setup the struct maps.
        for entry in rt::each((*STRUCT_TABLE.p()).begin(), (*STRUCT_TABLE.p()).end()) {
            if is_important_struct((*entry).type_) {
                continue;
            }
            let mut map = <Tagged<Map>>::new();
            if !Self::allocate_map(
                this,
                AllocationType::ReadOnly,
                (*entry).type_,
                (*entry).size,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
            )
            .to::<Tagged<Map>, Map>(&raw mut map)
            {
                return false;
            }
            *RootsTable::index_mut(Self::roots_table(this), (*entry).index) = map.base.base.ptr();
        }
        // The DescriptorArray map is pre-allocated and initialized above.
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE,
            size_of::<HeapNumber>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uninitialized_heap_number_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word32set_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word64set_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_float64set_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE,
            OnHeapBasicBlockProfilerData::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_on_heap_basic_block_profiler_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOFAN_BITSET_TYPE_TYPE,
            TurbofanBitsetType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_bitset_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOFAN_UNION_TYPE_TYPE,
            TurbofanUnionType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_union_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOFAN_RANGE_TYPE_TYPE,
            TurbofanRangeType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_range_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE,
            TurbofanHeapConstantType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_heap_constant_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE,
            TurbofanOtherNumberConstantType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_other_number_constant_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE,
            TurboshaftWord32RangeType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word32range_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE,
            TurboshaftWord64RangeType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word64range_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE,
            TurboshaftFloat64RangeType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_float64range_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SORT_STATE_TYPE,
            SortState::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_sort_state_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_FAST_API_CALL_DATA_TYPE,
            WasmFastApiCallData::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_fast_api_call_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_STRING_VIEW_ITER_TYPE,
            WasmStringViewIter::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_string_view_iter_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ORDERED_HASH_MAP_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ordered_hash_map_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ORDERED_HASH_SET_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ordered_hash_set_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_simple_number_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_simple_name_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_name_to_index_hash_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::DOUBLE_STRING_CACHE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_double_string_cache_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::EMBEDDER_DATA_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_embedder_data_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::EPHEMERON_HASH_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ephemeron_hash_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_script_context_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_sloppy_arguments_elements_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_object_boilerplate_description_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::COVERAGE_INFO_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_coverage_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::REG_EXP_MATCH_INFO_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_regexp_match_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::REG_EXP_DATA_TYPE,
            size_of::<RegExpData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_regexp_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ATOM_REG_EXP_DATA_TYPE,
            size_of::<AtomRegExpData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_atom_regexp_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::IR_REG_EXP_DATA_TYPE,
            size_of::<IrRegExpData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ir_regexp_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SOURCE_TEXT_MODULE_TYPE,
            size_of::<SourceTextModule>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_source_text_module_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SYNTHETIC_MODULE_TYPE,
            size_of::<SyntheticModule>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_synthetic_module_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_IMPORT_DATA_TYPE,
            WasmImportData::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_import_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE,
            WasmCapiFunctionData::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_capi_function_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE,
            WasmExportedFunctionData::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_exported_function_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_INTERNAL_FUNCTION_TYPE,
            WasmInternalFunction::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_internal_function_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_FUNC_REF_TYPE,
            WasmFuncRef::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_func_ref_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_RESUME_DATA_TYPE,
            WasmResumeData::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_resume_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_SUSPENDER_OBJECT_TYPE,
            WasmSuspenderObject::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_suspender_object_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_CONTINUATION_OBJECT_TYPE,
            WasmContinuationObject::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_continuation_object_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_STACK_OBJECT_TYPE,
            WasmStackObject::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_stack_object_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_TYPE_INFO_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_type_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_NULL_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_null_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE,
            WasmTrustedInstanceData::SIZE as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_trusted_instance_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_DISPATCH_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_dispatch_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_dispatch_table_for_imports_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WEAK_CELL_TYPE,
            size_of::<WeakCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_cell_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE,
            size_of::<DictionaryTemplateInfo>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_dictionary_template_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE,
            size_of::<FunctionTemplateInfo>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_function_template_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::OBJECT_TEMPLATE_INFO_TYPE,
            size_of::<ObjectTemplateInfo>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_object_template_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::INTERPRETER_DATA_TYPE,
            size_of::<InterpreterData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_interpreter_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::DEBUG_INFO_TYPE,
            size_of::<DebugInfo>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_debug_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE,
            size_of::<UncompiledDataWithoutPreparseData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_without_preparse_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE,
            size_of::<UncompiledDataWithPreparseData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_with_preparse_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE,
            size_of::<UncompiledDataWithoutPreparseDataWithJob>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_without_preparse_data_with_job_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE,
            size_of::<UncompiledDataWithPreparseDataAndJob>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_with_preparse_data_and_job_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE,
            SharedFunctionInfoWrapper::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_shared_function_info_wrapper_map(this, map);
        true
    }

    pub unsafe fn create_late_read_only_js_receiver_maps(this: *mut Self) -> bool {
        let _late_jsreceiver_maps_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let roots = ReadOnlyRoots::from_heap(this);
        // JSMessageObject and JSExternalObject types are wrappers around a set
        // of primitive values and exist only for the purpose of passing the data
        // across V8 Api. They are not supposed to be leaked to user JS code
        // except from d8 tests and they are not proper JSReceivers.
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::JS_MESSAGE_OBJECT_TYPE,
            size_of::<JSMessageObject>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_message_object_map(this, map);
        Map::set_enum_length(roots.message_object_map().base.arrow(), 0);
        Map::set_is_extensible(roots.message_object_map().base.arrow(), false);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::JS_EXTERNAL_OBJECT_TYPE,
            size_of::<JSExternalObject>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_external_map(this, map);
        Map::set_enum_length(roots.external_map().base.arrow(), 0);
        Map::set_is_extensible(roots.external_map().base.arrow(), false);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE,
            CppHeapExternalObject::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_cpp_heap_external_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CPP_GCMANAGED_BASE_TYPE,
            CppGCManagedBase::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_cpp_gc_managed_base_map(this, map);
        true
    }

    /// For static-roots builds, pads the object to the required size.
    /// For static roots we need the r/o space to have identical layout on all
    /// compile targets. Varying objects are padded to their biggest size.
    pub unsafe fn static_roots_ensure_allocated_size(this: *mut Self, obj: DirectHandle<HeapObject>, required: i32) {
        let obj_size = HeapObject::size(obj.arrow().arrow_heap_object().arrow());
        if required == obj_size {
            return;
        }
        check_lt!(obj_size, required, c"obj_size < required");
        let filler_size = required.wrapping_sub(obj_size);
        let filler = HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            Self::allocator(this),
            filler_size,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        Self::create_filler_object_at(
            this,
            filler.address(),
            filler_size,
            ClearFreedMemoryMode::new(true),
            optional::<AllocationType>::new_allocation_type(),
        );
        check_eq_3!(
            filler.address(),
            HeapObject::address(obj.arrow().arrow_heap_object().arrow()).wrapping_add(obj_size as usize),
            c"filler.address() == obj->address() + obj_size"
        );
        check_eq_3!(
            filler.address().wrapping_add(HeapObject::size(filler.arrow()) as usize),
            HeapObject::address(obj.arrow().arrow_heap_object().arrow()).wrapping_add(required as usize),
            c"filler.address() + filler->Size() == obj->address() + required"
        );
    }

    pub unsafe fn create_important_read_only_objects(this: *mut Self) -> bool {
        // Allocate some objects early to get addresses to fit as arm64 immediates.
        let mut obj = TaggedHeapObject::new();
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        let _initial_objects_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        // Hash seed for strings

        let factory = Isolate::factory(Self::isolate(this));
        Self::set_hash_seed(this, Factory::new_hash_seed_wrapper(factory).deref());
        HashSeed::initialize_roots(Self::isolate(this));
        // Important strings and symbols
        for entry in
            rt::each((*IMPORTANT_CONSTANT_STRING_TABLE.p()).begin(), (*IMPORTANT_CONSTANT_STRING_TABLE.p()).end())
        {
            if matches!((*entry).index, RootIndex::KemptyString) {
                // Special case the empty string, since it's allocated and initialised in
                // the initial section.
                StringTable::insert_empty_string_for_bootstrapping(
                    Isolate::string_table(Self::isolate(this)),
                    Self::isolate(this),
                );
            } else {
                let str_ = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string_u8::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                        one_byte_vector_with_length((*entry).contents.data(), (*entry).contents.size()),
                    ),
                );
                *RootsTable::index_mut(Self::roots_table(this), (*entry).index) =
                    HeapObject::ptr(str_.arrow().arrow().arrow() as *const HeapObject);
            }
        }
        // not used
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
            Isolate::factory(Self::isolate(this)),
            AllocationType::ReadOnly,
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KnotMappedSymbol) =
            HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
            Isolate::factory(Self::isolate(this)),
            AllocationType::ReadOnly,
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KuninitializedSymbol) =
            HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
            Isolate::factory(Self::isolate(this)),
            AllocationType::ReadOnly,
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KmegamorphicSymbol) =
            HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
            Isolate::factory(Self::isolate(this)),
            AllocationType::ReadOnly,
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KelementsTransitionSymbol) =
            HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
            Isolate::factory(Self::isolate(this)),
            AllocationType::ReadOnly,
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KmegaDomSymbol) =
            HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        // SYMBOL_INIT used again later.
        // Empty elements
        let empty_property_dictionary = DirectHandle::<NameDictionary>::from_handle(NameDictionary::make::<Isolate>(
            Self::isolate(this),
            1,
            AllocationType::ReadOnly,
            MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY,
        ));
        Self::set_empty_property_dictionary(this, empty_property_dictionary.deref());
        // Allocate the empty OrderedNameDictionary
        let empty_ordered_property_dictionary = DirectHandle::<OrderedNameDictionary>::from_handle(
            OrderedNameDictionary::allocate_empty(Self::isolate(this), AllocationType::ReadOnly).to_handle_checked(),
        );
        Self::set_empty_ordered_property_dictionary(this, empty_ordered_property_dictionary.deref());
        if !Self::allocate_raw(
            this,
            <PrimitiveArrayBase<ByteArray, u8>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.byte_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            cast::<TaggedHeapObject, Tagged<ByteArray>, ByteArray, HeapObject>(obj).arrow() as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_byte_array(this, cast::<TaggedHeapObject, Tagged<ByteArray>, ByteArray, HeapObject>(obj));
        let alloc_ = Self::allocate_raw(
            this,
            ScopeInfo::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.scope_info_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let flags: i32 = 0;
        ScopeInfo::set_flags(
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj).arrow(),
            ScopeInfoFlags::from_u32(flags as u32),
            RELAXED_STORE,
        );
        ScopeInfo::set_context_local_count(
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj).arrow(),
            0,
        );
        ScopeInfo::set_parameter_count(
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj).arrow(),
            0,
        );
        ScopeInfo::set_position_info_start(
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj).arrow(),
            0,
        );
        ScopeInfo::set_position_info_end(
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj).arrow(),
            0,
        );
        Self::set_empty_scope_info(this, cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj));
        if !Self::allocate_raw(
            this,
            <TaggedArrayBase<FixedArray, Object>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.property_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        PropertyArray::initialize_length(
            cast::<TaggedHeapObject, Tagged<PropertyArray>, PropertyArray, HeapObject>(obj).arrow(),
            0,
        );
        Self::set_empty_property_array(
            this,
            cast::<TaggedHeapObject, Tagged<PropertyArray>, PropertyArray, HeapObject>(obj),
        );
        // Compared against by optimized code, like the context cell map.
        Self::set_undefined_context_cell(
            this,
            Factory::new_context_cell(
                factory,
                DirectHandle::<JSAny>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    factory as *mut FactoryBase<Factory>,
                )),
                AllocationType::ReadOnly,
            )
            .deref(),
        );
        // Heap Numbers
        // The -0 value must be set before NewNumber works.
        Self::set_minus_zero_value(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, -0.0).deref(),
        );
        Self::set_nan_value(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, f64::NAN).deref(),
        );
        Self::set_undefined_nan_value(
            this,
            FactoryBase::<Factory>::new_heap_number_from_bits::<{ AllocationType::ReadOnly as u8 }, Isolate>(
                factory as *mut FactoryBase<Factory>,
                UNDEFINED_NAN_INT64,
            )
            .deref(),
        );
        Self::set_hole_nan_value(
            this,
            FactoryBase::<Factory>::new_heap_number_from_bits::<{ AllocationType::ReadOnly as u8 }, Isolate>(
                factory as *mut FactoryBase<Factory>,
                HOLE_NAN_INT64,
            )
            .deref(),
        );
        Self::set_infinity_value(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, f64::INFINITY)
                .deref(),
        );
        Self::set_minus_infinity_value(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, -f64::INFINITY)
                .deref(),
        );
        true
    }

    pub unsafe fn create_read_only_objects(this: *mut Self) -> bool {
        let _initial_objects_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let factory = Isolate::factory(Self::isolate(this));
        let roots = ReadOnlyRoots::from_heap(this);
        let mut obj = TaggedHeapObject::new();
        // Heap Numbers that generated code never compares against, so their
        // addresses need not fit an arm64 immediate.
        Self::set_max_safe_integer(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, MAX_SAFE_INTEGER)
                .deref(),
        );
        Self::set_max_uint_32(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, MAX_UINT32 as f64)
                .deref(),
        );
        Self::set_smi_min_value(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(
                factory as *mut FactoryBase<Factory>,
                SMI_MIN_VALUE as f64,
            )
            .deref(),
        );
        Self::set_smi_max_value_plus_one(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(
                factory as *mut FactoryBase<Factory>,
                0.0 - SMI_MIN_VALUE as f64,
            )
            .deref(),
        );
        let alloc_ = Self::allocate_raw(
            this,
            TaggedArrayBase::<ArrayList, Object, HeapObject>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.array_list_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // Unchecked to skip failing checks since required roots are uninitialized.
        TaggedArrayBase::<ArrayList, Object, HeapObject>::set_capacity(
            unchecked_cast_heap_object::<Tagged<ArrayList>>(obj).arrow()
                as *mut TaggedArrayBase<ArrayList, Object, HeapObject>,
            0,
        );
        ArrayList::set_length(unchecked_cast_heap_object::<Tagged<ArrayList>>(obj).arrow(), 0);
        Self::set_empty_array_list(this, unchecked_cast_heap_object::<Tagged<ArrayList>>(obj));
        let alloc_ = Self::allocate_raw(
            this,
            <TaggedArrayBase<ObjectBoilerplateDescription, Object>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.object_boilerplate_description_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        <TaggedArrayBase<ObjectBoilerplateDescription, Object>>::set_capacity(
            cast::<TaggedHeapObject, Tagged<ObjectBoilerplateDescription>, ObjectBoilerplateDescription, HeapObject>(
                obj,
            )
            .arrow() as *mut TaggedArrayBase<ObjectBoilerplateDescription, Object>,
            0,
        );
        ObjectBoilerplateDescription::set_backing_store_size(
            cast::<TaggedHeapObject, Tagged<ObjectBoilerplateDescription>, ObjectBoilerplateDescription, HeapObject>(
                obj,
            )
            .arrow(),
            0,
        );
        ObjectBoilerplateDescription::set_flags(
            cast::<TaggedHeapObject, Tagged<ObjectBoilerplateDescription>, ObjectBoilerplateDescription, HeapObject>(
                obj,
            )
            .arrow(),
            0,
        );
        Self::set_empty_object_boilerplate_description(
            this,
            cast::<TaggedHeapObject, Tagged<ObjectBoilerplateDescription>, ObjectBoilerplateDescription, HeapObject>(
                obj,
            ),
        );
        // Empty array boilerplate description
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<ArrayBoilerplateDescription>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let witness = AllocationWitness::new(obj, roots, AllocationType::ReadOnly);
        let p = HeapObject::operator_new(size_of::<ArrayBoilerplateDescription>(), &raw const witness)
            as *mut ArrayBoilerplateDescription;
        ArrayBoilerplateDescription::construct(
            p,
            &raw const witness,
            ElementsKind::PACKED_SMI_ELEMENTS,
            <Tagged<FixedArrayBase>>::from_tagged_fixed_array(roots.empty_fixed_array()),
        );
        Self::set_empty_array_boilerplate_description(this, <Tagged<ArrayBoilerplateDescription>>::from_ptr(p));
        // Empty arrays.
        if !Self::allocate_raw(
            this,
            <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.closure_feedback_cell_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            cast::<TaggedHeapObject, Tagged<ClosureFeedbackCellArray>, ClosureFeedbackCellArray, HeapObject>(obj)
                .arrow() as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_closure_feedback_cell_array(
            this,
            cast::<TaggedHeapObject, Tagged<ClosureFeedbackCellArray>, ClosureFeedbackCellArray, HeapObject>(obj),
        );
        // Allocate the empty SwissNameDictionary
        let empty_swiss_property_dictionary = Factory::create_canonical_empty_swiss_name_dictionary(factory);
        Self::set_empty_swiss_property_dictionary(this, empty_swiss_property_dictionary.deref());
        Self::static_roots_ensure_allocated_size(
            this,
            DirectHandle::<HeapObject>::from_direct_handle_swiss_name_dictionary(empty_swiss_property_dictionary),
            8 * TAGGED_SIZE,
        );
        Map::set_constructor_function_index(
            roots.bigint_map().base.arrow(),
            ContextField::BIGINT_FUNCTION_INDEX as i32,
        );
        for entry in rt::each(
            (*NOT_IMPORTANT_CONSTANT_STRING_TABLE.p()).begin(),
            (*NOT_IMPORTANT_CONSTANT_STRING_TABLE.p()).end(),
        ) {
            let str_ = DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::internalize_string_u8::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                    one_byte_vector_with_length((*entry).contents.data(), (*entry).contents.size()),
                ),
            );
            *RootsTable::index_mut(Self::roots_table(this), (*entry).index) =
                HeapObject::ptr(str_.arrow().arrow().arrow() as *const HeapObject);
        }
        // Finish initializing oddballs after creating the string table.
        Oddball::finish_initialization(
            roots.undefined_value().base.arrow() as *mut Oddball,
            <Tagged<String>>::from_tagged_internalized_string(roots.undefined_string()),
            TaggedUnion::<Number, TaggedObject>::from_tagged_read_only::<HeapNumber>(roots.undefined_nan_value()),
            <Tagged<String>>::from_tagged_internalized_string(roots.undefined_string()),
        );
        Oddball::finish_initialization(
            roots.null_value().base.arrow() as *mut Oddball,
            <Tagged<String>>::from_tagged_internalized_string(roots.null_string()),
            TaggedUnion::<Number, TaggedObject>::from_tagged_smi(Smi::zero()),
            <Tagged<String>>::from_tagged_internalized_string(roots.object_string_2()),
        );
        Oddball::finish_initialization(
            roots.true_value().base.arrow() as *mut Oddball,
            <Tagged<String>>::from_tagged_internalized_string(roots.true_string()),
            TaggedUnion::<Number, TaggedObject>::from_tagged_smi(Smi::from_int(1)),
            <Tagged<String>>::from_tagged_internalized_string(roots.boolean_string_2()),
        );
        Oddball::finish_initialization(
            roots.false_value().base.arrow() as *mut Oddball,
            <Tagged<String>>::from_tagged_internalized_string(roots.false_string()),
            TaggedUnion::<Number, TaggedObject>::from_tagged_smi(Smi::zero()),
            <Tagged<String>>::from_tagged_internalized_string(roots.boolean_string_2()),
        );
        {
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            // not used
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KarrayBufferWasmMemorySymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KcallSiteInfoSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KclassFieldsSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KclassPositionsSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KdetachedSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KerrorEndPosSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KerrorMessageSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KerrorScriptSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KerrorStackSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KerrorStartPosSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KfrozenSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KinterpreterTrampolineSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KnativeContextIndexSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KnonextensibleSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KpromiseDebugMessageSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KpromiseForwardingHandlerSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KpromiseHandledBySymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KpromiseAwaitedBySymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KregexpResultRegexpInputSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KregexpResultRegexpLastIndexSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KsealedSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KtemplateLiteralFunctionLiteralIdSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KtemplateLiteralSlotIdSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KwasmCrossInstanceCallSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KwasmExceptionTagSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KwasmExceptionValuesSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KwasmUncatchableSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KwasmDebugProxyCacheSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KwasmDebugProxyNamesSymbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        }
        {
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            // not used
            let async_iterator_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let async_iterator_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"Symbol.asyncIterator"),
            ));
            Symbol::set_description(
                async_iterator_symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(async_iterator_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KasyncIteratorSymbol) =
                HeapObject::ptr(async_iterator_symbol.arrow().arrow().arrow() as *const HeapObject);
            let intl_fallback_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let intl_fallback_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"IntlLegacyConstructedSymbol"),
            ));
            Symbol::set_description(
                intl_fallback_symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(intl_fallback_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KintlFallbackSymbol) =
                HeapObject::ptr(intl_fallback_symbol.arrow().arrow().arrow() as *const HeapObject);
            let match_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let match_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"Symbol.match"),
            ));
            Symbol::set_description(
                match_symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(match_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KmatchSymbol) =
                HeapObject::ptr(match_symbol.arrow().arrow().arrow() as *const HeapObject);
            let search_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let search_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"Symbol.search"),
            ));
            Symbol::set_description(
                search_symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(search_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KsearchSymbol) =
                HeapObject::ptr(search_symbol.arrow().arrow().arrow() as *const HeapObject);
            let unscopables_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let unscopables_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"Symbol.unscopables"),
            ));
            Symbol::set_description(
                unscopables_symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(unscopables_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KunscopablesSymbol) =
                HeapObject::ptr(unscopables_symbol.arrow().arrow().arrow() as *const HeapObject);
            let dispose_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let dispose_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"Symbol.dispose"),
            ));
            Symbol::set_description(
                dispose_symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(dispose_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KdisposeSymbol) =
                HeapObject::ptr(dispose_symbol.arrow().arrow().arrow() as *const HeapObject);
            let async_dispose_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let async_dispose_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"Symbol.asyncDispose"),
            ));
            Symbol::set_description(
                async_dispose_symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(async_dispose_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KasyncDisposeSymbol) =
                HeapObject::ptr(async_dispose_symbol.arrow().arrow().arrow() as *const HeapObject);
            // not used
            let has_instance_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let has_instance_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"Symbol.hasInstance"),
            ));
            Symbol::set_is_well_known_symbol(has_instance_symbol.arrow().arrow().arrow(), true);
            Symbol::set_description(
                has_instance_symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(has_instance_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KhasInstanceSymbol) =
                HeapObject::ptr(has_instance_symbol.arrow().arrow().arrow() as *const HeapObject);
            let to_string_tag_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let to_string_tag_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"Symbol.toStringTag"),
            ));
            Symbol::set_is_well_known_symbol(to_string_tag_symbol.arrow().arrow().arrow(), true);
            Symbol::set_description(
                to_string_tag_symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(to_string_tag_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::KtoStringTagSymbol) =
                HeapObject::ptr(to_string_tag_symbol.arrow().arrow().arrow() as *const HeapObject);
            // Mark "Interesting Symbols" appropriately.
            Symbol::set_is_interesting_symbol(to_string_tag_symbol.arrow().arrow().arrow(), true);
        }
        // not used
        Factory::internalize_utf8_string(factory, string_view::of(c"Symbol.iterator"));
        Factory::internalize_utf8_string(factory, string_view::of(c"Symbol.matchAll"));
        Factory::internalize_utf8_string(factory, string_view::of(c"Symbol.replace"));
        Factory::internalize_utf8_string(factory, string_view::of(c"Symbol.species"));
        Factory::internalize_utf8_string(factory, string_view::of(c"Symbol.split"));
        // not used
        Factory::internalize_utf8_string(factory, string_view::of(c"Symbol.toPrimitive"));
        // not used
        Factory::internalize_utf8_string(factory, string_view::of(c"Symbol.isConcatSpreadable"));
        // not used
        let constructor_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            string_view::of(c"constructor"),
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KconstructorString) =
            HeapObject::ptr(constructor_string.arrow().arrow().arrow() as *const HeapObject);
        let next_string =
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(factory, string_view::of(c"next")));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KnextString) =
            HeapObject::ptr(next_string.arrow().arrow().arrow() as *const HeapObject);
        let resolve_string =
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(factory, string_view::of(c"resolve")));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KresolveString) =
            HeapObject::ptr(resolve_string.arrow().arrow().arrow() as *const HeapObject);
        let then_string =
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(factory, string_view::of(c"then")));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KthenString) =
            HeapObject::ptr(then_string.arrow().arrow().arrow() as *const HeapObject);
        let value_of_string =
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(factory, string_view::of(c"valueOf")));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KvalueOfString) =
            HeapObject::ptr(value_of_string.arrow().arrow().arrow() as *const HeapObject);
        // not used
        let iterator_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let iterator_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            string_view::of(c"Symbol.iterator"),
        ));
        Symbol::set_description(
            iterator_symbol.arrow().arrow().arrow(),
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(iterator_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KiteratorSymbol) =
            HeapObject::ptr(iterator_symbol.arrow().arrow().arrow() as *const HeapObject);
        let match_all_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let match_all_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            string_view::of(c"Symbol.matchAll"),
        ));
        Symbol::set_description(
            match_all_symbol.arrow().arrow().arrow(),
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(match_all_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KmatchAllSymbol) =
            HeapObject::ptr(match_all_symbol.arrow().arrow().arrow() as *const HeapObject);
        let replace_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let replace_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            string_view::of(c"Symbol.replace"),
        ));
        Symbol::set_description(
            replace_symbol.arrow().arrow().arrow(),
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(replace_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KreplaceSymbol) =
            HeapObject::ptr(replace_symbol.arrow().arrow().arrow() as *const HeapObject);
        let species_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let species_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            string_view::of(c"Symbol.species"),
        ));
        Symbol::set_description(
            species_symbol.arrow().arrow().arrow(),
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(species_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KspeciesSymbol) =
            HeapObject::ptr(species_symbol.arrow().arrow().arrow() as *const HeapObject);
        let split_symbol = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let split_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            string_view::of(c"Symbol.split"),
        ));
        Symbol::set_description(
            split_symbol.arrow().arrow().arrow(),
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(split_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KsplitSymbol) =
            HeapObject::ptr(split_symbol.arrow().arrow().arrow() as *const HeapObject);
        // not used
        let to_primitive_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let to_primitive_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            string_view::of(c"Symbol.toPrimitive"),
        ));
        Symbol::set_description(
            to_primitive_symbol.arrow().arrow().arrow(),
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(to_primitive_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KtoPrimitiveSymbol) =
            HeapObject::ptr(to_primitive_symbol.arrow().arrow().arrow() as *const HeapObject);
        // not used
        let is_concat_spreadable_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let is_concat_spreadable_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            string_view::of(c"Symbol.isConcatSpreadable"),
        ));
        Symbol::set_is_well_known_symbol(is_concat_spreadable_symbol.arrow().arrow().arrow(), true);
        Symbol::set_description(
            is_concat_spreadable_symbol.arrow().arrow().arrow(),
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(is_concat_spreadable_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::KisConcatSpreadableSymbol) =
            HeapObject::ptr(is_concat_spreadable_symbol.arrow().arrow().arrow() as *const HeapObject);
        // Mark "Interesting Symbols" appropriately.
        Symbol::set_is_interesting_symbol(to_primitive_symbol.arrow().arrow().arrow(), true);
        ReadOnlyRoots::verify_name_for_protectors_pages(&raw const roots);
        let slow_element_dictionary =
            DirectHandle::<NumberDictionary>::from_handle(HashTable::<NumberDictionary, NumberDictionaryShape>::make(
                Self::isolate(this),
                1,
                AllocationType::ReadOnly,
                MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY,
            ));
        Self::set_empty_slow_element_dictionary(this, slow_element_dictionary.deref());
        let empty_symbol_table = DirectHandle::<RegisteredSymbolTable>::from_handle(HashTable::<
            RegisteredSymbolTable,
            RegisteredSymbolTableShape,
        >::make(
            Self::isolate(this),
            1,
            AllocationType::ReadOnly,
            MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY,
        ));
        Self::set_empty_symbol_table(this, empty_symbol_table.deref());
        // Allocate the empty OrderedHashMap.
        let empty_ordered_hash_map = DirectHandle::<OrderedHashMap>::from_handle(
            OrderedHashMap::allocate_empty(Self::isolate(this), AllocationType::ReadOnly).to_handle_checked(),
        );
        Self::set_empty_ordered_hash_map(this, empty_ordered_hash_map.deref());
        // Allocate the empty OrderedHashSet.
        let empty_ordered_hash_set = DirectHandle::<OrderedHashSet>::from_handle(
            OrderedHashSet::allocate_empty(Self::isolate(this), AllocationType::ReadOnly).to_handle_checked(),
        );
        Self::set_empty_ordered_hash_set(this, empty_ordered_hash_set.deref());
        // Allocate the empty FeedbackMetadata.
        let empty_feedback_metadata =
            DirectHandle::<FeedbackMetadata>::from_handle(FactoryBase::<Factory>::new_feedback_metadata::<Isolate>(
                factory as *mut FactoryBase<Factory>,
                0,
                0,
                AllocationType::ReadOnly,
            ));
        Self::set_empty_feedback_metadata(this, empty_feedback_metadata.deref());
        // Canonical scope arrays.
        let global_this_binding = ScopeInfo::create_global_this_binding(Self::isolate(this));
        Self::set_global_this_binding_scope_info(this, global_this_binding.deref());
        let empty_function = ScopeInfo::create_for_empty_function(Self::isolate(this));
        Self::set_empty_function_scope_info(this, empty_function.deref());
        let native_scope_info = ScopeInfo::create_for_native_context(Self::isolate(this));
        Self::set_native_scope_info(this, native_scope_info.deref());
        let shadow_realm_scope_info = ScopeInfo::create_for_shadow_realm_native_context(Self::isolate(this));
        Self::set_shadow_realm_scope_info(this, shadow_realm_scope_info.deref());
        // Allocate FeedbackCell for builtins.
        let many_closures_cell = Factory::new_many_closures_cell(factory, AllocationType::ReadOnly);
        Self::set_many_closures_cell(this, many_closures_cell.deref());
        // Allocate and initialize table for preallocated number strings.
        {
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            let preallocated_number_string_table = FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                PREALLOCATED_NUMBER_STRING_TABLE_SIZE,
                AllocationType::ReadOnly,
                AllocationHint::new(),
            );
            rt::local!(arr, [i8; 16]);
            let buffer = Vector::<i8>::with_data(arr as *mut i8, rt::len(arr));
            const { assert!(PREALLOCATED_NUMBER_STRING_TABLE_SIZE >= 10) };
            for i in 0..10i32 {
                let root_index = RootsTable::single_character_string_index(b'0' as i32 + i);
                let str_ = cast::<TaggedObject, Tagged<String>, String, Object>(
                    Factory::read_only_roots(factory).object_at(root_index),
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    preallocated_number_string_table.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    TaggedObject::from_tagged_impl(str_.base.base),
                    DEFAULT_MODE,
                );
            }
            // This code duplicates FactoryBase::SmiToNumber.
            for i in 10..PREALLOCATED_NUMBER_STRING_TABLE_SIZE {
                let string = int_to_string_view(i as i32, buffer);
                let str_ = Handle::<String>::from_handle::<InternalizedString>(
                    FactoryBase::<Factory>::internalize_string(factory as *mut FactoryBase<Factory>, string),
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    preallocated_number_string_table.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    TaggedObject::from_tagged_impl(str_.deref().base.base),
                    DEFAULT_MODE,
                );
            }
            Self::set_preallocated_number_string_table(this, preallocated_number_string_table.deref());
        }
        let make_hole = move || -> Tagged<Hole> {
            let hole_obj = ReadOnlySpace::allocate_raw_unmappable_allocation(
                (*this).read_only_space,
                size_of::<TaggedMember<Map>>() as i32,
                Hole::PAYLOAD_SIZE,
            )
            .to_object_checked();
            HeapObject::set_map_after_allocation::<Isolate>(
                hole_obj.arrow(),
                Self::isolate(this),
                <Tagged<Map>>::from_tagged_read_only(roots.hole_map()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            // No need to initialize the payload since it's either empty or unmapped.
            cast::<TaggedHeapObject, Tagged<Hole>, Hole, HeapObject>(hole_obj)
        };
        // Set up the hole values in one range
        Self::set_the_hole_value(this, unchecked_cast_2::<Hole, Tagged<TheHole>>(make_hole()));
        Self::set_property_cell_hole_value(this, unchecked_cast_2::<Hole, Tagged<PropertyCellHole>>(make_hole()));
        Self::set_hash_table_hole_value(this, unchecked_cast_2::<Hole, Tagged<HashTableHole>>(make_hole()));
        Self::set_promise_hole_value(this, unchecked_cast_2::<Hole, Tagged<PromiseHole>>(make_hole()));
        Self::set_tdz_hole_value(this, unchecked_cast_2::<Hole, Tagged<TdzHole>>(make_hole()));
        Self::set_uninitialized_value(this, unchecked_cast_2::<Hole, Tagged<UninitializedHole>>(make_hole()));
        Self::set_arguments_marker(this, unchecked_cast_2::<Hole, Tagged<ArgumentsMarker>>(make_hole()));
        Self::set_termination_exception(this, unchecked_cast_2::<Hole, Tagged<TerminationException>>(make_hole()));
        Self::set_exception(this, unchecked_cast_2::<Hole, Tagged<ExceptionHole>>(make_hole()));
        Self::set_optimized_out(this, unchecked_cast_2::<Hole, Tagged<OptimizedOut>>(make_hole()));
        Self::set_stale_register(this, unchecked_cast_2::<Hole, Tagged<StaleRegister>>(make_hole()));
        // Initialize marker objects used during compilation.
        Self::set_self_reference_marker(this, unchecked_cast_2::<Hole, Tagged<SelfReferenceMarker>>(make_hole()));
        Self::set_basic_block_counters_marker(
            this,
            unchecked_cast_2::<Hole, Tagged<BasicBlockCountersMarker>>(make_hole()),
        );
        // Allocate an unmappable WasmNull.
        let wasm_null_obj =
            ReadOnlySpace::allocate_raw_unmappable_allocation((*this).read_only_space, 0, WasmNull::SIZE)
                .to_object_checked();
        Self::set_wasm_null(this, unchecked_cast_heap_object::<Tagged<WasmNull>>(wasm_null_obj));
        true
    }

    pub unsafe fn create_mutable_api_objects(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        Self::set_message_listeners(this, ArrayList::make_isolate(Self::isolate(this), 2, AllocationType::Old).deref());
    }

    //
    // Support for the API.

    pub unsafe fn create_read_only_api_objects(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        // Make sure read only heap layout does not depend on the size of
        // external_pointer fields.
        let max_possible_interceptor_info_size: i32 = 3 * TAGGED_SIZE + 9 * SYSTEM_POINTER_SIZE;
        let mut info = Factory::new_interceptor_info(
            Isolate::factory(Self::isolate(this)),
            InterceptorKind::Named,
            AllocationType::ReadOnly,
        );
        Self::set_noop_named_interceptor_info(this, info.deref());
        Self::static_roots_ensure_allocated_size(
            this,
            DirectHandle::<HeapObject>::from_direct_handle_interceptor_info(info),
            max_possible_interceptor_info_size,
        );
        info = Factory::new_interceptor_info(
            Isolate::factory(Self::isolate(this)),
            InterceptorKind::Indexed,
            AllocationType::ReadOnly,
        );
        Self::set_noop_indexed_interceptor_info(this, info.deref());
        Self::static_roots_ensure_allocated_size(
            this,
            DirectHandle::<HeapObject>::from_direct_handle_interceptor_info(info),
            max_possible_interceptor_info_size,
        );
    }

    pub unsafe fn create_initial_mutable_objects(this: *mut Self) {
        let _initial_objects_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let factory = Isolate::factory(Self::isolate(this));
        let roots = ReadOnlyRoots::from_heap(this);
        // There's no "current microtask" in the beginning.
        Self::set_current_microtask(this, roots.undefined_value().base.base);
        Self::set_weak_refs_keep_during_job(this, roots.undefined_value().base.base);
        Self::set_public_symbol_table(
            this,
            <Tagged<RegisteredSymbolTable>>::from_tagged_read_only(roots.empty_symbol_table()),
        );
        Self::set_api_symbol_table(
            this,
            <Tagged<RegisteredSymbolTable>>::from_tagged_read_only(roots.empty_symbol_table()),
        );
        Self::set_api_private_symbol_table(
            this,
            <Tagged<RegisteredSymbolTable>>::from_tagged_read_only(roots.empty_symbol_table()),
        );
        Self::set_smi_string_cache(
            this,
            SmiStringCache::make(Self::isolate(this), SmiStringCache::INITIAL_SIZE).deref(),
        );
        Self::set_double_string_cache(
            this,
            DoubleStringCache::make(Self::isolate(this), DoubleStringCache::INITIAL_SIZE).deref(),
        );
        // We only need pointer identity comparisons with valid BigInts, so any
        // non-BigInt will do as initializer value.
        Self::set_cached_bigint_divisor(this, TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base));
        Self::set_next_cached_bigint_divisor(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        // Unchecked to skip failing checks since required roots are uninitialized.
        Self::set_basic_block_profiling_data(
            this,
            <Tagged<ArrayList>>::from_tagged_read_only(roots.unchecked_empty_array_list()),
        );
        // Allocate regexp caches.
        Self::set_string_split_cache(
            this,
            FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                ResultsCache::REGEXP_RESULTS_CACHE_SIZE as u32,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .deref(),
        );
        // Allocated on first use, see ensure_regexp_split_cache.
        Self::set_regexp_split_cache(this, <Tagged<FixedArray>>::from_tagged_read_only(roots.empty_fixed_array()));
        Self::set_regexp_multiple_cache(
            this,
            FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                ResultsCache::REGEXP_RESULTS_CACHE_SIZE as u32,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .deref(),
        );
        Self::set_regexp_match_global_atom_cache(
            this,
            FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                ResultsCacheMatchGlobalAtom::SIZE as u32,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .deref(),
        );
        Self::set_detached_contexts(
            this,
            <Tagged<WeakArrayList>>::from_tagged_read_only(roots.empty_weak_array_list()),
        );
        Self::set_feedback_vectors_for_profiling_tools(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        Self::set_functions_marked_for_manual_optimization(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        Self::set_functions_marked_for_disabled_eager_inlining(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        Self::set_shared_wasm_memories(
            this,
            <Tagged<WeakArrayList>>::from_tagged_read_only(roots.empty_weak_array_list()),
        );
        Self::set_locals_block_list_cache(this, roots.undefined_value().base.base);
        Self::set_wasm_canonical_rtts(
            this,
            <Tagged<WeakFixedArray>>::from_tagged_read_only(roots.empty_weak_fixed_array()),
        );
        Self::set_wasm_shared_canonical_rtts(
            this,
            <Tagged<WeakFixedArray>>::from_tagged_read_only(roots.empty_weak_fixed_array()),
        );
        Self::set_script_list(this, <Tagged<WeakArrayList>>::from_tagged_read_only(roots.empty_weak_array_list()));
        Self::set_materialized_objects(
            this,
            FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                0,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .deref(),
        );
        // Handling of script id generation is in Heap::next_script_id().
        Self::set_last_script_id(this, Smi::from_int(UnboundScript::NO_SCRIPT_ID));
        Self::set_last_debugging_id(this, Smi::from_int(DebugInfo::NO_DEBUGGING_ID));
        Self::set_last_stack_trace_id(this, Smi::zero());
        Self::set_next_template_serial_number(this, Smi::from_int(TemplateInfo::UNINITIALIZED_SERIAL_NUMBER));
        // Allocate the empty script.
        let script = DirectHandle::<Script>::from_handle(FactoryBase::<Factory>::new_script(
            factory as *mut FactoryBase<Factory>,
            DirectHandle::<Union<String, Undefined>>::from_handle_internalized_string(
                FactoryBase::<Factory>::empty_string(factory as *mut FactoryBase<Factory>),
            ),
            ScriptEventType::Create,
        ));
        Script::set_type(script.arrow().arrow().arrow(), ScriptType::Native);
        // This is used for exceptions thrown with no stack frames. Such exceptions
        // can be shared everywhere.
        Script::set_origin_options(
            script.arrow().arrow().arrow(),
            ScriptOriginOptions::with_is_shared_cross_origin(true, false, false, false),
        );
        Self::set_empty_script(this, script.deref());
        // Protectors
        Self::set_array_buffer_detaching_protector(this, Factory::new_protector(factory).deref());
        Self::set_array_buffer_mutable_protector(this, Factory::new_protector(factory).deref());
        Self::set_array_iterator_protector(this, Factory::new_protector(factory).deref());
        Self::set_array_species_protector(this, Factory::new_protector(factory).deref());
        Self::set_no_date_time_configuration_change_protector(this, Factory::new_protector(factory).deref());
        Self::set_is_concat_spreadable_protector(this, Factory::new_protector(factory).deref());
        Self::set_map_iterator_protector(this, Factory::new_protector(factory).deref());
        Self::set_no_elements_protector(this, Factory::new_protector(factory).deref());
        Self::set_mega_dom_protector(this, Factory::new_protector(factory).deref());
        Self::set_no_profiling_protector(this, Factory::new_protector(factory).deref());
        Self::set_no_undetectable_objects_protector(this, Factory::new_protector(factory).deref());
        Self::set_promise_hook_protector(this, Factory::new_protector(factory).deref());
        Self::set_promise_resolve_protector(this, Factory::new_protector(factory).deref());
        Self::set_promise_species_protector(this, Factory::new_protector(factory).deref());
        Self::set_promise_then_protector(this, Factory::new_protector(factory).deref());
        Self::set_regexp_species_protector(this, Factory::new_protector(factory).deref());
        Self::set_set_iterator_protector(this, Factory::new_protector(factory).deref());
        Self::set_string_iterator_protector(this, Factory::new_protector(factory).deref());
        Self::set_string_length_protector(this, Factory::new_protector(factory).deref());
        Self::set_string_wrapper_to_primitive_protector(this, Factory::new_protector(factory).deref());
        Self::set_number_string_not_regexp_like_protector(this, Factory::new_protector(factory).deref());
        Self::set_typed_array_species_protector(this, Factory::new_protector(factory).deref());
        Self::set_serialized_objects(this, roots.empty_fixed_array().base.base);
        Self::set_serialized_global_proxy_sizes(
            this,
            <Tagged<FixedArray>>::from_tagged_read_only(roots.empty_fixed_array()),
        );
        // Evaluate the hash values which will then be cached in the strings.
        Name::ensure_hash(
            FactoryBase::<Factory>::zero_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            )
            .arrow()
            .arrow() as *mut Name,
        );
        Name::ensure_hash(
            FactoryBase::<Factory>::one_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            )
            .arrow()
            .arrow() as *mut Name,
        );
        // Initialize builtins constants table.
        Self::set_builtins_constants_table(
            this,
            <Tagged<FixedArray>>::from_tagged_read_only(roots.empty_fixed_array()),
        );
        // Initialize descriptor cache.
        DescriptorLookupCache::clear(Isolate::descriptor_lookup_cache((*this).isolate));
        // Initialize compilation cache.
        CompilationCache::clear(Isolate::compilation_cache((*this).isolate));
        // Error.stack accessor callbacks and their SharedFunctionInfos:
        let mut function_template = ApiNatives::create_accessor_function_template_info(
            (*this).isolate,
            Some(Accessors::error_stack_getter),
            0,
            SideEffectType::HasSideEffect,
        );
        FunctionTemplateInfo::seal_and_prepare_for_promotion_to_read_only((*this).isolate, function_template);
        Self::set_error_stack_getter_fun_template(this, function_template.deref());
        function_template = ApiNatives::create_accessor_function_template_info(
            (*this).isolate,
            Some(Accessors::error_stack_setter),
            1,
            SideEffectType::HasSideEffectToReceiver,
        );
        FunctionTemplateInfo::seal_and_prepare_for_promotion_to_read_only((*this).isolate, function_template);
        Self::set_error_stack_setter_fun_template(this, function_template.deref());
        // Create internal SharedFunctionInfos.
        // Async functions:
        let mut info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncFunctionAwaitRejectClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_function_await_reject_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncFunctionAwaitResolveClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_function_await_resolve_closure_shared_fun(this, info.deref());
        // Async generators:
        let mut info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorAwaitResolveClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_await_resolve_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorAwaitRejectClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_await_reject_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorYieldWithAwaitResolveClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_yield_with_await_resolve_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorReturnResolveClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_return_resolve_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorReturnClosedResolveClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_return_closed_resolve_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorReturnClosedRejectClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_return_closed_reject_closure_shared_fun(this, info.deref());
        // AsyncIterator:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncIteratorValueUnwrap,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_iterator_value_unwrap_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncIteratorPrototypeAsyncDisposeResolveClosure,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_async_iterator_prototype_async_dispose_resolve_closure_shared_fun(this, info.deref());
        // AsyncFromSyncIterator:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncFromSyncIteratorCloseSyncAndRethrow,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_from_sync_iterator_close_sync_and_rethrow_shared_fun(this, info.deref());
        // Promises:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseCapabilityDefaultResolve,
            1,
            FunctionKind::ConciseMethod,
        );
        SharedFunctionInfo::set_native(info.arrow().arrow().arrow(), true);
        SharedFunctionInfo::set_function_map_index(
            info.arrow().arrow().arrow(),
            ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
        );
        Self::set_promise_capability_default_resolve_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseCapabilityDefaultReject,
            1,
            FunctionKind::ConciseMethod,
        );
        SharedFunctionInfo::set_native(info.arrow().arrow().arrow(), true);
        SharedFunctionInfo::set_function_map_index(
            info.arrow().arrow().arrow(),
            ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
        );
        Self::set_promise_capability_default_reject_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseGetCapabilitiesExecutor,
            2,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_get_capabilities_executor_shared_fun(this, info.deref());
        // Promises / finally:
        let mut info = create_shared_function_info(
            Self::isolate(this),
            builtin::PromiseThenFinally,
            1,
            FunctionKind::NormalFunction,
        );
        SharedFunctionInfo::set_native(info.arrow().arrow().arrow(), true);
        Self::set_promise_then_finally_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::PromiseCatchFinally,
            1,
            FunctionKind::NormalFunction,
        );
        SharedFunctionInfo::set_native(info.arrow().arrow().arrow(), true);
        Self::set_promise_catch_finally_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::PromiseValueThunkFinally,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_value_thunk_finally_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::PromiseThrowerFinally,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_thrower_finally_shared_fun(this, info.deref());
        // Promise combinators:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseAllResolveElementClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_all_resolve_element_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseAllSettledResolveElementClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_all_settled_resolve_element_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseAllSettledRejectElementClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_all_settled_reject_element_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseAnyRejectElementClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_any_reject_element_closure_shared_fun(this, info.deref());
        // ProxyRevoke:
        let mut info =
            create_shared_function_info((*this).isolate, builtin::ProxyRevoke, 0, FunctionKind::NormalFunction);
        Self::set_proxy_revoke_shared_fun(this, info.deref());
        // ShadowRealm:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::ShadowRealmImportValueFulfilled,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_shadow_realm_import_value_fulfilled_shared_fun(this, info.deref());
        // SourceTextModule:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::CallAsyncModuleFulfilled,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_source_text_module_execute_async_module_fulfilled_sfi(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::CallAsyncModuleRejected,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_source_text_module_execute_async_module_rejected_sfi(this, info.deref());
        // Array.fromAsync:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::ArrayFromAsyncIterableOnFulfilled,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_array_from_async_iterable_on_fulfilled_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::ArrayFromAsyncIterableOnRejected,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_array_from_async_iterable_on_rejected_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::ArrayFromAsyncArrayLikeOnFulfilled,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_array_from_async_array_like_on_fulfilled_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::ArrayFromAsyncArrayLikeOnRejected,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_array_from_async_array_like_on_rejected_shared_fun(this, info.deref());
        // Async Disposable Stack
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncDisposableStackOnFulfilled,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_async_disposable_stack_on_fulfilled_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncDisposableStackOnRejected,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_async_disposable_stack_on_rejected_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncDisposeFromSyncDispose,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_async_dispose_from_sync_dispose_shared_fun(this, info.deref());
        // Trusted roots:
        // TODO(saelo): these would ideally be read-only and shared, but we currently
        // don't have a trusted RO space.
        Self::set_empty_trusted_byte_array(
            this,
            TrustedByteArray::make::<Isolate>((*this).isolate, 0, AllocationType::Trusted).deref(),
        );
        Self::set_empty_trusted_fixed_array(
            this,
            TrustedFixedArray::make::<Isolate>((*this).isolate, 0, AllocationType::Trusted).deref(),
        );
        Self::set_empty_trusted_weak_fixed_array(
            this,
            TrustedWeakFixedArray::make::<Isolate>((*this).isolate, 0).deref(),
        );
        Self::set_empty_protected_fixed_array(this, ProtectedFixedArray::make::<Isolate>((*this).isolate, 0).deref());
        Self::set_empty_protected_weak_fixed_array(
            this,
            ProtectedWeakFixedArray::make::<Isolate>((*this).isolate, 0).deref(),
        );
        Self::set_empty_wasm_dispatch_table(
            this,
            Factory::new_wasm_dispatch_table(
                Isolate::factory((*this).isolate),
                0,
                WASM_FUNC_REF.base.to_canonical_value_type(),
            )
            .deref(),
        );
        Self::set_js_to_wasm_wrappers(this, Self::empty_protected_weak_fixed_array(this));
    }

    pub unsafe fn create_internal_accessor_info_objects(this: *mut Self) {
        let isolate = Self::isolate(this);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // not used
        let mut accessor_info = Accessors::make_arguments_iterator_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArgumentsIteratorAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_array_length_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayLengthAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_bound_function_length_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionLengthAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_bound_function_name_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionNameAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_function_name_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionNameAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_function_length_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionLengthAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_function_prototype_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionPrototypeAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_module_namespace_entry_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ModuleNamespaceEntryAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_string_length_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::StringLengthAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_value_unavailable_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ValueUnavailableAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_wrapped_function_length_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionLengthAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_wrapped_function_name_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionNameAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_instantiate_lazy_closure_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::InstantiateLazyClosureAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        // not used
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArgumentsIteratorAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArgumentsIteratorAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionPrototypeAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionPrototypeAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ModuleNamespaceEntryAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ModuleNamespaceEntryAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::StringLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::StringLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ValueUnavailableAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ValueUnavailableAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::InstantiateLazyClosureAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::InstantiateLazyClosureAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
    }
}
