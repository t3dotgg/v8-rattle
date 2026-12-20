// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/roots/roots-inl.h, src/roots/roots.cc, src/roots/roots.h

use crate::include::v8_internal::Internals;
use crate::src::base::bounds::is_in_range_usize;
use crate::src::base::logging::{check, cmp_eq_impl_ptr_5, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::builtins::builtins::Lt;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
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
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::string::InternalizedString;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedArgumentsMarker, TaggedArrayBoilerplateDescription, TaggedArrayListReadOnly,
    TaggedBasicBlockCountersMarker, TaggedBoolean, TaggedByteArrayReadOnly, TaggedCellReadOnly,
    TaggedClosureFeedbackCellArray, TaggedContextCell, TaggedDescriptorArrayReadOnly, TaggedEnumCache,
    TaggedExceptionHoleReadOnly, TaggedFalse, TaggedFeedbackCell, TaggedFeedbackMetadata, TaggedFixedArrayReadOnly,
    TaggedHashSeedWrapper, TaggedHashTableHole, TaggedHeapNumberReadOnly, TaggedHeapObject, TaggedInterceptorInfo,
    TaggedInternalizedString, TaggedMapReadOnly, TaggedNameDictionaryReadOnly, TaggedNullReadOnly,
    TaggedNumberDictionaryReadOnly, TaggedObject, TaggedObjectBoilerplateDescription, TaggedOptimizedOut,
    TaggedOrderedHashMap, TaggedOrderedHashSet, TaggedOrderedNameDictionary, TaggedPromiseHole, TaggedPropertyArray,
    TaggedPropertyCellHole, TaggedRegisteredSymbolTable, TaggedScopeInfoReadOnly, TaggedSelfReferenceMarker,
    TaggedStaleRegister, TaggedStringReadOnly, TaggedSwissNameDictionary, TaggedSymbol, TaggedTdzHole,
    TaggedTerminationException, TaggedTheHoleReadOnly, TaggedTrue, TaggedUndefinedReadOnly, TaggedUninitializedHole,
    TaggedWasmNull, TaggedWeakArrayListReadOnly, TaggedWeakFixedArrayReadOnly,
};
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitorVtable, SyncTag};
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
    kempty_string,
    kprototype_string,
    kname_string,
    klength_string,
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
    kenumerable_string,
    kconfigurable_string,
    kvalue_string,
    kwritable_string,
    kadoptText_string,
    kapproximatelySign_string,
    kbaseName_string,
    kaccounting_string,
    kbreakType_string,
    kcalendars_string,
    kcardinal_string,
    kcaseFirst_string,
    kceil_string,
    kcompare_string,
    kcollation_string,
    kcollations_string,
    kcompact_string,
    kcompactDisplay_string,
    kcurrency_string,
    kcurrencyDisplay_string,
    kcurrencySign_string,
    kdateStyle_string,
    kdateTimeField_string,
    kdayPeriod_string,
    kdaysDisplay_string,
    kdecimal_string,
    kdialect_string,
    kdigital_string,
    kendRange_string,
    kengineering_string,
    kexceptZero_string,
    kexpand_string,
    kexponentInteger_string,
    kexponentMinusSign_string,
    kexponentSeparator_string,
    kfallback_string,
    kfirst_string,
    kfirstDay_string,
    kfirstDayOfWeek_string,
    kfloor_string,
    kformat_string,
    kformatMatcher_string,
    kfraction_string,
    kfractionalDigits_string,
    kfractionalSecond_string,
    kfull_string,
    kgranularity_string,
    kgrapheme_string,
    kgroup_string,
    kh11_string,
    kh12_string,
    kh23_string,
    kh24_string,
    khalfCeil_string,
    khalfEven_string,
    khalfExpand_string,
    khalfFloor_string,
    khalfTrunc_string,
    khour12_string,
    khourCycle_string,
    khourCycles_string,
    khoursDisplay_string,
    kideo_string,
    kignorePunctuation_string,
    Invalid_Date_string,
    kinteger_string,
    kisWordLike_string,
    kkana_string,
    klanguage_string,
    klanguageDisplay_string,
    klessPrecision_string,
    kletter_string,
    klist_string,
    kliteral_string,
    klocale_string,
    klocaleMatcher_string,
    kloose_string,
    klower_string,
    kltr_string,
    kmaximumFractionDigits_string,
    kmaximumSignificantDigits_string,
    kmicrosecondsDisplay_string,
    kmillisecondsDisplay_string,
    kmin2_string,
    kminimalDays_string,
    kminimumFractionDigits_string,
    kminimumIntegerDigits_string,
    kminimumSignificantDigits_string,
    kminus_0,
    kminusSign_string,
    kminutesDisplay_string,
    kmonthsDisplay_string,
    kmorePrecision_string,
    knan_string,
    knanosecondsDisplay_string,
    knarrowSymbol_string,
    knegative_string,
    knever_string,
    knone_string,
    knotation_string,
    knormal_string,
    knumberingSystem_string,
    knumberingSystems_string,
    knumeric_string,
    kordinal_string,
    kpercentSign_string,
    kplusSign_string,
    kquarter_string,
    kregion_string,
    krelatedYear_string,
    kroundingPriority_string,
    krtl_string,
    kscientific_string,
    ksecondsDisplay_string,
    ksegment_string,
    SegmentIterator_string,
    Segments_string,
    ksensitivity_string,
    ksep_string,
    kshared_string,
    ksignDisplay_string,
    kstandard_string,
    kstartRange_string,
    kstrict_string,
    kstripIfInteger_string,
    kstyle_string,
    kterm_string,
    ktextInfo_string,
    ktimeStyle_string,
    ktimeZones_string,
    ktrailingZeroDisplay_string,
    ktrunc_string,
    ktwo_digit_string,
    ktype_string,
    kunknown_string,
    kupper_string,
    kusage_string,
    kuseGrouping_string,
    kunitDisplay_string,
    kvariants_string,
    kweekday_string,
    kweekend_string,
    kweeksDisplay_string,
    kweekInfo_string,
    kyearName_string,
    kyearsDisplay_string,
    kascii_nul_string,
    kascii_soh_string,
    kascii_stx_string,
    kascii_etx_string,
    kascii_eot_string,
    kascii_enq_string,
    kascii_ack_string,
    kascii_bel_string,
    kascii_bs_string,
    kascii_ht_string,
    kascii_lf_string,
    kascii_vt_string,
    kascii_ff_string,
    kascii_cr_string,
    kascii_so_string,
    kascii_si_string,
    kascii_dle_string,
    kascii_dc1_string,
    kascii_dc2_string,
    kascii_dc3_string,
    kascii_dc4_string,
    kascii_nak_string,
    kascii_syn_string,
    kascii_etb_string,
    kascii_can_string,
    kascii_em_string,
    kascii_sub_string,
    kascii_esc_string,
    kascii_fs_string,
    kascii_gs_string,
    kascii_rs_string,
    kascii_us_string,
    kspace_string,
    kexclamation_mark_string,
    kdouble_quotes_string,
    khash_string,
    kdollar_string,
    kpercent_sign_string,
    kampersand_string,
    ksingle_quote_string,
    kopen_parenthesis_string,
    kclose_parenthesis_string,
    kasterisk_string,
    kplus_string,
    kcomma_string,
    kminus_string,
    kdot_string,
    kslash_string,
    kzero_string,
    kone_string,
    ktwo_string,
    kthree_string,
    kfour_string,
    kfive_string,
    ksix_string,
    kseven_string,
    keight_string,
    knine_string,
    kcolon_string,
    ksemicolon_string,
    kless_than_string,
    kequals_string,
    kgreater_than_string,
    kquestion_mark_string,
    kat_sign_string,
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
    kopen_bracket_string,
    kbackslash_string,
    kclose_bracket_string,
    kcaret_string,
    kunderscore_string,
    kbacktick_string,
    ka_string,
    kb_string,
    kc_string,
    kd_string,
    ke_string,
    kf_string,
    kg_string,
    kh_string,
    ki_string,
    kj_string,
    kk_string,
    kl_string,
    km_string,
    kn_string,
    ko_string,
    kp_string,
    kq_string,
    kr_string,
    ks_string,
    kt_string,
    ku_string,
    kv_string,
    kw_string,
    kx_string,
    ky_string,
    kz_string,
    kopen_brace_string,
    kpipe_string,
    kclose_brace_string,
    ktilde_string,
    kascii_del_string,
    klatin1_80_string,
    klatin1_81_string,
    klatin1_82_string,
    klatin1_83_string,
    klatin1_84_string,
    klatin1_85_string,
    klatin1_86_string,
    klatin1_87_string,
    klatin1_88_string,
    klatin1_89_string,
    klatin1_8a_string,
    klatin1_8b_string,
    klatin1_8c_string,
    klatin1_8d_string,
    klatin1_8e_string,
    klatin1_8f_string,
    klatin1_90_string,
    klatin1_91_string,
    klatin1_92_string,
    klatin1_93_string,
    klatin1_94_string,
    klatin1_95_string,
    klatin1_96_string,
    klatin1_97_string,
    klatin1_98_string,
    klatin1_99_string,
    klatin1_9a_string,
    klatin1_9b_string,
    klatin1_9c_string,
    klatin1_9d_string,
    klatin1_9e_string,
    klatin1_9f_string,
    klatin1_a0_string,
    klatin1_a1_string,
    klatin1_a2_string,
    klatin1_a3_string,
    klatin1_a4_string,
    klatin1_a5_string,
    klatin1_a6_string,
    klatin1_a7_string,
    klatin1_a8_string,
    klatin1_a9_string,
    klatin1_aa_string,
    klatin1_ab_string,
    klatin1_ac_string,
    klatin1_ad_string,
    klatin1_ae_string,
    klatin1_af_string,
    klatin1_b0_string,
    klatin1_b1_string,
    klatin1_b2_string,
    klatin1_b3_string,
    klatin1_b4_string,
    klatin1_b5_string,
    klatin1_b6_string,
    klatin1_b7_string,
    klatin1_b8_string,
    klatin1_b9_string,
    klatin1_ba_string,
    klatin1_bb_string,
    klatin1_bc_string,
    klatin1_bd_string,
    klatin1_be_string,
    klatin1_bf_string,
    klatin1_c0_string,
    klatin1_c1_string,
    klatin1_c2_string,
    klatin1_c3_string,
    klatin1_c4_string,
    klatin1_c5_string,
    klatin1_c6_string,
    klatin1_c7_string,
    klatin1_c8_string,
    klatin1_c9_string,
    klatin1_ca_string,
    klatin1_cb_string,
    klatin1_cc_string,
    klatin1_cd_string,
    klatin1_ce_string,
    klatin1_cf_string,
    klatin1_d0_string,
    klatin1_d1_string,
    klatin1_d2_string,
    klatin1_d3_string,
    klatin1_d4_string,
    klatin1_d5_string,
    klatin1_d6_string,
    klatin1_d7_string,
    klatin1_d8_string,
    klatin1_d9_string,
    klatin1_da_string,
    klatin1_db_string,
    klatin1_dc_string,
    klatin1_dd_string,
    klatin1_de_string,
    klatin1_df_string,
    klatin1_e0_string,
    klatin1_e1_string,
    klatin1_e2_string,
    klatin1_e3_string,
    klatin1_e4_string,
    klatin1_e5_string,
    klatin1_e6_string,
    klatin1_e7_string,
    klatin1_e8_string,
    klatin1_e9_string,
    klatin1_ea_string,
    klatin1_eb_string,
    klatin1_ec_string,
    klatin1_ed_string,
    klatin1_ee_string,
    klatin1_ef_string,
    klatin1_f0_string,
    klatin1_f1_string,
    klatin1_f2_string,
    klatin1_f3_string,
    klatin1_f4_string,
    klatin1_f5_string,
    klatin1_f6_string,
    klatin1_f7_string,
    klatin1_f8_string,
    klatin1_f9_string,
    klatin1_fa_string,
    klatin1_fb_string,
    klatin1_fc_string,
    klatin1_fd_string,
    klatin1_fe_string,
    klatin1_ff_string,
    kadd_string,
    AggregateError_string,
    kalphabet_string,
    kalways_string,
    kanonymous_string,
    kapply_string,
    Arguments_string,
    karguments_string,
    karguments_to_string,
    Array_string,
    karray_to_string,
    ArrayBuffer_string,
    ArrayIterator_string,
    kas_string,
    kassert_string,
    kasync_string,
    kauto_string,
    BigInt64Array_string,
    BigInt_string,
    kbigint_string,
    BigUint64Array_string,
    kbind_string,
    kblank_string,
    Boolean_string,
    kboolean_string,
    kboolean_to_string,
    kbound__string,
    kbuffer_string,
    kbyte_length_string,
    kbyte_offset_string,
    kcalendar_string,
    kcalendarId_string,
    kcalendarName_string,
    kcallee_string,
    kcaller_string,
    kcause_string,
    kcharacter_string,
    kcode_string,
    kcolumn_string,
    CompileError_string,
    kcomputed_string,
    kconjunction_string,
    kconsole_string,
    kconstrain_string,
    kconstruct_string,
    kcurrent_string,
    Date_string,
    kdate_to_string,
    kdateAdd_string,
    kdateFromFields_string,
    kdateUntil_string,
    kday_string,
    kdayOfWeek_string,
    kdayOfYear_string,
    kdays_string,
    kdaysInMonth_string,
    kdaysInWeek_string,
    kdaysInYear_string,
    kdefault_string,
    kdefer_string,
    Deferred_Module_string,
    kdefineProperty_string,
    kdeleteProperty_string,
    kdetached_string,
    kdirection_string,
    kdisambiguation_string,
    kdisjunction_string,
    kdisposed_string,
    kdone_string,
    kdot_brand_string,
    kdot_catch_string,
    kdot_default_string,
    kdot_for_string,
    kdot_generator_object_string,
    kdot_home_object_string,
    kdot_new_target_string,
    kdot_repl_result_string,
    kdot_result_string,
    kdot_static_home_object_string,
    kdot_switch_tag_string,
    kdot_this_function_string,
    kdotAll_string,
    kelement_string,
    kepochMilliseconds_string,
    kepochNanoseconds_string,
    kera_string,
    keraYear_string,
    Error_string,
    kerror_string,
    kerror_to_string,
    kerrors_string,
    keval_string,
    EvalError_string,
    kexception_string,
    kexec_string,
    kfalse_string,
    kfields_string,
    FinalizationRegistry_string,
    kflags_string,
    Float16Array_string,
    Float32Array_string,
    Float64Array_string,
    kfractionalSecondDigits_string,
    kfrom_string,
    kfunction_native_code_string,
    Function_prototype_apply_string,
    Function_prototype_call_string,
    Function_string,
    kfunction_string,
    kfunction_to_string,
    Generator_string,
    kget_space_string,
    kget_string,
    kgetOffsetNanosecondsFor_string,
    kgetOwnPropertyDescriptor_string,
    kgetPossibleInstantsFor_string,
    kgetPrototypeOf_string,
    kgetTimeZoneTransition_string,
    kglobal_string,
    kglobalThis_string,
    kgroups_string,
    kgrowable_string,
    khas_string,
    khasIndices_string,
    khour_string,
    khours_string,
    khoursInDay_string,
    kid_string,
    kignoreCase_string,
    killegal_access_string,
    killegal_argument_string,
    kimmutable_string,
    kindex_string,
    kindices_string,
    Infinity_string,
    kinfinity_string,
    kinLeapYear_string,
    kinput_string,
    kinstance_members_initializer_string,
    Int16Array_string,
    Int32Array_string,
    Int8Array_string,
    kisExtensible_string,
    kiso8601_string,
    kisoDay_string,
    kisoHour_string,
    kisoMicrosecond_string,
    kisoMillisecond_string,
    kisoMinute_string,
    kisoMonth_string,
    kisoNanosecond_string,
    kisoSecond_string,
    kisoYear_string,
    Iterator_string,
    kjsMemoryEstimate_string,
    kjsMemoryRange_string,
    kkeys_string,
    klargestUnit_string,
    klast_chunk_handling_string,
    klastIndex_string,
    klet_string,
    kline_string,
    klinear_string,
    LinkError_string,
    klong_string,
    Map_string,
    MapIterator_string,
    kmax_byte_length_string,
    kmedium_string,
    kmergeFields_string,
    kmessage_string,
    kmeta_string,
    kmicrosecond_string,
    kmicroseconds_string,
    kmillisecond_string,
    kmilliseconds_string,
    kminus_Infinity_string,
    kminute_string,
    kminutes_string,
    Module_string,
    kmonth_string,
    kmonthCode_string,
    kmonthDayFromFields_string,
    kmonths_string,
    kmonthsInYear_string,
    kmultiline_string,
    NaN_string,
    knanosecond_string,
    knanoseconds_string,
    knarrow_string,
    knative_string,
    NFC_string,
    NFD_string,
    NFKC_string,
    NFKD_string,
    knot_equal_string,
    knull_string,
    knull_to_string,
    Number_string,
    knumber_string,
    knumber_to_string,
    Object_prototype_string,
    Object_string,
    kobject_string,
    kobject_to_string,
    koffset_string,
    koffsetNanoseconds_string,
    kok_string,
    kother_string,
    koverflow_string,
    kownKeys_string,
    kpercent_string,
    kplainDate_string,
    kplainTime_string,
    kposition_string,
    kpreventExtensions_string,
    kprivate_constructor_string,
    Promise_string,
    kpromise_string,
    kproto_string,
    kproxy_string,
    Proxy_string,
    kquery_colon_string,
    RangeError_string,
    kraw_json_string,
    kraw_string,
    kread_string,
    ReferenceError_string,
    ReflectGet_string,
    ReflectHas_string,
    RegExp_string,
    kregexp_to_string,
    kreject_string,
    krelativeTo_string,
    kresizable_string,
    ResizableArrayBuffer_string,
    kreturn_string,
    krevoke_string,
    kroundingIncrement_string,
    kroundingMode_string,
    RuntimeError_string,
    Script_string,
    kscript_string,
    ksecond_string,
    kseconds_string,
    ksentence_string,
    kset_space_string,
    Set_string,
    kset_string,
    SetIterator_string,
    ksetPrototypeOf_string,
    ShadowRealm_string,
    SharedArrayBuffer_string,
    kshort_string,
    ksign_string,
    ksize_string,
    ksmallestUnit_string,
    ksource_string,
    ksourceText_string,
    kstack_string,
    kstackTraceLimit_string,
    kstatic_initializer_string,
    ksticky_string,
    String_string,
    kstring_string,
    kstring_to_string,
    ksuppressed_string,
    SuppressedError_string,
    SuspendError_string,
    Symbol_iterator_string,
    Symbol_match_all_string,
    Symbol_replace_string,
    ksymbol_species_string,
    Symbol_species_string,
    Symbol_split_string,
    Symbol_string,
    ksymbol_string,
    SyntaxError_string,
    ktarget_string,
    kthis_string,
    kthrow_string,
    ktimed_out_string,
    ktimeZone_string,
    ktimeZoneId_string,
    ktimeZoneName_string,
    ktoJSON_string,
    ktoString_string,
    ktotal_string,
    ktrue_string,
    TypedArrayLength_string,
    TypeError_string,
    Uint16Array_string,
    Uint32Array_string,
    Uint8Array_string,
    Uint8ClampedArray_string,
    kundefined_string,
    kundefined_to_string,
    kunicode_string,
    kunicodeSets_string,
    kunit_string,
    URIError_string,
    UTC_string,
    WeakMap_string,
    WeakRef_string,
    WeakSet_string,
    WebAssemblyException_string,
    WebAssemblyModule_string,
    kweek_string,
    kweekOfYear_string,
    kweeks_string,
    kwith_string,
    kword_string,
    kwritten_string,
    kyear_string,
    kyearMonthFromFields_string,
    kyearOfWeek_string,
    kyears_string,
    knot_mapped_symbol,
    kuninitialized_symbol,
    kmegamorphic_symbol,
    kelements_transition_symbol,
    kmega_dom_symbol,
    karray_buffer_wasm_memory_symbol,
    kcall_site_info_symbol,
    kclass_fields_symbol,
    kclass_positions_symbol,
    kdetached_symbol,
    kerror_end_pos_symbol,
    kerror_message_symbol,
    kerror_script_symbol,
    kerror_stack_symbol,
    kerror_start_pos_symbol,
    kfrozen_symbol,
    kinterpreter_trampoline_symbol,
    knative_context_index_symbol,
    knonextensible_symbol,
    kpromise_debug_message_symbol,
    kpromise_forwarding_handler_symbol,
    kpromise_handled_by_symbol,
    kpromise_awaited_by_symbol,
    kregexp_result_regexp_input_symbol,
    kregexp_result_regexp_last_index_symbol,
    ksealed_symbol,
    ktemplate_literal_function_literal_id_symbol,
    ktemplate_literal_slot_id_symbol,
    kwasm_cross_instance_call_symbol,
    kwasm_exception_tag_symbol,
    kwasm_exception_values_symbol,
    kwasm_uncatchable_symbol,
    kwasm_debug_proxy_cache_symbol,
    kwasm_debug_proxy_names_symbol,
    kasync_iterator_symbol,
    kintl_fallback_symbol,
    kmatch_symbol,
    ksearch_symbol,
    kunscopables_symbol,
    kdispose_symbol,
    kasync_dispose_symbol,
    khas_instance_symbol,
    kto_string_tag_symbol,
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
    kconstructor_string,
    knext_string,
    kresolve_string,
    kthen_string,
    kvalueOf_string,
    kiterator_symbol,
    kmatch_all_symbol,
    kreplace_symbol,
    kspecies_symbol,
    ksplit_symbol,
    kto_primitive_symbol,
    kis_concat_spreadable_symbol,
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
    pub const FirstRoot: Self = Self::UndefinedValue;

    pub const LastRoot: Self = Self::InterpreterEntryReturnPCOffset;

    pub const ReadOnlyRootsCount: Self = Self::ArgumentsIteratorAccessor;

    pub const ImmortalImmovableRootsCount: Self = Self::SmiStringCache;

    pub const FirstReadOnlyRoot: Self = Self::UndefinedValue;

    pub const LastReadOnlyRoot: Self = Self::CppGCManagedBaseMap;

    pub const FirstHeapNumberRoot: Self = Self::NanValue;

    pub const LastHeapNumberRoot: Self = Self::SmiMaxValuePlusOne;

    /// Keep this in sync with the first map allocated by
    /// Heap::create_late_read_only_js_receiver_maps.
    pub const FirstJSReceiverMapRoot: Self = Self::JSMessageObjectMap;

    pub const SingleCharacterStringRootsCount: Self = Self::kh23_string;

    pub const FirstSingleCharacterString: Self = Self::kascii_nul_string;

    pub const LastSingleCharacterString: Self = Self::klatin1_ff_string;

    /// Use for fast protector update checks
    pub const FirstNameForProtector: Self = Self::kconstructor_string;

    pub const NameForProtectorCount: Self = Self::FixedDoubleArrayMap;

    pub const LastNameForProtector: Self = Self::kis_concat_spreadable_symbol;

    pub const TrustedObjectMapRootsCount: Self = Self::EmptyFixedArray;

    pub const FirstTrustedObjectMap: Self = Self::AtomRegExpDataMap;

    pub const LastTrustedObjectMap: Self = Self::UncompiledDataWithPreparseDataAndJobMap;

    pub const SerializableTrustedObjectMapRootsCount: Self = Self::kname_string;

    pub const FirstSerializableTrustedObjectMap: Self = Self::BytecodeArrayMap;

    pub const LastSerializableTrustedObjectMap: Self = Self::UncompiledDataWithPreparseDataAndJobMap;

    /// The strong roots visited by the garbage collector (not including read-only
    /// roots).
    pub const MutableRootsCount: Self = Self::ProtectedFixedArrayMap;

    pub const FirstStrongRoot: Self = Self::ArgumentsIteratorAccessor;

    pub const LastStrongRoot: Self = Self::ErrorStackSetterSharedFun;

    /// All of the strong roots plus the read-only roots.
    pub const FirstStrongOrReadOnlyRoot: Self = Self::UndefinedValue;

    pub const LastStrongOrReadOnlyRoot: Self = Self::ErrorStackSetterSharedFun;

    /// All immortal immovable roots including read only ones.
    pub const FirstImmortalImmovableRoot: Self = Self::UndefinedValue;

    pub const LastImmortalImmovableRoot: Self = Self::EmptyWasmDispatchTable;

    pub const FirstSmiRoot: Self = Self::LastScriptId;

    pub const LastSmiRoot: Self = Self::InterpreterEntryReturnPCOffset;

    pub const FirstBuiltinWithSfiRoot: Self = Self::ProxyRevokeSharedFun;

    pub const LastBuiltinWithSfiRoot: Self = Self::AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun;
}

impl RootIndex {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn root_index(number: u16) -> Self {
        if !matches!(number, 0..=1146) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

// clang-format on
const _: () = assert!(RootIndex::FirstSingleCharacterString as u16 == RootIndex::kascii_nul_string as u16);

const _: () = assert!(RootIndex::LastSingleCharacterString as u16 == RootIndex::klatin1_ff_string as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::kconstructor_string as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::kis_concat_spreadable_symbol as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::kiterator_symbol as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::kmatch_all_symbol as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::knext_string as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::kreplace_symbol as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::kresolve_string as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::kspecies_symbol as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::ksplit_symbol as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::kthen_string as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::kto_primitive_symbol as u16);

const _: () = assert!(RootIndex::FirstNameForProtector as u16 <= RootIndex::kvalueOf_string as u16);

const _: () = assert!(RootIndex::kconstructor_string as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::kis_concat_spreadable_symbol as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::kiterator_symbol as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::kmatch_all_symbol as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::knext_string as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::kreplace_symbol as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::kresolve_string as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::kspecies_symbol as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::ksplit_symbol as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::kthen_string as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::kto_primitive_symbol as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::kvalueOf_string as u16 <= RootIndex::LastNameForProtector as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::AtomRegExpDataMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::BytecodeArrayMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::CodeMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::DebugInfoMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::AtomRegExpDataMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::BytecodeArrayMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::CodeMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::DebugInfoMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::InstructionStreamMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::InterpreterDataMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::IrRegExpDataMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::ProtectedFixedArrayMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::ProtectedWeakFixedArrayMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::RegExpDataMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::SharedFunctionInfoWrapperMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::TrustedByteArrayMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::TrustedFixedArrayMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::TrustedForeignMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::TrustedWeakFixedArrayMap as u16);

const _: () =
    assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::UncompiledDataWithPreparseDataAndJobMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::UncompiledDataWithPreparseDataMap as u16);

const _: () =
    assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::UncompiledDataWithoutPreparseDataMap as u16);

const _: () =
    assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::UncompiledDataWithoutPreparseDataWithJobMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::WasmCapiFunctionDataMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::WasmDispatchTableForImportsMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::WasmDispatchTableMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::WasmExportedFunctionDataMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::WasmImportDataMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::WasmInternalFunctionMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::WasmSuspenderObjectMap as u16);

const _: () = assert!(RootIndex::FirstTrustedObjectMap as u16 <= RootIndex::WasmTrustedInstanceDataMap as u16);

const _: () = assert!(RootIndex::InstructionStreamMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::InterpreterDataMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::IrRegExpDataMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::ProtectedFixedArrayMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::ProtectedWeakFixedArrayMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::RegExpDataMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::SharedFunctionInfoWrapperMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::TrustedByteArrayMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::TrustedFixedArrayMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::TrustedForeignMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::TrustedWeakFixedArrayMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () =
    assert!(RootIndex::UncompiledDataWithPreparseDataAndJobMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::UncompiledDataWithPreparseDataMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::UncompiledDataWithoutPreparseDataMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () =
    assert!(RootIndex::UncompiledDataWithoutPreparseDataWithJobMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::WasmCapiFunctionDataMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::WasmDispatchTableForImportsMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::WasmDispatchTableMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::WasmExportedFunctionDataMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::WasmImportDataMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::WasmInternalFunctionMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::WasmSuspenderObjectMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () = assert!(RootIndex::WasmTrustedInstanceDataMap as u16 <= RootIndex::LastTrustedObjectMap as u16);

const _: () =
    assert!(RootIndex::FirstSerializableTrustedObjectMap as u16 <= RootIndex::LastSerializableTrustedObjectMap as u16);

const _: () = assert!(RootIndex::BytecodeArrayMap as u16 <= RootIndex::LastSerializableTrustedObjectMap as u16);

const _: () = assert!(RootIndex::FirstSerializableTrustedObjectMap as u16 <= RootIndex::BytecodeArrayMap as u16);

const _: () = assert!(RootIndex::FirstSerializableTrustedObjectMap as u16 <= RootIndex::TrustedByteArrayMap as u16);

const _: () = assert!(RootIndex::FirstSerializableTrustedObjectMap as u16 <= RootIndex::TrustedFixedArrayMap as u16);

const _: () = assert!(
    RootIndex::FirstSerializableTrustedObjectMap as u16 <= RootIndex::UncompiledDataWithPreparseDataAndJobMap as u16
);

const _: () =
    assert!(RootIndex::FirstSerializableTrustedObjectMap as u16 <= RootIndex::UncompiledDataWithPreparseDataMap as u16);

const _: () = assert!(
    RootIndex::FirstSerializableTrustedObjectMap as u16 <= RootIndex::UncompiledDataWithoutPreparseDataMap as u16
);

const _: () = assert!(
    RootIndex::FirstSerializableTrustedObjectMap as u16
        <= RootIndex::UncompiledDataWithoutPreparseDataWithJobMap as u16
);

const _: () = assert!(RootIndex::TrustedByteArrayMap as u16 <= RootIndex::LastSerializableTrustedObjectMap as u16);

const _: () = assert!(RootIndex::TrustedFixedArrayMap as u16 <= RootIndex::LastSerializableTrustedObjectMap as u16);

const _: () = assert!(
    RootIndex::UncompiledDataWithPreparseDataAndJobMap as u16 <= RootIndex::LastSerializableTrustedObjectMap as u16
);

const _: () =
    assert!(RootIndex::UncompiledDataWithPreparseDataMap as u16 <= RootIndex::LastSerializableTrustedObjectMap as u16);

const _: () = assert!(
    RootIndex::UncompiledDataWithoutPreparseDataMap as u16 <= RootIndex::LastSerializableTrustedObjectMap as u16
);

const _: () = assert!(
    RootIndex::UncompiledDataWithoutPreparseDataWithJobMap as u16 <= RootIndex::LastSerializableTrustedObjectMap as u16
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
        const { assert!(RootIndex::FirstImmortalImmovableRoot as i32 == 0) };
        root_index as u32 <= RootIndex::LastImmortalImmovableRoot as u32
    }

    #[inline]
    pub unsafe fn is_read_only(root_index: RootIndex) -> bool {
        const { assert!(RootIndex::FirstReadOnlyRoot as i32 == 0) };
        root_index as u32 <= RootIndex::LastReadOnlyRoot as u32
    }

    #[inline]
    pub unsafe fn is_in_trusted_object_map_list(root_index: RootIndex) -> bool {
        (root_index as u32).wrapping_sub(RootIndex::FirstTrustedObjectMap as u32)
            < RootIndex::TrustedObjectMapRootsCount as u32
    }

    #[inline]
    pub unsafe fn is_in_serializable_trusted_object_map_list(root_index: RootIndex) -> bool {
        (root_index as u32).wrapping_sub(RootIndex::FirstSerializableTrustedObjectMap as u32)
            < RootIndex::SerializableTrustedObjectMapRootsCount as u32
    }

    #[inline]
    pub unsafe fn single_character_string_index(c: i32) -> RootIndex {
        const { assert!(RootIndex::FirstReadOnlyRoot as i32 == 0) };
        RootIndex::root_index((RootIndex::FirstSingleCharacterString as u32).wrapping_add(c as u32) as u16)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> FullObjectSlot { FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[0]) }

    /// The read-only, strong and Smi roots as defined by these accessors are all
    /// disjoint.
    #[inline]
    pub unsafe fn read_only_roots_begin(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[0])
    }

    #[inline]
    pub unsafe fn strong_roots_begin(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[1032])
    }

    #[inline]
    pub unsafe fn strong_roots_end(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[1138])
    }

    #[inline]
    pub unsafe fn smi_roots_begin(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).roots[1138])
    }

    #[inline]
    pub unsafe fn smi_roots_end(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(
            (&raw const (*this).roots as *const usize).add(RootIndex::LastSmiRoot as usize + 1),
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
    pub const ENTRIES_COUNT: usize = RootIndex::ReadOnlyRootsCount as usize;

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

impl Lt for RootIndex {
    #[inline(always)]
    unsafe fn lt(lhs: Self, rhs: Self) -> bool { lt(lhs, rhs) }
}

#[inline(always)]
pub unsafe fn inc(index: *mut RootIndex) -> RootIndex {
    *index = RootIndex::root_index((*index as i32 + 1) as u16);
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
        *index = RootIndex::root_index(location.base.sub::<{ SLOT_DATA_SIZE_USIZE }>(first_root.base) as u16);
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
            Self::handle_at(this, RootIndex::ka_string).base.location(),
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
            Self::handle_at(this, RootIndex::kaccounting_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn add_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kadd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn adopt_text_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kadoptText_string).base.location(),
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
            Self::handle_at(this, RootIndex::kalphabet_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn always_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kalways_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ampersand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kampersand_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn anonymous_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kanonymous_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn apply_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kapply_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn approximately_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kapproximatelySign_string).base.location(),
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
            Self::handle_at(this, RootIndex::karguments_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn arguments_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::karguments_to_string).base.location(),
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
            Self::handle_at(this, RootIndex::karray_buffer_wasm_memory_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn array_list_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ArrayListMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn array_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::karray_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn as_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kas_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_ack_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_ack_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_bel_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_bel_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_bs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_bs_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_can_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_can_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_cr_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_cr_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_dc1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_dc2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_dc3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dc4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_dc4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_del_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_del_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_dle_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_dle_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_em_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_em_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_enq_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_enq_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_eot_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_eot_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_esc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_esc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_etb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_etb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_etx_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_etx_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_ff_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_ff_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_fs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_fs_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_gs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_gs_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_ht_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_ht_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_lf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_lf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_nak_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_nak_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_nul_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_nul_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_rs_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_rs_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_si_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_si_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_so_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_so_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_soh_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_soh_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_stx_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_stx_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_sub_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_sub_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_syn_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_syn_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_us_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_us_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ascii_vt_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kascii_vt_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn assert_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kassert_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn asterisk_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kasterisk_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn async_dispose_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kasync_dispose_symbol).base.location(),
        )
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
            Self::handle_at(this, RootIndex::kasync_iterator_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn async_resume_task_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::AsyncResumeTaskMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn async_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kasync_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn at_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kat_sign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn atom_regexp_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::AtomRegExpDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn auto_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kauto_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn b_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn backslash_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kbackslash_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn backtick_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kbacktick_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn base_name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kbaseName_string).base.location(),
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
            Self::handle_at(this, RootIndex::kbigint_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bind_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kbind_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn blank_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kblank_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn boolean_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::BooleanMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn boolean_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kboolean_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn boolean_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kboolean_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn bound__string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kbound__string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn break_type_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kbreakType_string).base.location(),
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
            Self::handle_at(this, RootIndex::kbuffer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn byte_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ByteArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn byte_length_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kbyte_length_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn byte_offset_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kbyte_offset_string).base.location(),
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
            Self::handle_at(this, RootIndex::kc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendar_id_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcalendarId_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendar_name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcalendarName_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendar_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcalendar_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn calendars_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcalendars_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn call_site_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CallSiteInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn call_site_info_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kcall_site_info_symbol).base.location(),
        )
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
            Self::handle_at(this, RootIndex::kcallee_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn caller_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcaller_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cardinal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcardinal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn caret_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcaret_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn case_first_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcaseFirst_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cause_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcause_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ceil_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kceil_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn character_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcharacter_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn class_boilerplate_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ClassBoilerplateMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn class_fields_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kclass_fields_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn class_positions_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ClassPositionsMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn class_positions_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kclass_positions_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn close_brace_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kclose_brace_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn close_bracket_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kclose_bracket_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn close_parenthesis_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kclose_parenthesis_string).base.location(),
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
            Self::handle_at(this, RootIndex::kcode_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn code_wrapper_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::CodeWrapperMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn collation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcollation_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn collations_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcollations_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn colon_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcolon_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn column_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcolumn_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn comma_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcomma_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn compact_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcompactDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn compact_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcompact_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn compare_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcompare_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn computed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcomputed_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn configurable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kconfigurable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn conjunction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kconjunction_string).base.location(),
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
            Self::handle_at(this, RootIndex::kconsole_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn constrain_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kconstrain_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn construct_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kconstruct_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn constructor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kconstructor_string).base.location(),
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
            Self::handle_at(this, RootIndex::kcurrencyDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn currency_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcurrencySign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn currency_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcurrency_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn current_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kcurrent_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn d_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_add_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdateAdd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_from_fields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdateFromFields_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_style_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdateStyle_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_time_field_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdateTimeField_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_until_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdateUntil_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn date_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdate_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn day_of_week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdayOfWeek_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn day_of_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdayOfYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn day_period_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdayPeriod_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn day_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kday_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdaysDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_in_month_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdaysInMonth_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_in_week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdaysInWeek_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_in_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdaysInYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn days_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdays_string).base.location(),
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
            Self::handle_at(this, RootIndex::kdecimal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn default_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdefault_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn defer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdefer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn define_property_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdefineProperty_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn delete_property_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdeleteProperty_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn descriptor_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::DescriptorArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn detached_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdetached_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn detached_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kdetached_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn dialect_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdialect_string).base.location(),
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
            Self::handle_at(this, RootIndex::kdigital_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn direction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdirection_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn disambiguation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdisambiguation_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn disjunction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdisjunction_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dispose_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kdispose_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn disposed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdisposed_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dollar_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdollar_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn done_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdone_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_all_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdotAll_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_brand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_brand_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_catch_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_catch_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_default_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_default_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_for_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_for_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_generator_object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_generator_object_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_home_object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_home_object_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_new_target_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_new_target_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_repl_result_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_repl_result_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_result_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_result_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_static_home_object_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_static_home_object_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_switch_tag_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_switch_tag_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn dot_this_function_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdot_this_function_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn double_quotes_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kdouble_quotes_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn double_string_cache_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::DoubleStringCacheMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn e_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ke_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn eight_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::keight_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn element_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kelement_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn elements_transition_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kelements_transition_symbol).base.location(),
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
            Self::handle_at(this, RootIndex::kempty_string).base.location(),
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
            Self::handle_at(this, RootIndex::kendRange_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn engineering_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kengineering_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn enum_cache_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::EnumCacheMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn enumerable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kenumerable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ephemeron_hash_table_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::EphemeronHashTableMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn epoch_milliseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kepochMilliseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn epoch_nanoseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kepochNanoseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn equals_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kequals_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn era_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::keraYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn era_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kera_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_end_pos_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kerror_end_pos_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_message_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kerror_message_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_script_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kerror_script_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_stack_data_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ErrorStackDataMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn error_stack_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kerror_stack_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn error_start_pos_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kerror_start_pos_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kerror_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn error_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kerror_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn errors_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kerrors_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn eval_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::keval_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn except_zero_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kexceptZero_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exception(this: *mut Self) -> Handle<ReadOnly<ExceptionHole>> {
        Handle::<ReadOnly<ExceptionHole>>::with_location(Self::handle_at(this, RootIndex::Exception).base.location())
    }

    #[inline(always)]
    pub unsafe fn exception_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kexception_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exclamation_mark_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kexclamation_mark_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exec_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kexec_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn expand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kexpand_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exponent_integer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kexponentInteger_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exponent_minus_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kexponentMinusSign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn exponent_separator_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kexponentSeparator_string).base.location(),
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
            Self::handle_at(this, RootIndex::kf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fallback_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfallback_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn false_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfalse_string).base.location(),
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
            Self::handle_at(this, RootIndex::kfields_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn first_day_of_week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfirstDayOfWeek_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn first_day_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfirstDay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn first_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfirst_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn five_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfive_string).base.location(),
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
            Self::handle_at(this, RootIndex::kflags_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn floor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfloor_string).base.location(),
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
            Self::handle_at(this, RootIndex::kformatMatcher_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn format_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kformat_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn four_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfour_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fraction_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfraction_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fractional_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfractionalDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fractional_second_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfractionalSecondDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn fractional_second_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfractionalSecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn free_space_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::FreeSpaceMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn from_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfrom_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn frozen_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kfrozen_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn full_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfull_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_native_code_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfunction_native_code_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn function_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kfunction_string).base.location(),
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
            Self::handle_at(this, RootIndex::kfunction_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn g_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kg_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_offset_nanoseconds_for_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kgetOffsetNanosecondsFor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_own_property_descriptor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kgetOwnPropertyDescriptor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_possible_instants_for_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kgetPossibleInstantsFor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_prototype_of_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kgetPrototypeOf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_time_zone_transition_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kgetTimeZoneTransition_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_space_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kget_space_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn get_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kget_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn global_this_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kglobalThis_string).base.location(),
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
            Self::handle_at(this, RootIndex::kglobal_string).base.location(),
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
            Self::handle_at(this, RootIndex::kgranularity_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn grapheme_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kgrapheme_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn greater_than_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kgreater_than_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn group_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kgroup_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn groups_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kgroups_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn growable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kgrowable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h11_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kh11_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h12_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kh12_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h23_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kh23_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h24_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kh24_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn h_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kh_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn half_ceil_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khalfCeil_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn half_even_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khalfEven_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn half_expand_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khalfExpand_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn half_floor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khalfFloor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn half_trunc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khalfTrunc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn has_indices_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khasIndices_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn has_instance_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::khas_instance_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn has_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khas_string).base.location(),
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
            Self::handle_at(this, RootIndex::khash_string).base.location(),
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
            Self::handle_at(this, RootIndex::khour12_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hour_cycle_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khourCycle_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hour_cycles_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khourCycles_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hour_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khour_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hours_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khoursDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hours_in_day_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khoursInDay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn hours_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::khours_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn i_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ki_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn id_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kid_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ideo_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kideo_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ignore_case_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kignoreCase_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ignore_punctuation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kignorePunctuation_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn illegal_access_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::killegal_access_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn illegal_argument_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::killegal_argument_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn immutable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kimmutable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn in_leap_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kinLeapYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn index_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kindex_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn indices_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kindices_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn infinity_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kinfinity_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn infinity_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(Self::handle_at(this, RootIndex::InfinityValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn input_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kinput_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn instance_members_initializer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kinstance_members_initializer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn instruction_stream_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::InstructionStreamMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn integer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kinteger_string).base.location(),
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
            Self::handle_at(this, RootIndex::kinterpreter_trampoline_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn intl_fallback_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kintl_fallback_symbol).base.location(),
        )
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
            Self::handle_at(this, RootIndex::kisExtensible_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn is_word_like_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kisWordLike_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn is_concat_spreadable_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kis_concat_spreadable_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso8601_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kiso8601_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_day_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kisoDay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_hour_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kisoHour_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_microsecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kisoMicrosecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_millisecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kisoMillisecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_minute_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kisoMinute_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_month_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kisoMonth_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_nanosecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kisoNanosecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_second_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kisoSecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iso_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kisoYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn iterator_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kiterator_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn j_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kj_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn js_memory_estimate_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kjsMemoryEstimate_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn js_memory_range_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kjsMemoryRange_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn k_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kk_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn kana_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kkana_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn keys_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kkeys_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn l_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kl_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn language_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klanguageDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn language_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klanguage_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn largest_unit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klargestUnit_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn last_index_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klastIndex_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn last_chunk_handling_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klast_chunk_handling_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_80_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_80_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_81_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_81_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_82_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_82_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_83_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_83_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_84_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_84_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_85_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_85_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_86_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_86_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_87_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_87_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_88_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_88_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_89_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_89_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8a_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_8a_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8b_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_8b_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8c_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_8c_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8d_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_8d_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8e_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_8e_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_8f_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_8f_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_90_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_90_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_91_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_91_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_92_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_92_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_93_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_93_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_94_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_94_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_95_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_95_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_96_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_96_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_97_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_97_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_98_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_98_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_99_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_99_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9a_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_9a_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9b_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_9b_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9c_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_9c_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9d_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_9d_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9e_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_9e_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_9f_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_9f_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_a0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_a1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_a2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_a3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_a4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_a5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_a6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_a7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_a8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_a9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_a9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_aa_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_aa_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ab_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ab_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ac_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ac_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ad_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ad_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ae_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ae_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_af_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_af_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_b0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_b1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_b2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_b3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_b4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_b5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_b6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_b7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_b8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_b9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_b9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ba_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ba_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_bb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_bc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_bd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_be_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_be_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_bf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_bf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_c0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_c1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_c2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_c3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_c4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_c5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_c6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_c7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_c8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_c9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_c9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ca_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ca_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_cb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_cc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_cd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ce_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ce_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_cf_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_cf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_d0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_d1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_d2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_d3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_d4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_d5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_d6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_d7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_d8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_d9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_d9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_da_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_da_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_db_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_db_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_dc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_dc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_dd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_dd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_de_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_de_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_df_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_df_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_e0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_e1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_e2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_e3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_e4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_e5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_e6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_e7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_e8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_e9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_e9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ea_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ea_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_eb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_eb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ec_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ec_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ed_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ee_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ee_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ef_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ef_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f0_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_f0_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f1_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_f1_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_f2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f3_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_f3_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f4_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_f4_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f5_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_f5_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f6_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_f6_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f7_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_f7_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f8_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_f8_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_f9_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_f9_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fa_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_fa_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fb_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_fb_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_fc_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fd_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_fd_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_fe_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_fe_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn latin1_ff_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klatin1_ff_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn length_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klength_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn less_precision_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klessPrecision_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn less_than_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kless_than_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn let_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klet_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn letter_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kletter_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn line_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kline_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn linear_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klinear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn list_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klist_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn literal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kliteral_string).base.location(),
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
            Self::handle_at(this, RootIndex::klocaleMatcher_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn locale_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klocale_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn long_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klong_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn loose_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kloose_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn lower_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::klower_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ltr_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kltr_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn m_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::km_string).base.location(),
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
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kmatch_all_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn match_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kmatch_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn max_byte_length_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmax_byte_length_string).base.location(),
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
            Self::handle_at(this, RootIndex::kmaximumFractionDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn maximum_significant_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmaximumSignificantDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn medium_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmedium_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn mega_dom_handler_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::MegaDomHandlerMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn mega_dom_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kmega_dom_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn megamorphic_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kmegamorphic_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn merge_fields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmergeFields_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn message_object_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::JSMessageObjectMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn message_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmessage_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn meta_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::MetaMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn meta_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmeta_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn microsecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmicrosecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn microseconds_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmicrosecondsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn microseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmicroseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn millisecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmillisecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn milliseconds_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmillisecondsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn milliseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmilliseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn min2_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmin2_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimal_days_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kminimalDays_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimum_fraction_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kminimumFractionDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimum_integer_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kminimumIntegerDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minimum_significant_digits_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kminimumSignificantDigits_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kminusSign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_0(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kminus_0).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_infinity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kminus_Infinity_string).base.location(),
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
            Self::handle_at(this, RootIndex::kminus_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minus_zero_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(Self::handle_at(this, RootIndex::MinusZeroValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn minute_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kminute_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minutes_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kminutesDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn minutes_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kminutes_string).base.location(),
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
            Self::handle_at(this, RootIndex::kmonthCode_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn month_day_from_fields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmonthDayFromFields_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn month_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmonth_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn months_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmonthsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn months_in_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmonthsInYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn months_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmonths_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn more_precision_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmorePrecision_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn multiline_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kmultiline_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn n_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kn_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn name_dictionary_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::NameDictionaryMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kname_string).base.location(),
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
            Self::handle_at(this, RootIndex::knan_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nan_value(this: *mut Self) -> Handle<ReadOnly<HeapNumber>> {
        Handle::<ReadOnly<HeapNumber>>::with_location(Self::handle_at(this, RootIndex::NanValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn nanosecond_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knanosecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knanosecondsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knanoseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn narrow_symbol_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knarrowSymbol_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn narrow_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knarrow_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn native_context_index_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::knative_context_index_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn native_scope_info(this: *mut Self) -> Handle<ReadOnly<ScopeInfo>> {
        Handle::<ReadOnly<ScopeInfo>>::with_location(Self::handle_at(this, RootIndex::NativeScopeInfo).base.location())
    }

    #[inline(always)]
    pub unsafe fn native_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knative_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn negative_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knegative_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn never_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knever_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn next_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knext_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nine_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knine_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn no_closures_cell_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::NoClosuresCellMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn none_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knone_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn nonextensible_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::knonextensible_symbol).base.location(),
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
            Self::handle_at(this, RootIndex::knormal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn not_equal_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knot_equal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn not_mapped_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::knot_mapped_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn notation_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knotation_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn null_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::NullMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn null_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knull_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn null_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knull_to_string).base.location(),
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
            Self::handle_at(this, RootIndex::knumber_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn number_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knumber_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn numbering_system_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knumberingSystem_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn numbering_systems_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knumberingSystems_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn numeric_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::knumeric_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn o_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ko_string).base.location(),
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
            Self::handle_at(this, RootIndex::kobject_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn object_template_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::ObjectTemplateInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn object_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kobject_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn offset_nanoseconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::koffsetNanoseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn offset_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::koffset_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn ok_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kok_string).base.location(),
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
            Self::handle_at(this, RootIndex::kone_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn open_brace_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kopen_brace_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn open_bracket_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kopen_bracket_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn open_parenthesis_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kopen_parenthesis_string).base.location(),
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
            Self::handle_at(this, RootIndex::kordinal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn other_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kother_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn overflow_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::koverflow_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn own_keys_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kownKeys_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn p_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kp_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn percent_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kpercentSign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn percent_sign_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kpercent_sign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn percent_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kpercent_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn pipe_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kpipe_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plain_date_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kplainDate_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plain_time_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kplainTime_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plus_sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kplusSign_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn plus_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kplus_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn position_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kposition_string).base.location(),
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
            Self::handle_at(this, RootIndex::kpreventExtensions_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn private_constructor_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kprivate_constructor_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_awaited_by_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kpromise_awaited_by_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_capability_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::PromiseCapabilityMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn promise_debug_message_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kpromise_debug_message_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn promise_forwarding_handler_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kpromise_forwarding_handler_symbol).base.location(),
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
            Self::handle_at(this, RootIndex::kpromise_handled_by_symbol).base.location(),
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
            Self::handle_at(this, RootIndex::kpromise_string).base.location(),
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
            Self::handle_at(this, RootIndex::kproto_string).base.location(),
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
            Self::handle_at(this, RootIndex::kprototype_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn proxy_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kproxy_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn q_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kq_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn quarter_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kquarter_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn query_colon_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kquery_colon_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn question_mark_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kquestion_mark_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn r_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kr_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn raw_json_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kraw_json_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn raw_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kraw_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn read_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kread_string).base.location(),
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
            Self::handle_at(this, RootIndex::kregexp_result_regexp_input_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_last_index_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kregexp_result_regexp_last_index_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kregexp_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn region_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kregion_string).base.location(),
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
            Self::handle_at(this, RootIndex::kreject_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn related_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::krelatedYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn relative_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::krelativeTo_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn replace_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kreplace_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn resizable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kresizable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn resolve_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kresolve_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn return_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kreturn_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn revoke_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::krevoke_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn rounding_increment_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kroundingIncrement_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn rounding_mode_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kroundingMode_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn rounding_priority_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kroundingPriority_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn rtl_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::krtl_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn s_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ks_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn scientific_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kscientific_string).base.location(),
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
            Self::handle_at(this, RootIndex::kscript_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sealed_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::ksealed_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn search_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::ksearch_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn second_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksecond_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn seconds_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksecondsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn seconds_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kseconds_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn segment_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksegment_string).base.location(),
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
            Self::handle_at(this, RootIndex::ksemicolon_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sensitivity_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksensitivity_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sentence_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksentence_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sep_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksep_string).base.location(),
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
            Self::handle_at(this, RootIndex::ksetPrototypeOf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn set_space_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kset_space_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn set_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kset_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn seven_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kseven_string).base.location(),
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
            Self::handle_at(this, RootIndex::kshared_string).base.location(),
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
            Self::handle_at(this, RootIndex::kshort_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sign_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksignDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sign_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksign_string).base.location(),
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
            Self::handle_at(this, RootIndex::ksingle_quote_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn six_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksix_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn size_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksize_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn slash_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kslash_string).base.location(),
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
            Self::handle_at(this, RootIndex::ksmallestUnit_string).base.location(),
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
            Self::handle_at(this, RootIndex::ksourceText_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn source_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksource_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn source_text_module_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SourceTextModuleMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn space_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kspace_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn species_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kspecies_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn split_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::ksplit_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn stack_trace_limit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kstackTraceLimit_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn stack_frame_info_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::StackFrameInfoMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn stack_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kstack_string).base.location(),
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
            Self::handle_at(this, RootIndex::kstandard_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn start_range_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kstartRange_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn static_initializer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kstatic_initializer_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn sticky_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksticky_string).base.location(),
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
            Self::handle_at(this, RootIndex::kstrict_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn string_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kstring_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn string_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kstring_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn strip_if_integer_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kstripIfInteger_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn style_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kstyle_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn suppressed_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksuppressed_string).base.location(),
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
            Self::handle_at(this, RootIndex::ksymbol_species_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn symbol_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ksymbol_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn synthetic_module_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::SyntheticModuleMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn t_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kt_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn target_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktarget_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn tdz_hole_value(this: *mut Self) -> Handle<ReadOnly<TdzHole>> {
        Handle::<ReadOnly<TdzHole>>::with_location(Self::handle_at(this, RootIndex::TdzHoleValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn template_literal_function_literal_id_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::ktemplate_literal_function_literal_id_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn template_literal_slot_id_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::ktemplate_literal_slot_id_symbol).base.location(),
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
            Self::handle_at(this, RootIndex::kterm_string).base.location(),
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
            Self::handle_at(this, RootIndex::ktextInfo_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn the_hole_value(this: *mut Self) -> Handle<ReadOnly<TheHole>> {
        Handle::<ReadOnly<TheHole>>::with_location(Self::handle_at(this, RootIndex::TheHoleValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn then_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kthen_string).base.location(),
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
            Self::handle_at(this, RootIndex::kthis_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn three_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kthree_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn throw_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kthrow_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn tilde_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktilde_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn time_style_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktimeStyle_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn time_zone_id_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktimeZoneId_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn time_zone_name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktimeZoneName_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn time_zone_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktimeZone_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn time_zones_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktimeZones_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn timed_out_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktimed_out_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn to_json_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktoJSON_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn to_string_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktoString_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn to_primitive_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kto_primitive_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn to_string_tag_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kto_string_tag_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn total_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktotal_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn trailing_zero_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktrailingZeroDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn transition_array_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::TransitionArrayMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn true_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktrue_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn true_value(this: *mut Self) -> Handle<ReadOnly<True>> {
        Handle::<ReadOnly<True>>::with_location(Self::handle_at(this, RootIndex::TrueValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn trunc_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktrunc_string).base.location(),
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
            Self::handle_at(this, RootIndex::ktwo_digit_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn two_pointer_filler_map(this: *mut Self) -> Handle<ReadOnly<Map>> {
        Handle::<ReadOnly<Map>>::with_location(Self::handle_at(this, RootIndex::TwoPointerFillerMap).base.location())
    }

    #[inline(always)]
    pub unsafe fn two_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktwo_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn type_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ktype_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn u_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ku_string).base.location(),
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
            Self::handle_at(this, RootIndex::kundefined_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_to_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kundefined_to_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn undefined_value(this: *mut Self) -> Handle<ReadOnly<Undefined>> {
        Handle::<ReadOnly<Undefined>>::with_location(Self::handle_at(this, RootIndex::UndefinedValue).base.location())
    }

    #[inline(always)]
    pub unsafe fn underscore_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kunderscore_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unicode_sets_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kunicodeSets_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unicode_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kunicode_string).base.location(),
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
            Self::handle_at(this, RootIndex::kuninitialized_symbol).base.location(),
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
            Self::handle_at(this, RootIndex::kunitDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unit_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kunit_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unknown_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kunknown_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn unscopables_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(Self::handle_at(this, RootIndex::kunscopables_symbol).base.location())
    }

    #[inline(always)]
    pub unsafe fn upper_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kupper_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn usage_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kusage_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn use_grouping_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kuseGrouping_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn v_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kv_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn value_of_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kvalueOf_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn value_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kvalue_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn variants_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kvariants_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn w_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kw_string).base.location(),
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
            Self::handle_at(this, RootIndex::kwasm_cross_instance_call_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_cache_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kwasm_debug_proxy_cache_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_names_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kwasm_debug_proxy_names_symbol).base.location(),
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
            Self::handle_at(this, RootIndex::kwasm_exception_tag_symbol).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn wasm_exception_values_symbol(this: *mut Self) -> Handle<ReadOnly<Symbol>> {
        Handle::<ReadOnly<Symbol>>::with_location(
            Self::handle_at(this, RootIndex::kwasm_exception_values_symbol).base.location(),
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
            Self::handle_at(this, RootIndex::kwasm_uncatchable_symbol).base.location(),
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
            Self::handle_at(this, RootIndex::kweekInfo_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn week_of_year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kweekOfYear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kweek_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weekday_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kweekday_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weekend_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kweekend_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weeks_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kweeksDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn weeks_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kweeks_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn with_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kwith_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn word_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kword_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn writable_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kwritable_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn written_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kwritten_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn x_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kx_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn y_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::ky_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn year_month_from_fields_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kyearMonthFromFields_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn year_name_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kyearName_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn year_of_week_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kyearOfWeek_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn year_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kyear_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn years_display_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kyearsDisplay_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn years_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kyears_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn z_string_2(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kz_string).base.location(),
        )
    }

    #[inline(always)]
    pub unsafe fn zero_string(this: *mut Self) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::with_location(
            Self::handle_at(this, RootIndex::kzero_string).base.location(),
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
    pub unsafe fn a_string(self) -> TaggedInternalizedString { self.unchecked_a_string() }

    #[inline(always)]
    pub unsafe fn aggregate_error_string(self) -> TaggedInternalizedString { self.unchecked_aggregate_error_string() }

    #[inline(always)]
    pub unsafe fn arguments_string(self) -> TaggedInternalizedString { self.unchecked_arguments_string() }

    #[inline(always)]
    pub unsafe fn array_buffer_string(self) -> TaggedInternalizedString { self.unchecked_array_buffer_string() }

    #[inline(always)]
    pub unsafe fn array_iterator_string(self) -> TaggedInternalizedString { self.unchecked_array_iterator_string() }

    #[inline(always)]
    pub unsafe fn array_string(self) -> TaggedInternalizedString { self.unchecked_array_string() }

    #[inline(always)]
    pub unsafe fn b_string(self) -> TaggedInternalizedString { self.unchecked_b_string() }

    #[inline(always)]
    pub unsafe fn bigint64_array_string(self) -> TaggedInternalizedString { self.unchecked_bigint64_array_string() }

    #[inline(always)]
    pub unsafe fn bigint_string(self) -> TaggedInternalizedString { self.unchecked_bigint_string() }

    #[inline(always)]
    pub unsafe fn big_uint64_array_string(self) -> TaggedInternalizedString { self.unchecked_big_uint64_array_string() }

    #[inline(always)]
    pub unsafe fn boolean_string(self) -> TaggedInternalizedString { self.unchecked_boolean_string() }

    #[inline(always)]
    pub unsafe fn c_string(self) -> TaggedInternalizedString { self.unchecked_c_string() }

    #[inline(always)]
    pub unsafe fn compile_error_string(self) -> TaggedInternalizedString { self.unchecked_compile_error_string() }

    #[inline(always)]
    pub unsafe fn d_string(self) -> TaggedInternalizedString { self.unchecked_d_string() }

    #[inline(always)]
    pub unsafe fn date_string(self) -> TaggedInternalizedString { self.unchecked_date_string() }

    #[inline(always)]
    pub unsafe fn deferred_module_string(self) -> TaggedInternalizedString { self.unchecked_deferred_module_string() }

    #[inline(always)]
    pub unsafe fn e_string(self) -> TaggedInternalizedString { self.unchecked_e_string() }

    #[inline(always)]
    pub unsafe fn error_string(self) -> TaggedInternalizedString { self.unchecked_error_string() }

    #[inline(always)]
    pub unsafe fn eval_error_string(self) -> TaggedInternalizedString { self.unchecked_eval_error_string() }

    #[inline(always)]
    pub unsafe fn f_string(self) -> TaggedInternalizedString { self.unchecked_f_string() }

    #[inline(always)]
    pub unsafe fn finalization_registry_string(self) -> TaggedInternalizedString {
        self.unchecked_finalization_registry_string()
    }

    #[inline(always)]
    pub unsafe fn float16_array_string(self) -> TaggedInternalizedString { self.unchecked_float16_array_string() }

    #[inline(always)]
    pub unsafe fn float32_array_string(self) -> TaggedInternalizedString { self.unchecked_float32_array_string() }

    #[inline(always)]
    pub unsafe fn float64_array_string(self) -> TaggedInternalizedString { self.unchecked_float64_array_string() }

    #[inline(always)]
    pub unsafe fn function_prototype_apply_string(self) -> TaggedInternalizedString {
        self.unchecked_function_prototype_apply_string()
    }

    #[inline(always)]
    pub unsafe fn function_prototype_call_string(self) -> TaggedInternalizedString {
        self.unchecked_function_prototype_call_string()
    }

    #[inline(always)]
    pub unsafe fn function_string(self) -> TaggedInternalizedString { self.unchecked_function_string() }

    #[inline(always)]
    pub unsafe fn g_string(self) -> TaggedInternalizedString { self.unchecked_g_string() }

    #[inline(always)]
    pub unsafe fn generator_string(self) -> TaggedInternalizedString { self.unchecked_generator_string() }

    #[inline(always)]
    pub unsafe fn h_string(self) -> TaggedInternalizedString { self.unchecked_h_string() }

    #[inline(always)]
    pub unsafe fn i_string(self) -> TaggedInternalizedString { self.unchecked_i_string() }

    #[inline(always)]
    pub unsafe fn infinity_string(self) -> TaggedInternalizedString { self.unchecked_infinity_string() }

    #[inline(always)]
    pub unsafe fn int16_array_string(self) -> TaggedInternalizedString { self.unchecked_int16_array_string() }

    #[inline(always)]
    pub unsafe fn int32_array_string(self) -> TaggedInternalizedString { self.unchecked_int32_array_string() }

    #[inline(always)]
    pub unsafe fn int8_array_string(self) -> TaggedInternalizedString { self.unchecked_int8_array_string() }

    #[inline(always)]
    pub unsafe fn invalid_date_string(self) -> TaggedInternalizedString { self.unchecked_invalid_date_string() }

    #[inline(always)]
    pub unsafe fn iterator_string(self) -> TaggedInternalizedString { self.unchecked_iterator_string() }

    #[inline(always)]
    pub unsafe fn j_string(self) -> TaggedInternalizedString { self.unchecked_j_string() }

    #[inline(always)]
    pub unsafe fn k_string(self) -> TaggedInternalizedString { self.unchecked_k_string() }

    #[inline(always)]
    pub unsafe fn l_string(self) -> TaggedInternalizedString { self.unchecked_l_string() }

    #[inline(always)]
    pub unsafe fn link_error_string(self) -> TaggedInternalizedString { self.unchecked_link_error_string() }

    #[inline(always)]
    pub unsafe fn m_string(self) -> TaggedInternalizedString { self.unchecked_m_string() }

    #[inline(always)]
    pub unsafe fn map_iterator_string(self) -> TaggedInternalizedString { self.unchecked_map_iterator_string() }

    #[inline(always)]
    pub unsafe fn map_string(self) -> TaggedInternalizedString { self.unchecked_map_string() }

    #[inline(always)]
    pub unsafe fn module_string(self) -> TaggedInternalizedString { self.unchecked_module_string() }

    #[inline(always)]
    pub unsafe fn nfc_string(self) -> TaggedInternalizedString { self.unchecked_nfc_string() }

    #[inline(always)]
    pub unsafe fn nfd_string(self) -> TaggedInternalizedString { self.unchecked_nfd_string() }

    #[inline(always)]
    pub unsafe fn nfkc_string(self) -> TaggedInternalizedString { self.unchecked_nfkc_string() }

    #[inline(always)]
    pub unsafe fn nfkd_string(self) -> TaggedInternalizedString { self.unchecked_nfkd_string() }

    #[inline(always)]
    pub unsafe fn n_string(self) -> TaggedInternalizedString { self.unchecked_n_string() }

    #[inline(always)]
    pub unsafe fn nan_string(self) -> TaggedInternalizedString { self.unchecked_nan_string() }

    #[inline(always)]
    pub unsafe fn number_string(self) -> TaggedInternalizedString { self.unchecked_number_string() }

    #[inline(always)]
    pub unsafe fn o_string(self) -> TaggedInternalizedString { self.unchecked_o_string() }

    #[inline(always)]
    pub unsafe fn object_prototype_string(self) -> TaggedInternalizedString { self.unchecked_object_prototype_string() }

    #[inline(always)]
    pub unsafe fn object_string(self) -> TaggedInternalizedString { self.unchecked_object_string() }

    #[inline(always)]
    pub unsafe fn p_string(self) -> TaggedInternalizedString { self.unchecked_p_string() }

    #[inline(always)]
    pub unsafe fn promise_string(self) -> TaggedInternalizedString { self.unchecked_promise_string() }

    #[inline(always)]
    pub unsafe fn proxy_string(self) -> TaggedInternalizedString { self.unchecked_proxy_string() }

    #[inline(always)]
    pub unsafe fn q_string(self) -> TaggedInternalizedString { self.unchecked_q_string() }

    #[inline(always)]
    pub unsafe fn r_string(self) -> TaggedInternalizedString { self.unchecked_r_string() }

    #[inline(always)]
    pub unsafe fn range_error_string(self) -> TaggedInternalizedString { self.unchecked_range_error_string() }

    #[inline(always)]
    pub unsafe fn reference_error_string(self) -> TaggedInternalizedString { self.unchecked_reference_error_string() }

    #[inline(always)]
    pub unsafe fn reflect_get_string(self) -> TaggedInternalizedString { self.unchecked_reflect_get_string() }

    #[inline(always)]
    pub unsafe fn reflect_has_string(self) -> TaggedInternalizedString { self.unchecked_reflect_has_string() }

    #[inline(always)]
    pub unsafe fn regexp_string(self) -> TaggedInternalizedString { self.unchecked_regexp_string() }

    #[inline(always)]
    pub unsafe fn resizable_array_buffer_string(self) -> TaggedInternalizedString {
        self.unchecked_resizable_array_buffer_string()
    }

    #[inline(always)]
    pub unsafe fn runtime_error_string(self) -> TaggedInternalizedString { self.unchecked_runtime_error_string() }

    #[inline(always)]
    pub unsafe fn s_string(self) -> TaggedInternalizedString { self.unchecked_s_string() }

    #[inline(always)]
    pub unsafe fn script_string(self) -> TaggedInternalizedString { self.unchecked_script_string() }

    #[inline(always)]
    pub unsafe fn segment_iterator_string(self) -> TaggedInternalizedString { self.unchecked_segment_iterator_string() }

    #[inline(always)]
    pub unsafe fn segments_string(self) -> TaggedInternalizedString { self.unchecked_segments_string() }

    #[inline(always)]
    pub unsafe fn set_iterator_string(self) -> TaggedInternalizedString { self.unchecked_set_iterator_string() }

    #[inline(always)]
    pub unsafe fn set_string(self) -> TaggedInternalizedString { self.unchecked_set_string() }

    #[inline(always)]
    pub unsafe fn shadow_realm_string(self) -> TaggedInternalizedString { self.unchecked_shadow_realm_string() }

    #[inline(always)]
    pub unsafe fn shared_array_buffer_string(self) -> TaggedInternalizedString {
        self.unchecked_shared_array_buffer_string()
    }

    #[inline(always)]
    pub unsafe fn string_string(self) -> TaggedInternalizedString { self.unchecked_string_string() }

    #[inline(always)]
    pub unsafe fn suppressed_error_string(self) -> TaggedInternalizedString { self.unchecked_suppressed_error_string() }

    #[inline(always)]
    pub unsafe fn suspend_error_string(self) -> TaggedInternalizedString { self.unchecked_suspend_error_string() }

    #[inline(always)]
    pub unsafe fn symbol_iterator_string(self) -> TaggedInternalizedString { self.unchecked_symbol_iterator_string() }

    #[inline(always)]
    pub unsafe fn symbol_match_all_string(self) -> TaggedInternalizedString { self.unchecked_symbol_match_all_string() }

    #[inline(always)]
    pub unsafe fn symbol_replace_string(self) -> TaggedInternalizedString { self.unchecked_symbol_replace_string() }

    #[inline(always)]
    pub unsafe fn symbol_species_string(self) -> TaggedInternalizedString { self.unchecked_symbol_species_string() }

    #[inline(always)]
    pub unsafe fn symbol_split_string(self) -> TaggedInternalizedString { self.unchecked_symbol_split_string() }

    #[inline(always)]
    pub unsafe fn symbol_string(self) -> TaggedInternalizedString { self.unchecked_symbol_string() }

    #[inline(always)]
    pub unsafe fn syntax_error_string(self) -> TaggedInternalizedString { self.unchecked_syntax_error_string() }

    #[inline(always)]
    pub unsafe fn t_string(self) -> TaggedInternalizedString { self.unchecked_t_string() }

    #[inline(always)]
    pub unsafe fn type_error_string(self) -> TaggedInternalizedString { self.unchecked_type_error_string() }

    #[inline(always)]
    pub unsafe fn typed_array_length_string(self) -> TaggedInternalizedString {
        self.unchecked_typed_array_length_string()
    }

    #[inline(always)]
    pub unsafe fn uri_error_string(self) -> TaggedInternalizedString { self.unchecked_uri_error_string() }

    #[inline(always)]
    pub unsafe fn utc_string(self) -> TaggedInternalizedString { self.unchecked_utc_string() }

    #[inline(always)]
    pub unsafe fn u_string(self) -> TaggedInternalizedString { self.unchecked_u_string() }

    #[inline(always)]
    pub unsafe fn uint16_array_string(self) -> TaggedInternalizedString { self.unchecked_uint16_array_string() }

    #[inline(always)]
    pub unsafe fn uint32_array_string(self) -> TaggedInternalizedString { self.unchecked_uint32_array_string() }

    #[inline(always)]
    pub unsafe fn uint8_array_string(self) -> TaggedInternalizedString { self.unchecked_uint8_array_string() }

    #[inline(always)]
    pub unsafe fn uint8_clamped_array_string(self) -> TaggedInternalizedString {
        self.unchecked_uint8_clamped_array_string()
    }

    #[inline(always)]
    pub unsafe fn v_string(self) -> TaggedInternalizedString { self.unchecked_v_string() }

    #[inline(always)]
    pub unsafe fn w_string(self) -> TaggedInternalizedString { self.unchecked_w_string() }

    #[inline(always)]
    pub unsafe fn weak_map_string(self) -> TaggedInternalizedString { self.unchecked_weak_map_string() }

    #[inline(always)]
    pub unsafe fn weak_ref_string(self) -> TaggedInternalizedString { self.unchecked_weak_ref_string() }

    #[inline(always)]
    pub unsafe fn weak_set_string(self) -> TaggedInternalizedString { self.unchecked_weak_set_string() }

    #[inline(always)]
    pub unsafe fn web_assembly_exception_string(self) -> TaggedInternalizedString {
        self.unchecked_web_assembly_exception_string()
    }

    #[inline(always)]
    pub unsafe fn web_assembly_module_string(self) -> TaggedInternalizedString {
        self.unchecked_web_assembly_module_string()
    }

    #[inline(always)]
    pub unsafe fn x_string(self) -> TaggedInternalizedString { self.unchecked_x_string() }

    #[inline(always)]
    pub unsafe fn y_string(self) -> TaggedInternalizedString { self.unchecked_y_string() }

    #[inline(always)]
    pub unsafe fn z_string(self) -> TaggedInternalizedString { self.unchecked_z_string() }

    #[inline(always)]
    pub unsafe fn a_string_2(self) -> TaggedInternalizedString { self.unchecked_a_string_2() }

    #[inline(always)]
    pub unsafe fn access_check_info_map(self) -> TaggedMapReadOnly { self.unchecked_access_check_info_map() }

    #[inline(always)]
    pub unsafe fn accessor_info_map(self) -> TaggedMapReadOnly { self.unchecked_accessor_info_map() }

    #[inline(always)]
    pub unsafe fn accessor_pair_map(self) -> TaggedMapReadOnly { self.unchecked_accessor_pair_map() }

    #[inline(always)]
    pub unsafe fn accounting_string(self) -> TaggedInternalizedString { self.unchecked_accounting_string() }

    #[inline(always)]
    pub unsafe fn add_string(self) -> TaggedInternalizedString { self.unchecked_add_string() }

    #[inline(always)]
    pub unsafe fn adopt_text_string(self) -> TaggedInternalizedString { self.unchecked_adopt_text_string() }

    #[inline(always)]
    pub unsafe fn aliased_arguments_entry_map(self) -> TaggedMapReadOnly {
        self.unchecked_aliased_arguments_entry_map()
    }

    #[inline(always)]
    pub unsafe fn allocation_site_map(self) -> TaggedMapReadOnly { self.unchecked_allocation_site_map() }

    #[inline(always)]
    pub unsafe fn alphabet_string(self) -> TaggedInternalizedString { self.unchecked_alphabet_string() }

    #[inline(always)]
    pub unsafe fn always_string(self) -> TaggedInternalizedString { self.unchecked_always_string() }

    #[inline(always)]
    pub unsafe fn ampersand_string(self) -> TaggedInternalizedString { self.unchecked_ampersand_string() }

    #[inline(always)]
    pub unsafe fn anonymous_string(self) -> TaggedInternalizedString { self.unchecked_anonymous_string() }

    #[inline(always)]
    pub unsafe fn apply_string(self) -> TaggedInternalizedString { self.unchecked_apply_string() }

    #[inline(always)]
    pub unsafe fn approximately_sign_string(self) -> TaggedInternalizedString {
        self.unchecked_approximately_sign_string()
    }

    #[inline(always)]
    pub unsafe fn arguments_marker(self) -> TaggedArgumentsMarker { self.unchecked_arguments_marker() }

    #[inline(always)]
    pub unsafe fn arguments_string_2(self) -> TaggedInternalizedString { self.unchecked_arguments_string_2() }

    #[inline(always)]
    pub unsafe fn arguments_to_string(self) -> TaggedInternalizedString { self.unchecked_arguments_to_string() }

    #[inline(always)]
    pub unsafe fn array_boilerplate_description_map(self) -> TaggedMapReadOnly {
        self.unchecked_array_boilerplate_description_map()
    }

    #[inline(always)]
    pub unsafe fn array_buffer_wasm_memory_symbol(self) -> TaggedSymbol {
        self.unchecked_array_buffer_wasm_memory_symbol()
    }

    #[inline(always)]
    pub unsafe fn array_list_map(self) -> TaggedMapReadOnly { self.unchecked_array_list_map() }

    #[inline(always)]
    pub unsafe fn array_to_string(self) -> TaggedInternalizedString { self.unchecked_array_to_string() }

    #[inline(always)]
    pub unsafe fn as_string(self) -> TaggedInternalizedString { self.unchecked_as_string() }

    #[inline(always)]
    pub unsafe fn ascii_ack_string(self) -> TaggedInternalizedString { self.unchecked_ascii_ack_string() }

    #[inline(always)]
    pub unsafe fn ascii_bel_string(self) -> TaggedInternalizedString { self.unchecked_ascii_bel_string() }

    #[inline(always)]
    pub unsafe fn ascii_bs_string(self) -> TaggedInternalizedString { self.unchecked_ascii_bs_string() }

    #[inline(always)]
    pub unsafe fn ascii_can_string(self) -> TaggedInternalizedString { self.unchecked_ascii_can_string() }

    #[inline(always)]
    pub unsafe fn ascii_cr_string(self) -> TaggedInternalizedString { self.unchecked_ascii_cr_string() }

    #[inline(always)]
    pub unsafe fn ascii_dc1_string(self) -> TaggedInternalizedString { self.unchecked_ascii_dc1_string() }

    #[inline(always)]
    pub unsafe fn ascii_dc2_string(self) -> TaggedInternalizedString { self.unchecked_ascii_dc2_string() }

    #[inline(always)]
    pub unsafe fn ascii_dc3_string(self) -> TaggedInternalizedString { self.unchecked_ascii_dc3_string() }

    #[inline(always)]
    pub unsafe fn ascii_dc4_string(self) -> TaggedInternalizedString { self.unchecked_ascii_dc4_string() }

    #[inline(always)]
    pub unsafe fn ascii_del_string(self) -> TaggedInternalizedString { self.unchecked_ascii_del_string() }

    #[inline(always)]
    pub unsafe fn ascii_dle_string(self) -> TaggedInternalizedString { self.unchecked_ascii_dle_string() }

    #[inline(always)]
    pub unsafe fn ascii_em_string(self) -> TaggedInternalizedString { self.unchecked_ascii_em_string() }

    #[inline(always)]
    pub unsafe fn ascii_enq_string(self) -> TaggedInternalizedString { self.unchecked_ascii_enq_string() }

    #[inline(always)]
    pub unsafe fn ascii_eot_string(self) -> TaggedInternalizedString { self.unchecked_ascii_eot_string() }

    #[inline(always)]
    pub unsafe fn ascii_esc_string(self) -> TaggedInternalizedString { self.unchecked_ascii_esc_string() }

    #[inline(always)]
    pub unsafe fn ascii_etb_string(self) -> TaggedInternalizedString { self.unchecked_ascii_etb_string() }

    #[inline(always)]
    pub unsafe fn ascii_etx_string(self) -> TaggedInternalizedString { self.unchecked_ascii_etx_string() }

    #[inline(always)]
    pub unsafe fn ascii_ff_string(self) -> TaggedInternalizedString { self.unchecked_ascii_ff_string() }

    #[inline(always)]
    pub unsafe fn ascii_fs_string(self) -> TaggedInternalizedString { self.unchecked_ascii_fs_string() }

    #[inline(always)]
    pub unsafe fn ascii_gs_string(self) -> TaggedInternalizedString { self.unchecked_ascii_gs_string() }

    #[inline(always)]
    pub unsafe fn ascii_ht_string(self) -> TaggedInternalizedString { self.unchecked_ascii_ht_string() }

    #[inline(always)]
    pub unsafe fn ascii_lf_string(self) -> TaggedInternalizedString { self.unchecked_ascii_lf_string() }

    #[inline(always)]
    pub unsafe fn ascii_nak_string(self) -> TaggedInternalizedString { self.unchecked_ascii_nak_string() }

    #[inline(always)]
    pub unsafe fn ascii_nul_string(self) -> TaggedInternalizedString { self.unchecked_ascii_nul_string() }

    #[inline(always)]
    pub unsafe fn ascii_rs_string(self) -> TaggedInternalizedString { self.unchecked_ascii_rs_string() }

    #[inline(always)]
    pub unsafe fn ascii_si_string(self) -> TaggedInternalizedString { self.unchecked_ascii_si_string() }

    #[inline(always)]
    pub unsafe fn ascii_so_string(self) -> TaggedInternalizedString { self.unchecked_ascii_so_string() }

    #[inline(always)]
    pub unsafe fn ascii_soh_string(self) -> TaggedInternalizedString { self.unchecked_ascii_soh_string() }

    #[inline(always)]
    pub unsafe fn ascii_stx_string(self) -> TaggedInternalizedString { self.unchecked_ascii_stx_string() }

    #[inline(always)]
    pub unsafe fn ascii_sub_string(self) -> TaggedInternalizedString { self.unchecked_ascii_sub_string() }

    #[inline(always)]
    pub unsafe fn ascii_syn_string(self) -> TaggedInternalizedString { self.unchecked_ascii_syn_string() }

    #[inline(always)]
    pub unsafe fn ascii_us_string(self) -> TaggedInternalizedString { self.unchecked_ascii_us_string() }

    #[inline(always)]
    pub unsafe fn ascii_vt_string(self) -> TaggedInternalizedString { self.unchecked_ascii_vt_string() }

    #[inline(always)]
    pub unsafe fn assert_string(self) -> TaggedInternalizedString { self.unchecked_assert_string() }

    #[inline(always)]
    pub unsafe fn asterisk_string(self) -> TaggedInternalizedString { self.unchecked_asterisk_string() }

    #[inline(always)]
    pub unsafe fn async_dispose_symbol(self) -> TaggedSymbol { self.unchecked_async_dispose_symbol() }

    #[inline(always)]
    pub unsafe fn async_generator_request_map(self) -> TaggedMapReadOnly {
        self.unchecked_async_generator_request_map()
    }

    #[inline(always)]
    pub unsafe fn async_iterator_symbol(self) -> TaggedSymbol { self.unchecked_async_iterator_symbol() }

    #[inline(always)]
    pub unsafe fn async_resume_task_map(self) -> TaggedMapReadOnly { self.unchecked_async_resume_task_map() }

    #[inline(always)]
    pub unsafe fn async_string(self) -> TaggedInternalizedString { self.unchecked_async_string() }

    #[inline(always)]
    pub unsafe fn at_sign_string(self) -> TaggedInternalizedString { self.unchecked_at_sign_string() }

    #[inline(always)]
    pub unsafe fn atom_regexp_data_map(self) -> TaggedMapReadOnly { self.unchecked_atom_regexp_data_map() }

    #[inline(always)]
    pub unsafe fn auto_string(self) -> TaggedInternalizedString { self.unchecked_auto_string() }

    #[inline(always)]
    pub unsafe fn b_string_2(self) -> TaggedInternalizedString { self.unchecked_b_string_2() }

    #[inline(always)]
    pub unsafe fn backslash_string(self) -> TaggedInternalizedString { self.unchecked_backslash_string() }

    #[inline(always)]
    pub unsafe fn backtick_string(self) -> TaggedInternalizedString { self.unchecked_backtick_string() }

    #[inline(always)]
    pub unsafe fn base_name_string(self) -> TaggedInternalizedString { self.unchecked_base_name_string() }

    #[inline(always)]
    pub unsafe fn basic_block_counters_marker(self) -> TaggedBasicBlockCountersMarker {
        self.unchecked_basic_block_counters_marker()
    }

    #[inline(always)]
    pub unsafe fn bigint_map(self) -> TaggedMapReadOnly { self.unchecked_bigint_map() }

    #[inline(always)]
    pub unsafe fn bigint_string_2(self) -> TaggedInternalizedString { self.unchecked_bigint_string_2() }

    #[inline(always)]
    pub unsafe fn bind_string(self) -> TaggedInternalizedString { self.unchecked_bind_string() }

    #[inline(always)]
    pub unsafe fn blank_string(self) -> TaggedInternalizedString { self.unchecked_blank_string() }

    #[inline(always)]
    pub unsafe fn boolean_map(self) -> TaggedMapReadOnly { self.unchecked_boolean_map() }

    #[inline(always)]
    pub unsafe fn boolean_string_2(self) -> TaggedInternalizedString { self.unchecked_boolean_string_2() }

    #[inline(always)]
    pub unsafe fn boolean_to_string(self) -> TaggedInternalizedString { self.unchecked_boolean_to_string() }

    #[inline(always)]
    pub unsafe fn bound__string(self) -> TaggedInternalizedString { self.unchecked_bound__string() }

    #[inline(always)]
    pub unsafe fn break_type_string(self) -> TaggedInternalizedString { self.unchecked_break_type_string() }

    #[inline(always)]
    pub unsafe fn break_point_info_map(self) -> TaggedMapReadOnly { self.unchecked_break_point_info_map() }

    #[inline(always)]
    pub unsafe fn break_point_map(self) -> TaggedMapReadOnly { self.unchecked_break_point_map() }

    #[inline(always)]
    pub unsafe fn buffer_string(self) -> TaggedInternalizedString { self.unchecked_buffer_string() }

    #[inline(always)]
    pub unsafe fn byte_array_map(self) -> TaggedMapReadOnly { self.unchecked_byte_array_map() }

    #[inline(always)]
    pub unsafe fn byte_length_string(self) -> TaggedInternalizedString { self.unchecked_byte_length_string() }

    #[inline(always)]
    pub unsafe fn byte_offset_string(self) -> TaggedInternalizedString { self.unchecked_byte_offset_string() }

    #[inline(always)]
    pub unsafe fn bytecode_array_map(self) -> TaggedMapReadOnly { self.unchecked_bytecode_array_map() }

    #[inline(always)]
    pub unsafe fn bytecode_wrapper_map(self) -> TaggedMapReadOnly { self.unchecked_bytecode_wrapper_map() }

    #[inline(always)]
    pub unsafe fn c_string_2(self) -> TaggedInternalizedString { self.unchecked_c_string_2() }

    #[inline(always)]
    pub unsafe fn calendar_id_string(self) -> TaggedInternalizedString { self.unchecked_calendar_id_string() }

    #[inline(always)]
    pub unsafe fn calendar_name_string(self) -> TaggedInternalizedString { self.unchecked_calendar_name_string() }

    #[inline(always)]
    pub unsafe fn calendar_string(self) -> TaggedInternalizedString { self.unchecked_calendar_string() }

    #[inline(always)]
    pub unsafe fn calendars_string(self) -> TaggedInternalizedString { self.unchecked_calendars_string() }

    #[inline(always)]
    pub unsafe fn call_site_info_map(self) -> TaggedMapReadOnly { self.unchecked_call_site_info_map() }

    #[inline(always)]
    pub unsafe fn call_site_info_symbol(self) -> TaggedSymbol { self.unchecked_call_site_info_symbol() }

    #[inline(always)]
    pub unsafe fn callable_task_map(self) -> TaggedMapReadOnly { self.unchecked_callable_task_map() }

    #[inline(always)]
    pub unsafe fn callback_task_map(self) -> TaggedMapReadOnly { self.unchecked_callback_task_map() }

    #[inline(always)]
    pub unsafe fn callee_string(self) -> TaggedInternalizedString { self.unchecked_callee_string() }

    #[inline(always)]
    pub unsafe fn caller_string(self) -> TaggedInternalizedString { self.unchecked_caller_string() }

    #[inline(always)]
    pub unsafe fn cardinal_string(self) -> TaggedInternalizedString { self.unchecked_cardinal_string() }

    #[inline(always)]
    pub unsafe fn caret_string(self) -> TaggedInternalizedString { self.unchecked_caret_string() }

    #[inline(always)]
    pub unsafe fn case_first_string(self) -> TaggedInternalizedString { self.unchecked_case_first_string() }

    #[inline(always)]
    pub unsafe fn cause_string(self) -> TaggedInternalizedString { self.unchecked_cause_string() }

    #[inline(always)]
    pub unsafe fn ceil_string(self) -> TaggedInternalizedString { self.unchecked_ceil_string() }

    #[inline(always)]
    pub unsafe fn cell_map(self) -> TaggedMapReadOnly { self.unchecked_cell_map() }

    #[inline(always)]
    pub unsafe fn character_string(self) -> TaggedInternalizedString { self.unchecked_character_string() }

    #[inline(always)]
    pub unsafe fn class_boilerplate_map(self) -> TaggedMapReadOnly { self.unchecked_class_boilerplate_map() }

    #[inline(always)]
    pub unsafe fn class_fields_symbol(self) -> TaggedSymbol { self.unchecked_class_fields_symbol() }

    #[inline(always)]
    pub unsafe fn class_positions_map(self) -> TaggedMapReadOnly { self.unchecked_class_positions_map() }

    #[inline(always)]
    pub unsafe fn class_positions_symbol(self) -> TaggedSymbol { self.unchecked_class_positions_symbol() }

    #[inline(always)]
    pub unsafe fn close_brace_string(self) -> TaggedInternalizedString { self.unchecked_close_brace_string() }

    #[inline(always)]
    pub unsafe fn close_bracket_string(self) -> TaggedInternalizedString { self.unchecked_close_bracket_string() }

    #[inline(always)]
    pub unsafe fn close_parenthesis_string(self) -> TaggedInternalizedString {
        self.unchecked_close_parenthesis_string()
    }

    #[inline(always)]
    pub unsafe fn closure_feedback_cell_array_map(self) -> TaggedMapReadOnly {
        self.unchecked_closure_feedback_cell_array_map()
    }

    #[inline(always)]
    pub unsafe fn code_map(self) -> TaggedMapReadOnly { self.unchecked_code_map() }

    #[inline(always)]
    pub unsafe fn code_string(self) -> TaggedInternalizedString { self.unchecked_code_string() }

    #[inline(always)]
    pub unsafe fn code_wrapper_map(self) -> TaggedMapReadOnly { self.unchecked_code_wrapper_map() }

    #[inline(always)]
    pub unsafe fn collation_string(self) -> TaggedInternalizedString { self.unchecked_collation_string() }

    #[inline(always)]
    pub unsafe fn collations_string(self) -> TaggedInternalizedString { self.unchecked_collations_string() }

    #[inline(always)]
    pub unsafe fn colon_string(self) -> TaggedInternalizedString { self.unchecked_colon_string() }

    #[inline(always)]
    pub unsafe fn column_string(self) -> TaggedInternalizedString { self.unchecked_column_string() }

    #[inline(always)]
    pub unsafe fn comma_string(self) -> TaggedInternalizedString { self.unchecked_comma_string() }

    #[inline(always)]
    pub unsafe fn compact_display_string(self) -> TaggedInternalizedString { self.unchecked_compact_display_string() }

    #[inline(always)]
    pub unsafe fn compact_string(self) -> TaggedInternalizedString { self.unchecked_compact_string() }

    #[inline(always)]
    pub unsafe fn compare_string(self) -> TaggedInternalizedString { self.unchecked_compare_string() }

    #[inline(always)]
    pub unsafe fn computed_string(self) -> TaggedInternalizedString { self.unchecked_computed_string() }

    #[inline(always)]
    pub unsafe fn configurable_string(self) -> TaggedInternalizedString { self.unchecked_configurable_string() }

    #[inline(always)]
    pub unsafe fn conjunction_string(self) -> TaggedInternalizedString { self.unchecked_conjunction_string() }

    #[inline(always)]
    pub unsafe fn cons_one_byte_string_map(self) -> TaggedMapReadOnly { self.unchecked_cons_one_byte_string_map() }

    #[inline(always)]
    pub unsafe fn cons_two_byte_string_map(self) -> TaggedMapReadOnly { self.unchecked_cons_two_byte_string_map() }

    #[inline(always)]
    pub unsafe fn console_string(self) -> TaggedInternalizedString { self.unchecked_console_string() }

    #[inline(always)]
    pub unsafe fn constrain_string(self) -> TaggedInternalizedString { self.unchecked_constrain_string() }

    #[inline(always)]
    pub unsafe fn construct_string(self) -> TaggedInternalizedString { self.unchecked_construct_string() }

    #[inline(always)]
    pub unsafe fn constructor_string(self) -> TaggedInternalizedString { self.unchecked_constructor_string() }

    #[inline(always)]
    pub unsafe fn context_cell_map(self) -> TaggedMapReadOnly { self.unchecked_context_cell_map() }

    #[inline(always)]
    pub unsafe fn coverage_info_map(self) -> TaggedMapReadOnly { self.unchecked_coverage_info_map() }

    #[inline(always)]
    pub unsafe fn cpp_gc_managed_base_map(self) -> TaggedMapReadOnly { self.unchecked_cpp_gc_managed_base_map() }

    #[inline(always)]
    pub unsafe fn cpp_heap_external_map(self) -> TaggedMapReadOnly { self.unchecked_cpp_heap_external_map() }

    #[inline(always)]
    pub unsafe fn currency_display_string(self) -> TaggedInternalizedString { self.unchecked_currency_display_string() }

    #[inline(always)]
    pub unsafe fn currency_sign_string(self) -> TaggedInternalizedString { self.unchecked_currency_sign_string() }

    #[inline(always)]
    pub unsafe fn currency_string(self) -> TaggedInternalizedString { self.unchecked_currency_string() }

    #[inline(always)]
    pub unsafe fn current_string(self) -> TaggedInternalizedString { self.unchecked_current_string() }

    #[inline(always)]
    pub unsafe fn d_string_2(self) -> TaggedInternalizedString { self.unchecked_d_string_2() }

    #[inline(always)]
    pub unsafe fn date_add_string(self) -> TaggedInternalizedString { self.unchecked_date_add_string() }

    #[inline(always)]
    pub unsafe fn date_from_fields_string(self) -> TaggedInternalizedString { self.unchecked_date_from_fields_string() }

    #[inline(always)]
    pub unsafe fn date_style_string(self) -> TaggedInternalizedString { self.unchecked_date_style_string() }

    #[inline(always)]
    pub unsafe fn date_time_field_string(self) -> TaggedInternalizedString { self.unchecked_date_time_field_string() }

    #[inline(always)]
    pub unsafe fn date_until_string(self) -> TaggedInternalizedString { self.unchecked_date_until_string() }

    #[inline(always)]
    pub unsafe fn date_to_string(self) -> TaggedInternalizedString { self.unchecked_date_to_string() }

    #[inline(always)]
    pub unsafe fn day_of_week_string(self) -> TaggedInternalizedString { self.unchecked_day_of_week_string() }

    #[inline(always)]
    pub unsafe fn day_of_year_string(self) -> TaggedInternalizedString { self.unchecked_day_of_year_string() }

    #[inline(always)]
    pub unsafe fn day_period_string(self) -> TaggedInternalizedString { self.unchecked_day_period_string() }

    #[inline(always)]
    pub unsafe fn day_string(self) -> TaggedInternalizedString { self.unchecked_day_string() }

    #[inline(always)]
    pub unsafe fn days_display_string(self) -> TaggedInternalizedString { self.unchecked_days_display_string() }

    #[inline(always)]
    pub unsafe fn days_in_month_string(self) -> TaggedInternalizedString { self.unchecked_days_in_month_string() }

    #[inline(always)]
    pub unsafe fn days_in_week_string(self) -> TaggedInternalizedString { self.unchecked_days_in_week_string() }

    #[inline(always)]
    pub unsafe fn days_in_year_string(self) -> TaggedInternalizedString { self.unchecked_days_in_year_string() }

    #[inline(always)]
    pub unsafe fn days_string(self) -> TaggedInternalizedString { self.unchecked_days_string() }

    #[inline(always)]
    pub unsafe fn debug_info_map(self) -> TaggedMapReadOnly { self.unchecked_debug_info_map() }

    #[inline(always)]
    pub unsafe fn debug_script_scope_info_map(self) -> TaggedMapReadOnly {
        self.unchecked_debug_script_scope_info_map()
    }

    #[inline(always)]
    pub unsafe fn decimal_string(self) -> TaggedInternalizedString { self.unchecked_decimal_string() }

    #[inline(always)]
    pub unsafe fn default_string(self) -> TaggedInternalizedString { self.unchecked_default_string() }

    #[inline(always)]
    pub unsafe fn defer_string(self) -> TaggedInternalizedString { self.unchecked_defer_string() }

    #[inline(always)]
    pub unsafe fn define_property_string(self) -> TaggedInternalizedString { self.unchecked_define_property_string() }

    #[inline(always)]
    pub unsafe fn delete_property_string(self) -> TaggedInternalizedString { self.unchecked_delete_property_string() }

    #[inline(always)]
    pub unsafe fn descriptor_array_map(self) -> TaggedMapReadOnly { self.unchecked_descriptor_array_map() }

    #[inline(always)]
    pub unsafe fn detached_string(self) -> TaggedInternalizedString { self.unchecked_detached_string() }

    #[inline(always)]
    pub unsafe fn detached_symbol(self) -> TaggedSymbol { self.unchecked_detached_symbol() }

    #[inline(always)]
    pub unsafe fn dialect_string(self) -> TaggedInternalizedString { self.unchecked_dialect_string() }

    #[inline(always)]
    pub unsafe fn dictionary_template_info_map(self) -> TaggedMapReadOnly {
        self.unchecked_dictionary_template_info_map()
    }

    #[inline(always)]
    pub unsafe fn digital_string(self) -> TaggedInternalizedString { self.unchecked_digital_string() }

    #[inline(always)]
    pub unsafe fn direction_string(self) -> TaggedInternalizedString { self.unchecked_direction_string() }

    #[inline(always)]
    pub unsafe fn disambiguation_string(self) -> TaggedInternalizedString { self.unchecked_disambiguation_string() }

    #[inline(always)]
    pub unsafe fn disjunction_string(self) -> TaggedInternalizedString { self.unchecked_disjunction_string() }

    #[inline(always)]
    pub unsafe fn dispose_symbol(self) -> TaggedSymbol { self.unchecked_dispose_symbol() }

    #[inline(always)]
    pub unsafe fn disposed_string(self) -> TaggedInternalizedString { self.unchecked_disposed_string() }

    #[inline(always)]
    pub unsafe fn dollar_string(self) -> TaggedInternalizedString { self.unchecked_dollar_string() }

    #[inline(always)]
    pub unsafe fn done_string(self) -> TaggedInternalizedString { self.unchecked_done_string() }

    #[inline(always)]
    pub unsafe fn dot_all_string(self) -> TaggedInternalizedString { self.unchecked_dot_all_string() }

    #[inline(always)]
    pub unsafe fn dot_brand_string(self) -> TaggedInternalizedString { self.unchecked_dot_brand_string() }

    #[inline(always)]
    pub unsafe fn dot_catch_string(self) -> TaggedInternalizedString { self.unchecked_dot_catch_string() }

    #[inline(always)]
    pub unsafe fn dot_default_string(self) -> TaggedInternalizedString { self.unchecked_dot_default_string() }

    #[inline(always)]
    pub unsafe fn dot_for_string(self) -> TaggedInternalizedString { self.unchecked_dot_for_string() }

    #[inline(always)]
    pub unsafe fn dot_generator_object_string(self) -> TaggedInternalizedString {
        self.unchecked_dot_generator_object_string()
    }

    #[inline(always)]
    pub unsafe fn dot_home_object_string(self) -> TaggedInternalizedString { self.unchecked_dot_home_object_string() }

    #[inline(always)]
    pub unsafe fn dot_new_target_string(self) -> TaggedInternalizedString { self.unchecked_dot_new_target_string() }

    #[inline(always)]
    pub unsafe fn dot_repl_result_string(self) -> TaggedInternalizedString { self.unchecked_dot_repl_result_string() }

    #[inline(always)]
    pub unsafe fn dot_result_string(self) -> TaggedInternalizedString { self.unchecked_dot_result_string() }

    #[inline(always)]
    pub unsafe fn dot_static_home_object_string(self) -> TaggedInternalizedString {
        self.unchecked_dot_static_home_object_string()
    }

    #[inline(always)]
    pub unsafe fn dot_string(self) -> TaggedInternalizedString { self.unchecked_dot_string() }

    #[inline(always)]
    pub unsafe fn dot_switch_tag_string(self) -> TaggedInternalizedString { self.unchecked_dot_switch_tag_string() }

    #[inline(always)]
    pub unsafe fn dot_this_function_string(self) -> TaggedInternalizedString {
        self.unchecked_dot_this_function_string()
    }

    #[inline(always)]
    pub unsafe fn double_quotes_string(self) -> TaggedInternalizedString { self.unchecked_double_quotes_string() }

    #[inline(always)]
    pub unsafe fn double_string_cache_map(self) -> TaggedMapReadOnly { self.unchecked_double_string_cache_map() }

    #[inline(always)]
    pub unsafe fn e_string_2(self) -> TaggedInternalizedString { self.unchecked_e_string_2() }

    #[inline(always)]
    pub unsafe fn eight_string(self) -> TaggedInternalizedString { self.unchecked_eight_string() }

    #[inline(always)]
    pub unsafe fn element_string(self) -> TaggedInternalizedString { self.unchecked_element_string() }

    #[inline(always)]
    pub unsafe fn elements_transition_symbol(self) -> TaggedSymbol { self.unchecked_elements_transition_symbol() }

    #[inline(always)]
    pub unsafe fn embedder_data_array_map(self) -> TaggedMapReadOnly { self.unchecked_embedder_data_array_map() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_array_boilerplate_description(self) -> TaggedArrayBoilerplateDescription {
        self.unchecked_empty_array_boilerplate_description()
    }

    #[inline(always)]
    pub unsafe fn empty_array_list(self) -> TaggedArrayListReadOnly { self.unchecked_empty_array_list() }

    #[inline(always)]
    pub unsafe fn empty_byte_array(self) -> TaggedByteArrayReadOnly { self.unchecked_empty_byte_array() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_closure_feedback_cell_array(self) -> TaggedClosureFeedbackCellArray {
        self.unchecked_empty_closure_feedback_cell_array()
    }

    #[inline(always)]
    pub unsafe fn empty_descriptor_array(self) -> TaggedDescriptorArrayReadOnly {
        self.unchecked_empty_descriptor_array()
    }

    #[inline(always)]
    pub unsafe fn empty_enum_cache(self) -> TaggedEnumCache { self.unchecked_empty_enum_cache() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_feedback_metadata(self) -> TaggedFeedbackMetadata { self.unchecked_empty_feedback_metadata() }

    #[inline(always)]
    pub unsafe fn empty_fixed_array(self) -> TaggedFixedArrayReadOnly { self.unchecked_empty_fixed_array() }

    #[inline(always)]
    pub unsafe fn empty_function_scope_info(self) -> TaggedScopeInfoReadOnly {
        self.unchecked_empty_function_scope_info()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_object_boilerplate_description(self) -> TaggedObjectBoilerplateDescription {
        self.unchecked_empty_object_boilerplate_description()
    }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_map(self) -> TaggedOrderedHashMap { self.unchecked_empty_ordered_hash_map() }

    #[inline(always)]
    pub unsafe fn empty_ordered_hash_set(self) -> TaggedOrderedHashSet { self.unchecked_empty_ordered_hash_set() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn empty_ordered_property_dictionary(self) -> TaggedOrderedNameDictionary {
        self.unchecked_empty_ordered_property_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_property_array(self) -> TaggedPropertyArray { self.unchecked_empty_property_array() }

    #[inline(always)]
    pub unsafe fn empty_property_dictionary(self) -> TaggedNameDictionaryReadOnly {
        self.unchecked_empty_property_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_scope_info(self) -> TaggedScopeInfoReadOnly { self.unchecked_empty_scope_info() }

    #[inline(always)]
    pub unsafe fn empty_slow_element_dictionary(self) -> TaggedNumberDictionaryReadOnly {
        self.unchecked_empty_slow_element_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_string(self) -> TaggedInternalizedString { self.unchecked_empty_string() }

    #[inline(always)]
    pub unsafe fn empty_swiss_property_dictionary(self) -> TaggedSwissNameDictionary {
        self.unchecked_empty_swiss_property_dictionary()
    }

    #[inline(always)]
    pub unsafe fn empty_symbol_table(self) -> TaggedRegisteredSymbolTable { self.unchecked_empty_symbol_table() }

    #[inline(always)]
    pub unsafe fn empty_weak_array_list(self) -> TaggedWeakArrayListReadOnly { self.unchecked_empty_weak_array_list() }

    #[inline(always)]
    pub unsafe fn empty_weak_fixed_array(self) -> TaggedWeakFixedArrayReadOnly {
        self.unchecked_empty_weak_fixed_array()
    }

    #[inline(always)]
    pub unsafe fn end_range_string(self) -> TaggedInternalizedString { self.unchecked_end_range_string() }

    #[inline(always)]
    pub unsafe fn engineering_string(self) -> TaggedInternalizedString { self.unchecked_engineering_string() }

    #[inline(always)]
    pub unsafe fn enum_cache_map(self) -> TaggedMapReadOnly { self.unchecked_enum_cache_map() }

    #[inline(always)]
    pub unsafe fn enumerable_string(self) -> TaggedInternalizedString { self.unchecked_enumerable_string() }

    #[inline(always)]
    pub unsafe fn ephemeron_hash_table_map(self) -> TaggedMapReadOnly { self.unchecked_ephemeron_hash_table_map() }

    #[inline(always)]
    pub unsafe fn epoch_milliseconds_string(self) -> TaggedInternalizedString {
        self.unchecked_epoch_milliseconds_string()
    }

    #[inline(always)]
    pub unsafe fn epoch_nanoseconds_string(self) -> TaggedInternalizedString {
        self.unchecked_epoch_nanoseconds_string()
    }

    #[inline(always)]
    pub unsafe fn equals_string(self) -> TaggedInternalizedString { self.unchecked_equals_string() }

    #[inline(always)]
    pub unsafe fn era_year_string(self) -> TaggedInternalizedString { self.unchecked_era_year_string() }

    #[inline(always)]
    pub unsafe fn era_string(self) -> TaggedInternalizedString { self.unchecked_era_string() }

    #[inline(always)]
    pub unsafe fn error_end_pos_symbol(self) -> TaggedSymbol { self.unchecked_error_end_pos_symbol() }

    #[inline(always)]
    pub unsafe fn error_message_symbol(self) -> TaggedSymbol { self.unchecked_error_message_symbol() }

    #[inline(always)]
    pub unsafe fn error_script_symbol(self) -> TaggedSymbol { self.unchecked_error_script_symbol() }

    #[inline(always)]
    pub unsafe fn error_stack_data_map(self) -> TaggedMapReadOnly { self.unchecked_error_stack_data_map() }

    #[inline(always)]
    pub unsafe fn error_stack_symbol(self) -> TaggedSymbol { self.unchecked_error_stack_symbol() }

    #[inline(always)]
    pub unsafe fn error_start_pos_symbol(self) -> TaggedSymbol { self.unchecked_error_start_pos_symbol() }

    #[inline(always)]
    pub unsafe fn error_string_2(self) -> TaggedInternalizedString { self.unchecked_error_string_2() }

    #[inline(always)]
    pub unsafe fn error_to_string(self) -> TaggedInternalizedString { self.unchecked_error_to_string() }

    #[inline(always)]
    pub unsafe fn errors_string(self) -> TaggedInternalizedString { self.unchecked_errors_string() }

    #[inline(always)]
    pub unsafe fn eval_string(self) -> TaggedInternalizedString { self.unchecked_eval_string() }

    #[inline(always)]
    pub unsafe fn except_zero_string(self) -> TaggedInternalizedString { self.unchecked_except_zero_string() }

    #[inline(always)]
    pub unsafe fn exception(self) -> TaggedExceptionHoleReadOnly { self.unchecked_exception() }

    #[inline(always)]
    pub unsafe fn exception_string(self) -> TaggedInternalizedString { self.unchecked_exception_string() }

    #[inline(always)]
    pub unsafe fn exclamation_mark_string(self) -> TaggedInternalizedString { self.unchecked_exclamation_mark_string() }

    #[inline(always)]
    pub unsafe fn exec_string(self) -> TaggedInternalizedString { self.unchecked_exec_string() }

    #[inline(always)]
    pub unsafe fn expand_string(self) -> TaggedInternalizedString { self.unchecked_expand_string() }

    #[inline(always)]
    pub unsafe fn exponent_integer_string(self) -> TaggedInternalizedString { self.unchecked_exponent_integer_string() }

    #[inline(always)]
    pub unsafe fn exponent_minus_sign_string(self) -> TaggedInternalizedString {
        self.unchecked_exponent_minus_sign_string()
    }

    #[inline(always)]
    pub unsafe fn exponent_separator_string(self) -> TaggedInternalizedString {
        self.unchecked_exponent_separator_string()
    }

    #[inline(always)]
    pub unsafe fn external_internalized_one_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_external_internalized_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn external_internalized_two_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_external_internalized_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn external_map(self) -> TaggedMapReadOnly { self.unchecked_external_map() }

    #[inline(always)]
    pub unsafe fn external_one_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn external_two_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn f_string_2(self) -> TaggedInternalizedString { self.unchecked_f_string_2() }

    #[inline(always)]
    pub unsafe fn fallback_string(self) -> TaggedInternalizedString { self.unchecked_fallback_string() }

    #[inline(always)]
    pub unsafe fn false_string(self) -> TaggedInternalizedString { self.unchecked_false_string() }

    #[inline(always)]
    pub unsafe fn false_value(self) -> TaggedFalse { self.unchecked_false_value() }

    #[inline(always)]
    pub unsafe fn feedback_metadata_map(self) -> TaggedMapReadOnly { self.unchecked_feedback_metadata_map() }

    #[inline(always)]
    pub unsafe fn feedback_vector_map(self) -> TaggedMapReadOnly { self.unchecked_feedback_vector_map() }

    #[inline(always)]
    pub unsafe fn fields_string(self) -> TaggedInternalizedString { self.unchecked_fields_string() }

    #[inline(always)]
    pub unsafe fn first_day_of_week_string(self) -> TaggedInternalizedString {
        self.unchecked_first_day_of_week_string()
    }

    #[inline(always)]
    pub unsafe fn first_day_string(self) -> TaggedInternalizedString { self.unchecked_first_day_string() }

    #[inline(always)]
    pub unsafe fn first_string(self) -> TaggedInternalizedString { self.unchecked_first_string() }

    #[inline(always)]
    pub unsafe fn five_string(self) -> TaggedInternalizedString { self.unchecked_five_string() }

    #[inline(always)]
    pub unsafe fn fixed_array_map(self) -> TaggedMapReadOnly { self.unchecked_fixed_array_map() }

    #[inline(always)]
    pub unsafe fn fixed_cow_array_map(self) -> TaggedMapReadOnly { self.unchecked_fixed_cow_array_map() }

    #[inline(always)]
    pub unsafe fn fixed_double_array_map(self) -> TaggedMapReadOnly { self.unchecked_fixed_double_array_map() }

    #[inline(always)]
    pub unsafe fn flags_string(self) -> TaggedInternalizedString { self.unchecked_flags_string() }

    #[inline(always)]
    pub unsafe fn floor_string(self) -> TaggedInternalizedString { self.unchecked_floor_string() }

    #[inline(always)]
    pub unsafe fn for_in_enumerator_holder_map(self) -> TaggedMapReadOnly {
        self.unchecked_for_in_enumerator_holder_map()
    }

    #[inline(always)]
    pub unsafe fn foreign_map(self) -> TaggedMapReadOnly { self.unchecked_foreign_map() }

    #[inline(always)]
    pub unsafe fn format_matcher_string(self) -> TaggedInternalizedString { self.unchecked_format_matcher_string() }

    #[inline(always)]
    pub unsafe fn format_string(self) -> TaggedInternalizedString { self.unchecked_format_string() }

    #[inline(always)]
    pub unsafe fn four_string(self) -> TaggedInternalizedString { self.unchecked_four_string() }

    #[inline(always)]
    pub unsafe fn fraction_string(self) -> TaggedInternalizedString { self.unchecked_fraction_string() }

    #[inline(always)]
    pub unsafe fn fractional_digits_string(self) -> TaggedInternalizedString {
        self.unchecked_fractional_digits_string()
    }

    #[inline(always)]
    pub unsafe fn fractional_second_digits_string(self) -> TaggedInternalizedString {
        self.unchecked_fractional_second_digits_string()
    }

    #[inline(always)]
    pub unsafe fn fractional_second_string(self) -> TaggedInternalizedString {
        self.unchecked_fractional_second_string()
    }

    #[inline(always)]
    pub unsafe fn free_space_map(self) -> TaggedMapReadOnly { self.unchecked_free_space_map() }

    #[inline(always)]
    pub unsafe fn from_string(self) -> TaggedInternalizedString { self.unchecked_from_string() }

    #[inline(always)]
    pub unsafe fn frozen_symbol(self) -> TaggedSymbol { self.unchecked_frozen_symbol() }

    #[inline(always)]
    pub unsafe fn full_string(self) -> TaggedInternalizedString { self.unchecked_full_string() }

    #[inline(always)]
    pub unsafe fn function_native_code_string(self) -> TaggedInternalizedString {
        self.unchecked_function_native_code_string()
    }

    #[inline(always)]
    pub unsafe fn function_string_2(self) -> TaggedInternalizedString { self.unchecked_function_string_2() }

    #[inline(always)]
    pub unsafe fn function_template_info_map(self) -> TaggedMapReadOnly { self.unchecked_function_template_info_map() }

    #[inline(always)]
    pub unsafe fn function_template_rare_data_map(self) -> TaggedMapReadOnly {
        self.unchecked_function_template_rare_data_map()
    }

    #[inline(always)]
    pub unsafe fn function_to_string(self) -> TaggedInternalizedString { self.unchecked_function_to_string() }

    #[inline(always)]
    pub unsafe fn g_string_2(self) -> TaggedInternalizedString { self.unchecked_g_string_2() }

    #[inline(always)]
    pub unsafe fn get_offset_nanoseconds_for_string(self) -> TaggedInternalizedString {
        self.unchecked_get_offset_nanoseconds_for_string()
    }

    #[inline(always)]
    pub unsafe fn get_own_property_descriptor_string(self) -> TaggedInternalizedString {
        self.unchecked_get_own_property_descriptor_string()
    }

    #[inline(always)]
    pub unsafe fn get_possible_instants_for_string(self) -> TaggedInternalizedString {
        self.unchecked_get_possible_instants_for_string()
    }

    #[inline(always)]
    pub unsafe fn get_prototype_of_string(self) -> TaggedInternalizedString { self.unchecked_get_prototype_of_string() }

    #[inline(always)]
    pub unsafe fn get_time_zone_transition_string(self) -> TaggedInternalizedString {
        self.unchecked_get_time_zone_transition_string()
    }

    #[inline(always)]
    pub unsafe fn get_space_string(self) -> TaggedInternalizedString { self.unchecked_get_space_string() }

    #[inline(always)]
    pub unsafe fn get_string(self) -> TaggedInternalizedString { self.unchecked_get_string() }

    #[inline(always)]
    pub unsafe fn global_this_string(self) -> TaggedInternalizedString { self.unchecked_global_this_string() }

    #[inline(always)]
    pub unsafe fn global_dictionary_map(self) -> TaggedMapReadOnly { self.unchecked_global_dictionary_map() }

    #[inline(always)]
    pub unsafe fn global_property_cell_map(self) -> TaggedMapReadOnly { self.unchecked_global_property_cell_map() }

    #[inline(always)]
    pub unsafe fn global_string(self) -> TaggedInternalizedString { self.unchecked_global_string() }

    #[inline(always)]
    pub unsafe fn global_this_binding_scope_info(self) -> TaggedScopeInfoReadOnly {
        self.unchecked_global_this_binding_scope_info()
    }

    #[inline(always)]
    pub unsafe fn granularity_string(self) -> TaggedInternalizedString { self.unchecked_granularity_string() }

    #[inline(always)]
    pub unsafe fn grapheme_string(self) -> TaggedInternalizedString { self.unchecked_grapheme_string() }

    #[inline(always)]
    pub unsafe fn greater_than_string(self) -> TaggedInternalizedString { self.unchecked_greater_than_string() }

    #[inline(always)]
    pub unsafe fn group_string(self) -> TaggedInternalizedString { self.unchecked_group_string() }

    #[inline(always)]
    pub unsafe fn groups_string(self) -> TaggedInternalizedString { self.unchecked_groups_string() }

    #[inline(always)]
    pub unsafe fn growable_string(self) -> TaggedInternalizedString { self.unchecked_growable_string() }

    #[inline(always)]
    pub unsafe fn h11_string(self) -> TaggedInternalizedString { self.unchecked_h11_string() }

    #[inline(always)]
    pub unsafe fn h12_string(self) -> TaggedInternalizedString { self.unchecked_h12_string() }

    #[inline(always)]
    pub unsafe fn h23_string(self) -> TaggedInternalizedString { self.unchecked_h23_string() }

    #[inline(always)]
    pub unsafe fn h24_string(self) -> TaggedInternalizedString { self.unchecked_h24_string() }

    #[inline(always)]
    pub unsafe fn h_string_2(self) -> TaggedInternalizedString { self.unchecked_h_string_2() }

    #[inline(always)]
    pub unsafe fn half_ceil_string(self) -> TaggedInternalizedString { self.unchecked_half_ceil_string() }

    #[inline(always)]
    pub unsafe fn half_even_string(self) -> TaggedInternalizedString { self.unchecked_half_even_string() }

    #[inline(always)]
    pub unsafe fn half_expand_string(self) -> TaggedInternalizedString { self.unchecked_half_expand_string() }

    #[inline(always)]
    pub unsafe fn half_floor_string(self) -> TaggedInternalizedString { self.unchecked_half_floor_string() }

    #[inline(always)]
    pub unsafe fn half_trunc_string(self) -> TaggedInternalizedString { self.unchecked_half_trunc_string() }

    #[inline(always)]
    pub unsafe fn has_indices_string(self) -> TaggedInternalizedString { self.unchecked_has_indices_string() }

    #[inline(always)]
    pub unsafe fn has_instance_symbol(self) -> TaggedSymbol { self.unchecked_has_instance_symbol() }

    #[inline(always)]
    pub unsafe fn has_string(self) -> TaggedInternalizedString { self.unchecked_has_string() }

    #[inline(always)]
    pub unsafe fn hash_seed(self) -> TaggedHashSeedWrapper { self.unchecked_hash_seed() }

    #[inline(always)]
    pub unsafe fn hash_seed_wrapper_map(self) -> TaggedMapReadOnly { self.unchecked_hash_seed_wrapper_map() }

    #[inline(always)]
    pub unsafe fn hash_string(self) -> TaggedInternalizedString { self.unchecked_hash_string() }

    #[inline(always)]
    pub unsafe fn hash_table_hole_value(self) -> TaggedHashTableHole { self.unchecked_hash_table_hole_value() }

    #[inline(always)]
    pub unsafe fn hash_table_map(self) -> TaggedMapReadOnly { self.unchecked_hash_table_map() }

    #[inline(always)]
    pub unsafe fn heap_number_map(self) -> TaggedMapReadOnly { self.unchecked_heap_number_map() }

    #[inline(always)]
    pub unsafe fn hole_map(self) -> TaggedMapReadOnly { self.unchecked_hole_map() }

    #[inline(always)]
    pub unsafe fn hole_nan_value(self) -> TaggedHeapNumberReadOnly { self.unchecked_hole_nan_value() }

    #[inline(always)]
    pub unsafe fn hour12_string(self) -> TaggedInternalizedString { self.unchecked_hour12_string() }

    #[inline(always)]
    pub unsafe fn hour_cycle_string(self) -> TaggedInternalizedString { self.unchecked_hour_cycle_string() }

    #[inline(always)]
    pub unsafe fn hour_cycles_string(self) -> TaggedInternalizedString { self.unchecked_hour_cycles_string() }

    #[inline(always)]
    pub unsafe fn hour_string(self) -> TaggedInternalizedString { self.unchecked_hour_string() }

    #[inline(always)]
    pub unsafe fn hours_display_string(self) -> TaggedInternalizedString { self.unchecked_hours_display_string() }

    #[inline(always)]
    pub unsafe fn hours_in_day_string(self) -> TaggedInternalizedString { self.unchecked_hours_in_day_string() }

    #[inline(always)]
    pub unsafe fn hours_string(self) -> TaggedInternalizedString { self.unchecked_hours_string() }

    #[inline(always)]
    pub unsafe fn i_string_2(self) -> TaggedInternalizedString { self.unchecked_i_string_2() }

    #[inline(always)]
    pub unsafe fn id_string(self) -> TaggedInternalizedString { self.unchecked_id_string() }

    #[inline(always)]
    pub unsafe fn ideo_string(self) -> TaggedInternalizedString { self.unchecked_ideo_string() }

    #[inline(always)]
    pub unsafe fn ignore_case_string(self) -> TaggedInternalizedString { self.unchecked_ignore_case_string() }

    #[inline(always)]
    pub unsafe fn ignore_punctuation_string(self) -> TaggedInternalizedString {
        self.unchecked_ignore_punctuation_string()
    }

    #[inline(always)]
    pub unsafe fn illegal_access_string(self) -> TaggedInternalizedString { self.unchecked_illegal_access_string() }

    #[inline(always)]
    pub unsafe fn illegal_argument_string(self) -> TaggedInternalizedString { self.unchecked_illegal_argument_string() }

    #[inline(always)]
    pub unsafe fn immutable_string(self) -> TaggedInternalizedString { self.unchecked_immutable_string() }

    #[inline(always)]
    pub unsafe fn in_leap_year_string(self) -> TaggedInternalizedString { self.unchecked_in_leap_year_string() }

    #[inline(always)]
    pub unsafe fn index_string(self) -> TaggedInternalizedString { self.unchecked_index_string() }

    #[inline(always)]
    pub unsafe fn indices_string(self) -> TaggedInternalizedString { self.unchecked_indices_string() }

    #[inline(always)]
    pub unsafe fn infinity_string_2(self) -> TaggedInternalizedString { self.unchecked_infinity_string_2() }

    #[inline(always)]
    pub unsafe fn infinity_value(self) -> TaggedHeapNumberReadOnly { self.unchecked_infinity_value() }

    #[inline(always)]
    pub unsafe fn input_string(self) -> TaggedInternalizedString { self.unchecked_input_string() }

    #[inline(always)]
    pub unsafe fn instance_members_initializer_string(self) -> TaggedInternalizedString {
        self.unchecked_instance_members_initializer_string()
    }

    #[inline(always)]
    pub unsafe fn instruction_stream_map(self) -> TaggedMapReadOnly { self.unchecked_instruction_stream_map() }

    #[inline(always)]
    pub unsafe fn integer_string(self) -> TaggedInternalizedString { self.unchecked_integer_string() }

    #[inline(always)]
    pub unsafe fn interceptor_info_map(self) -> TaggedMapReadOnly { self.unchecked_interceptor_info_map() }

    #[inline(always)]
    pub unsafe fn internalized_one_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_internalized_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn internalized_two_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_internalized_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn interpreter_data_map(self) -> TaggedMapReadOnly { self.unchecked_interpreter_data_map() }

    #[inline(always)]
    pub unsafe fn interpreter_trampoline_symbol(self) -> TaggedSymbol { self.unchecked_interpreter_trampoline_symbol() }

    #[inline(always)]
    pub unsafe fn intl_fallback_symbol(self) -> TaggedSymbol { self.unchecked_intl_fallback_symbol() }

    #[inline(always)]
    pub unsafe fn invalid_prototype_validity_cell(self) -> TaggedCellReadOnly {
        self.unchecked_invalid_prototype_validity_cell()
    }

    #[inline(always)]
    pub unsafe fn ir_regexp_data_map(self) -> TaggedMapReadOnly { self.unchecked_ir_regexp_data_map() }

    #[inline(always)]
    pub unsafe fn is_extensible_string(self) -> TaggedInternalizedString { self.unchecked_is_extensible_string() }

    #[inline(always)]
    pub unsafe fn is_word_like_string(self) -> TaggedInternalizedString { self.unchecked_is_word_like_string() }

    #[inline(always)]
    pub unsafe fn is_concat_spreadable_symbol(self) -> TaggedSymbol { self.unchecked_is_concat_spreadable_symbol() }

    #[inline(always)]
    pub unsafe fn iso8601_string(self) -> TaggedInternalizedString { self.unchecked_iso8601_string() }

    #[inline(always)]
    pub unsafe fn iso_day_string(self) -> TaggedInternalizedString { self.unchecked_iso_day_string() }

    #[inline(always)]
    pub unsafe fn iso_hour_string(self) -> TaggedInternalizedString { self.unchecked_iso_hour_string() }

    #[inline(always)]
    pub unsafe fn iso_microsecond_string(self) -> TaggedInternalizedString { self.unchecked_iso_microsecond_string() }

    #[inline(always)]
    pub unsafe fn iso_millisecond_string(self) -> TaggedInternalizedString { self.unchecked_iso_millisecond_string() }

    #[inline(always)]
    pub unsafe fn iso_minute_string(self) -> TaggedInternalizedString { self.unchecked_iso_minute_string() }

    #[inline(always)]
    pub unsafe fn iso_month_string(self) -> TaggedInternalizedString { self.unchecked_iso_month_string() }

    #[inline(always)]
    pub unsafe fn iso_nanosecond_string(self) -> TaggedInternalizedString { self.unchecked_iso_nanosecond_string() }

    #[inline(always)]
    pub unsafe fn iso_second_string(self) -> TaggedInternalizedString { self.unchecked_iso_second_string() }

    #[inline(always)]
    pub unsafe fn iso_year_string(self) -> TaggedInternalizedString { self.unchecked_iso_year_string() }

    #[inline(always)]
    pub unsafe fn iterator_symbol(self) -> TaggedSymbol { self.unchecked_iterator_symbol() }

    #[inline(always)]
    pub unsafe fn j_string_2(self) -> TaggedInternalizedString { self.unchecked_j_string_2() }

    #[inline(always)]
    pub unsafe fn js_memory_estimate_string(self) -> TaggedInternalizedString {
        self.unchecked_js_memory_estimate_string()
    }

    #[inline(always)]
    pub unsafe fn js_memory_range_string(self) -> TaggedInternalizedString { self.unchecked_js_memory_range_string() }

    #[inline(always)]
    pub unsafe fn k_string_2(self) -> TaggedInternalizedString { self.unchecked_k_string_2() }

    #[inline(always)]
    pub unsafe fn kana_string(self) -> TaggedInternalizedString { self.unchecked_kana_string() }

    #[inline(always)]
    pub unsafe fn keys_string(self) -> TaggedInternalizedString { self.unchecked_keys_string() }

    #[inline(always)]
    pub unsafe fn l_string_2(self) -> TaggedInternalizedString { self.unchecked_l_string_2() }

    #[inline(always)]
    pub unsafe fn language_display_string(self) -> TaggedInternalizedString { self.unchecked_language_display_string() }

    #[inline(always)]
    pub unsafe fn language_string(self) -> TaggedInternalizedString { self.unchecked_language_string() }

    #[inline(always)]
    pub unsafe fn largest_unit_string(self) -> TaggedInternalizedString { self.unchecked_largest_unit_string() }

    #[inline(always)]
    pub unsafe fn last_index_string(self) -> TaggedInternalizedString { self.unchecked_last_index_string() }

    #[inline(always)]
    pub unsafe fn last_chunk_handling_string(self) -> TaggedInternalizedString {
        self.unchecked_last_chunk_handling_string()
    }

    #[inline(always)]
    pub unsafe fn latin1_80_string(self) -> TaggedInternalizedString { self.unchecked_latin1_80_string() }

    #[inline(always)]
    pub unsafe fn latin1_81_string(self) -> TaggedInternalizedString { self.unchecked_latin1_81_string() }

    #[inline(always)]
    pub unsafe fn latin1_82_string(self) -> TaggedInternalizedString { self.unchecked_latin1_82_string() }

    #[inline(always)]
    pub unsafe fn latin1_83_string(self) -> TaggedInternalizedString { self.unchecked_latin1_83_string() }

    #[inline(always)]
    pub unsafe fn latin1_84_string(self) -> TaggedInternalizedString { self.unchecked_latin1_84_string() }

    #[inline(always)]
    pub unsafe fn latin1_85_string(self) -> TaggedInternalizedString { self.unchecked_latin1_85_string() }

    #[inline(always)]
    pub unsafe fn latin1_86_string(self) -> TaggedInternalizedString { self.unchecked_latin1_86_string() }

    #[inline(always)]
    pub unsafe fn latin1_87_string(self) -> TaggedInternalizedString { self.unchecked_latin1_87_string() }

    #[inline(always)]
    pub unsafe fn latin1_88_string(self) -> TaggedInternalizedString { self.unchecked_latin1_88_string() }

    #[inline(always)]
    pub unsafe fn latin1_89_string(self) -> TaggedInternalizedString { self.unchecked_latin1_89_string() }

    #[inline(always)]
    pub unsafe fn latin1_8a_string(self) -> TaggedInternalizedString { self.unchecked_latin1_8a_string() }

    #[inline(always)]
    pub unsafe fn latin1_8b_string(self) -> TaggedInternalizedString { self.unchecked_latin1_8b_string() }

    #[inline(always)]
    pub unsafe fn latin1_8c_string(self) -> TaggedInternalizedString { self.unchecked_latin1_8c_string() }

    #[inline(always)]
    pub unsafe fn latin1_8d_string(self) -> TaggedInternalizedString { self.unchecked_latin1_8d_string() }

    #[inline(always)]
    pub unsafe fn latin1_8e_string(self) -> TaggedInternalizedString { self.unchecked_latin1_8e_string() }

    #[inline(always)]
    pub unsafe fn latin1_8f_string(self) -> TaggedInternalizedString { self.unchecked_latin1_8f_string() }

    #[inline(always)]
    pub unsafe fn latin1_90_string(self) -> TaggedInternalizedString { self.unchecked_latin1_90_string() }

    #[inline(always)]
    pub unsafe fn latin1_91_string(self) -> TaggedInternalizedString { self.unchecked_latin1_91_string() }

    #[inline(always)]
    pub unsafe fn latin1_92_string(self) -> TaggedInternalizedString { self.unchecked_latin1_92_string() }

    #[inline(always)]
    pub unsafe fn latin1_93_string(self) -> TaggedInternalizedString { self.unchecked_latin1_93_string() }

    #[inline(always)]
    pub unsafe fn latin1_94_string(self) -> TaggedInternalizedString { self.unchecked_latin1_94_string() }

    #[inline(always)]
    pub unsafe fn latin1_95_string(self) -> TaggedInternalizedString { self.unchecked_latin1_95_string() }

    #[inline(always)]
    pub unsafe fn latin1_96_string(self) -> TaggedInternalizedString { self.unchecked_latin1_96_string() }

    #[inline(always)]
    pub unsafe fn latin1_97_string(self) -> TaggedInternalizedString { self.unchecked_latin1_97_string() }

    #[inline(always)]
    pub unsafe fn latin1_98_string(self) -> TaggedInternalizedString { self.unchecked_latin1_98_string() }

    #[inline(always)]
    pub unsafe fn latin1_99_string(self) -> TaggedInternalizedString { self.unchecked_latin1_99_string() }

    #[inline(always)]
    pub unsafe fn latin1_9a_string(self) -> TaggedInternalizedString { self.unchecked_latin1_9a_string() }

    #[inline(always)]
    pub unsafe fn latin1_9b_string(self) -> TaggedInternalizedString { self.unchecked_latin1_9b_string() }

    #[inline(always)]
    pub unsafe fn latin1_9c_string(self) -> TaggedInternalizedString { self.unchecked_latin1_9c_string() }

    #[inline(always)]
    pub unsafe fn latin1_9d_string(self) -> TaggedInternalizedString { self.unchecked_latin1_9d_string() }

    #[inline(always)]
    pub unsafe fn latin1_9e_string(self) -> TaggedInternalizedString { self.unchecked_latin1_9e_string() }

    #[inline(always)]
    pub unsafe fn latin1_9f_string(self) -> TaggedInternalizedString { self.unchecked_latin1_9f_string() }

    #[inline(always)]
    pub unsafe fn latin1_a0_string(self) -> TaggedInternalizedString { self.unchecked_latin1_a0_string() }

    #[inline(always)]
    pub unsafe fn latin1_a1_string(self) -> TaggedInternalizedString { self.unchecked_latin1_a1_string() }

    #[inline(always)]
    pub unsafe fn latin1_a2_string(self) -> TaggedInternalizedString { self.unchecked_latin1_a2_string() }

    #[inline(always)]
    pub unsafe fn latin1_a3_string(self) -> TaggedInternalizedString { self.unchecked_latin1_a3_string() }

    #[inline(always)]
    pub unsafe fn latin1_a4_string(self) -> TaggedInternalizedString { self.unchecked_latin1_a4_string() }

    #[inline(always)]
    pub unsafe fn latin1_a5_string(self) -> TaggedInternalizedString { self.unchecked_latin1_a5_string() }

    #[inline(always)]
    pub unsafe fn latin1_a6_string(self) -> TaggedInternalizedString { self.unchecked_latin1_a6_string() }

    #[inline(always)]
    pub unsafe fn latin1_a7_string(self) -> TaggedInternalizedString { self.unchecked_latin1_a7_string() }

    #[inline(always)]
    pub unsafe fn latin1_a8_string(self) -> TaggedInternalizedString { self.unchecked_latin1_a8_string() }

    #[inline(always)]
    pub unsafe fn latin1_a9_string(self) -> TaggedInternalizedString { self.unchecked_latin1_a9_string() }

    #[inline(always)]
    pub unsafe fn latin1_aa_string(self) -> TaggedInternalizedString { self.unchecked_latin1_aa_string() }

    #[inline(always)]
    pub unsafe fn latin1_ab_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ab_string() }

    #[inline(always)]
    pub unsafe fn latin1_ac_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ac_string() }

    #[inline(always)]
    pub unsafe fn latin1_ad_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ad_string() }

    #[inline(always)]
    pub unsafe fn latin1_ae_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ae_string() }

    #[inline(always)]
    pub unsafe fn latin1_af_string(self) -> TaggedInternalizedString { self.unchecked_latin1_af_string() }

    #[inline(always)]
    pub unsafe fn latin1_b0_string(self) -> TaggedInternalizedString { self.unchecked_latin1_b0_string() }

    #[inline(always)]
    pub unsafe fn latin1_b1_string(self) -> TaggedInternalizedString { self.unchecked_latin1_b1_string() }

    #[inline(always)]
    pub unsafe fn latin1_b2_string(self) -> TaggedInternalizedString { self.unchecked_latin1_b2_string() }

    #[inline(always)]
    pub unsafe fn latin1_b3_string(self) -> TaggedInternalizedString { self.unchecked_latin1_b3_string() }

    #[inline(always)]
    pub unsafe fn latin1_b4_string(self) -> TaggedInternalizedString { self.unchecked_latin1_b4_string() }

    #[inline(always)]
    pub unsafe fn latin1_b5_string(self) -> TaggedInternalizedString { self.unchecked_latin1_b5_string() }

    #[inline(always)]
    pub unsafe fn latin1_b6_string(self) -> TaggedInternalizedString { self.unchecked_latin1_b6_string() }

    #[inline(always)]
    pub unsafe fn latin1_b7_string(self) -> TaggedInternalizedString { self.unchecked_latin1_b7_string() }

    #[inline(always)]
    pub unsafe fn latin1_b8_string(self) -> TaggedInternalizedString { self.unchecked_latin1_b8_string() }

    #[inline(always)]
    pub unsafe fn latin1_b9_string(self) -> TaggedInternalizedString { self.unchecked_latin1_b9_string() }

    #[inline(always)]
    pub unsafe fn latin1_ba_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ba_string() }

    #[inline(always)]
    pub unsafe fn latin1_bb_string(self) -> TaggedInternalizedString { self.unchecked_latin1_bb_string() }

    #[inline(always)]
    pub unsafe fn latin1_bc_string(self) -> TaggedInternalizedString { self.unchecked_latin1_bc_string() }

    #[inline(always)]
    pub unsafe fn latin1_bd_string(self) -> TaggedInternalizedString { self.unchecked_latin1_bd_string() }

    #[inline(always)]
    pub unsafe fn latin1_be_string(self) -> TaggedInternalizedString { self.unchecked_latin1_be_string() }

    #[inline(always)]
    pub unsafe fn latin1_bf_string(self) -> TaggedInternalizedString { self.unchecked_latin1_bf_string() }

    #[inline(always)]
    pub unsafe fn latin1_c0_string(self) -> TaggedInternalizedString { self.unchecked_latin1_c0_string() }

    #[inline(always)]
    pub unsafe fn latin1_c1_string(self) -> TaggedInternalizedString { self.unchecked_latin1_c1_string() }

    #[inline(always)]
    pub unsafe fn latin1_c2_string(self) -> TaggedInternalizedString { self.unchecked_latin1_c2_string() }

    #[inline(always)]
    pub unsafe fn latin1_c3_string(self) -> TaggedInternalizedString { self.unchecked_latin1_c3_string() }

    #[inline(always)]
    pub unsafe fn latin1_c4_string(self) -> TaggedInternalizedString { self.unchecked_latin1_c4_string() }

    #[inline(always)]
    pub unsafe fn latin1_c5_string(self) -> TaggedInternalizedString { self.unchecked_latin1_c5_string() }

    #[inline(always)]
    pub unsafe fn latin1_c6_string(self) -> TaggedInternalizedString { self.unchecked_latin1_c6_string() }

    #[inline(always)]
    pub unsafe fn latin1_c7_string(self) -> TaggedInternalizedString { self.unchecked_latin1_c7_string() }

    #[inline(always)]
    pub unsafe fn latin1_c8_string(self) -> TaggedInternalizedString { self.unchecked_latin1_c8_string() }

    #[inline(always)]
    pub unsafe fn latin1_c9_string(self) -> TaggedInternalizedString { self.unchecked_latin1_c9_string() }

    #[inline(always)]
    pub unsafe fn latin1_ca_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ca_string() }

    #[inline(always)]
    pub unsafe fn latin1_cb_string(self) -> TaggedInternalizedString { self.unchecked_latin1_cb_string() }

    #[inline(always)]
    pub unsafe fn latin1_cc_string(self) -> TaggedInternalizedString { self.unchecked_latin1_cc_string() }

    #[inline(always)]
    pub unsafe fn latin1_cd_string(self) -> TaggedInternalizedString { self.unchecked_latin1_cd_string() }

    #[inline(always)]
    pub unsafe fn latin1_ce_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ce_string() }

    #[inline(always)]
    pub unsafe fn latin1_cf_string(self) -> TaggedInternalizedString { self.unchecked_latin1_cf_string() }

    #[inline(always)]
    pub unsafe fn latin1_d0_string(self) -> TaggedInternalizedString { self.unchecked_latin1_d0_string() }

    #[inline(always)]
    pub unsafe fn latin1_d1_string(self) -> TaggedInternalizedString { self.unchecked_latin1_d1_string() }

    #[inline(always)]
    pub unsafe fn latin1_d2_string(self) -> TaggedInternalizedString { self.unchecked_latin1_d2_string() }

    #[inline(always)]
    pub unsafe fn latin1_d3_string(self) -> TaggedInternalizedString { self.unchecked_latin1_d3_string() }

    #[inline(always)]
    pub unsafe fn latin1_d4_string(self) -> TaggedInternalizedString { self.unchecked_latin1_d4_string() }

    #[inline(always)]
    pub unsafe fn latin1_d5_string(self) -> TaggedInternalizedString { self.unchecked_latin1_d5_string() }

    #[inline(always)]
    pub unsafe fn latin1_d6_string(self) -> TaggedInternalizedString { self.unchecked_latin1_d6_string() }

    #[inline(always)]
    pub unsafe fn latin1_d7_string(self) -> TaggedInternalizedString { self.unchecked_latin1_d7_string() }

    #[inline(always)]
    pub unsafe fn latin1_d8_string(self) -> TaggedInternalizedString { self.unchecked_latin1_d8_string() }

    #[inline(always)]
    pub unsafe fn latin1_d9_string(self) -> TaggedInternalizedString { self.unchecked_latin1_d9_string() }

    #[inline(always)]
    pub unsafe fn latin1_da_string(self) -> TaggedInternalizedString { self.unchecked_latin1_da_string() }

    #[inline(always)]
    pub unsafe fn latin1_db_string(self) -> TaggedInternalizedString { self.unchecked_latin1_db_string() }

    #[inline(always)]
    pub unsafe fn latin1_dc_string(self) -> TaggedInternalizedString { self.unchecked_latin1_dc_string() }

    #[inline(always)]
    pub unsafe fn latin1_dd_string(self) -> TaggedInternalizedString { self.unchecked_latin1_dd_string() }

    #[inline(always)]
    pub unsafe fn latin1_de_string(self) -> TaggedInternalizedString { self.unchecked_latin1_de_string() }

    #[inline(always)]
    pub unsafe fn latin1_df_string(self) -> TaggedInternalizedString { self.unchecked_latin1_df_string() }

    #[inline(always)]
    pub unsafe fn latin1_e0_string(self) -> TaggedInternalizedString { self.unchecked_latin1_e0_string() }

    #[inline(always)]
    pub unsafe fn latin1_e1_string(self) -> TaggedInternalizedString { self.unchecked_latin1_e1_string() }

    #[inline(always)]
    pub unsafe fn latin1_e2_string(self) -> TaggedInternalizedString { self.unchecked_latin1_e2_string() }

    #[inline(always)]
    pub unsafe fn latin1_e3_string(self) -> TaggedInternalizedString { self.unchecked_latin1_e3_string() }

    #[inline(always)]
    pub unsafe fn latin1_e4_string(self) -> TaggedInternalizedString { self.unchecked_latin1_e4_string() }

    #[inline(always)]
    pub unsafe fn latin1_e5_string(self) -> TaggedInternalizedString { self.unchecked_latin1_e5_string() }

    #[inline(always)]
    pub unsafe fn latin1_e6_string(self) -> TaggedInternalizedString { self.unchecked_latin1_e6_string() }

    #[inline(always)]
    pub unsafe fn latin1_e7_string(self) -> TaggedInternalizedString { self.unchecked_latin1_e7_string() }

    #[inline(always)]
    pub unsafe fn latin1_e8_string(self) -> TaggedInternalizedString { self.unchecked_latin1_e8_string() }

    #[inline(always)]
    pub unsafe fn latin1_e9_string(self) -> TaggedInternalizedString { self.unchecked_latin1_e9_string() }

    #[inline(always)]
    pub unsafe fn latin1_ea_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ea_string() }

    #[inline(always)]
    pub unsafe fn latin1_eb_string(self) -> TaggedInternalizedString { self.unchecked_latin1_eb_string() }

    #[inline(always)]
    pub unsafe fn latin1_ec_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ec_string() }

    #[inline(always)]
    pub unsafe fn latin1_ed_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ed_string() }

    #[inline(always)]
    pub unsafe fn latin1_ee_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ee_string() }

    #[inline(always)]
    pub unsafe fn latin1_ef_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ef_string() }

    #[inline(always)]
    pub unsafe fn latin1_f0_string(self) -> TaggedInternalizedString { self.unchecked_latin1_f0_string() }

    #[inline(always)]
    pub unsafe fn latin1_f1_string(self) -> TaggedInternalizedString { self.unchecked_latin1_f1_string() }

    #[inline(always)]
    pub unsafe fn latin1_f2_string(self) -> TaggedInternalizedString { self.unchecked_latin1_f2_string() }

    #[inline(always)]
    pub unsafe fn latin1_f3_string(self) -> TaggedInternalizedString { self.unchecked_latin1_f3_string() }

    #[inline(always)]
    pub unsafe fn latin1_f4_string(self) -> TaggedInternalizedString { self.unchecked_latin1_f4_string() }

    #[inline(always)]
    pub unsafe fn latin1_f5_string(self) -> TaggedInternalizedString { self.unchecked_latin1_f5_string() }

    #[inline(always)]
    pub unsafe fn latin1_f6_string(self) -> TaggedInternalizedString { self.unchecked_latin1_f6_string() }

    #[inline(always)]
    pub unsafe fn latin1_f7_string(self) -> TaggedInternalizedString { self.unchecked_latin1_f7_string() }

    #[inline(always)]
    pub unsafe fn latin1_f8_string(self) -> TaggedInternalizedString { self.unchecked_latin1_f8_string() }

    #[inline(always)]
    pub unsafe fn latin1_f9_string(self) -> TaggedInternalizedString { self.unchecked_latin1_f9_string() }

    #[inline(always)]
    pub unsafe fn latin1_fa_string(self) -> TaggedInternalizedString { self.unchecked_latin1_fa_string() }

    #[inline(always)]
    pub unsafe fn latin1_fb_string(self) -> TaggedInternalizedString { self.unchecked_latin1_fb_string() }

    #[inline(always)]
    pub unsafe fn latin1_fc_string(self) -> TaggedInternalizedString { self.unchecked_latin1_fc_string() }

    #[inline(always)]
    pub unsafe fn latin1_fd_string(self) -> TaggedInternalizedString { self.unchecked_latin1_fd_string() }

    #[inline(always)]
    pub unsafe fn latin1_fe_string(self) -> TaggedInternalizedString { self.unchecked_latin1_fe_string() }

    #[inline(always)]
    pub unsafe fn latin1_ff_string(self) -> TaggedInternalizedString { self.unchecked_latin1_ff_string() }

    #[inline(always)]
    pub unsafe fn length_string(self) -> TaggedInternalizedString { self.unchecked_length_string() }

    #[inline(always)]
    pub unsafe fn less_precision_string(self) -> TaggedInternalizedString { self.unchecked_less_precision_string() }

    #[inline(always)]
    pub unsafe fn less_than_string(self) -> TaggedInternalizedString { self.unchecked_less_than_string() }

    #[inline(always)]
    pub unsafe fn let_string(self) -> TaggedInternalizedString { self.unchecked_let_string() }

    #[inline(always)]
    pub unsafe fn letter_string(self) -> TaggedInternalizedString { self.unchecked_letter_string() }

    #[inline(always)]
    pub unsafe fn line_string(self) -> TaggedInternalizedString { self.unchecked_line_string() }

    #[inline(always)]
    pub unsafe fn linear_string(self) -> TaggedInternalizedString { self.unchecked_linear_string() }

    #[inline(always)]
    pub unsafe fn list_string(self) -> TaggedInternalizedString { self.unchecked_list_string() }

    #[inline(always)]
    pub unsafe fn literal_string(self) -> TaggedInternalizedString { self.unchecked_literal_string() }

    #[inline(always)]
    pub unsafe fn load_handler1_map(self) -> TaggedMapReadOnly { self.unchecked_load_handler1_map() }

    #[inline(always)]
    pub unsafe fn load_handler2_map(self) -> TaggedMapReadOnly { self.unchecked_load_handler2_map() }

    #[inline(always)]
    pub unsafe fn load_handler3_map(self) -> TaggedMapReadOnly { self.unchecked_load_handler3_map() }

    #[inline(always)]
    pub unsafe fn load_handler4_map(self) -> TaggedMapReadOnly { self.unchecked_load_handler4_map() }

    #[inline(always)]
    pub unsafe fn load_handler5_map(self) -> TaggedMapReadOnly { self.unchecked_load_handler5_map() }

    #[inline(always)]
    pub unsafe fn locale_matcher_string(self) -> TaggedInternalizedString { self.unchecked_locale_matcher_string() }

    #[inline(always)]
    pub unsafe fn locale_string(self) -> TaggedInternalizedString { self.unchecked_locale_string() }

    #[inline(always)]
    pub unsafe fn long_string(self) -> TaggedInternalizedString { self.unchecked_long_string() }

    #[inline(always)]
    pub unsafe fn loose_string(self) -> TaggedInternalizedString { self.unchecked_loose_string() }

    #[inline(always)]
    pub unsafe fn lower_string(self) -> TaggedInternalizedString { self.unchecked_lower_string() }

    #[inline(always)]
    pub unsafe fn ltr_string(self) -> TaggedInternalizedString { self.unchecked_ltr_string() }

    #[inline(always)]
    pub unsafe fn m_string_2(self) -> TaggedInternalizedString { self.unchecked_m_string_2() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn many_closures_cell(self) -> TaggedFeedbackCell { self.unchecked_many_closures_cell() }

    #[inline(always)]
    pub unsafe fn many_closures_cell_map(self) -> TaggedMapReadOnly { self.unchecked_many_closures_cell_map() }

    #[inline(always)]
    pub unsafe fn match_all_symbol(self) -> TaggedSymbol { self.unchecked_match_all_symbol() }

    #[inline(always)]
    pub unsafe fn match_symbol(self) -> TaggedSymbol { self.unchecked_match_symbol() }

    #[inline(always)]
    pub unsafe fn max_byte_length_string(self) -> TaggedInternalizedString { self.unchecked_max_byte_length_string() }

    #[inline(always)]
    pub unsafe fn max_safe_integer(self) -> TaggedHeapNumberReadOnly { self.unchecked_max_safe_integer() }

    #[inline(always)]
    pub unsafe fn max_uint_32(self) -> TaggedHeapNumberReadOnly { self.unchecked_max_uint_32() }

    #[inline(always)]
    pub unsafe fn maximum_fraction_digits_string(self) -> TaggedInternalizedString {
        self.unchecked_maximum_fraction_digits_string()
    }

    #[inline(always)]
    pub unsafe fn maximum_significant_digits_string(self) -> TaggedInternalizedString {
        self.unchecked_maximum_significant_digits_string()
    }

    #[inline(always)]
    pub unsafe fn medium_string(self) -> TaggedInternalizedString { self.unchecked_medium_string() }

    #[inline(always)]
    pub unsafe fn mega_dom_handler_map(self) -> TaggedMapReadOnly { self.unchecked_mega_dom_handler_map() }

    #[inline(always)]
    pub unsafe fn mega_dom_symbol(self) -> TaggedSymbol { self.unchecked_mega_dom_symbol() }

    #[inline(always)]
    pub unsafe fn megamorphic_symbol(self) -> TaggedSymbol { self.unchecked_megamorphic_symbol() }

    #[inline(always)]
    pub unsafe fn merge_fields_string(self) -> TaggedInternalizedString { self.unchecked_merge_fields_string() }

    #[inline(always)]
    pub unsafe fn message_object_map(self) -> TaggedMapReadOnly { self.unchecked_message_object_map() }

    #[inline(always)]
    pub unsafe fn message_string(self) -> TaggedInternalizedString { self.unchecked_message_string() }

    #[inline(always)]
    pub unsafe fn meta_map(self) -> TaggedMapReadOnly { self.unchecked_meta_map() }

    #[inline(always)]
    pub unsafe fn meta_string(self) -> TaggedInternalizedString { self.unchecked_meta_string() }

    #[inline(always)]
    pub unsafe fn microsecond_string(self) -> TaggedInternalizedString { self.unchecked_microsecond_string() }

    #[inline(always)]
    pub unsafe fn microseconds_display_string(self) -> TaggedInternalizedString {
        self.unchecked_microseconds_display_string()
    }

    #[inline(always)]
    pub unsafe fn microseconds_string(self) -> TaggedInternalizedString { self.unchecked_microseconds_string() }

    #[inline(always)]
    pub unsafe fn millisecond_string(self) -> TaggedInternalizedString { self.unchecked_millisecond_string() }

    #[inline(always)]
    pub unsafe fn milliseconds_display_string(self) -> TaggedInternalizedString {
        self.unchecked_milliseconds_display_string()
    }

    #[inline(always)]
    pub unsafe fn milliseconds_string(self) -> TaggedInternalizedString { self.unchecked_milliseconds_string() }

    #[inline(always)]
    pub unsafe fn min2_string(self) -> TaggedInternalizedString { self.unchecked_min2_string() }

    #[inline(always)]
    pub unsafe fn minimal_days_string(self) -> TaggedInternalizedString { self.unchecked_minimal_days_string() }

    #[inline(always)]
    pub unsafe fn minimum_fraction_digits_string(self) -> TaggedInternalizedString {
        self.unchecked_minimum_fraction_digits_string()
    }

    #[inline(always)]
    pub unsafe fn minimum_integer_digits_string(self) -> TaggedInternalizedString {
        self.unchecked_minimum_integer_digits_string()
    }

    #[inline(always)]
    pub unsafe fn minimum_significant_digits_string(self) -> TaggedInternalizedString {
        self.unchecked_minimum_significant_digits_string()
    }

    #[inline(always)]
    pub unsafe fn minus_sign_string(self) -> TaggedInternalizedString { self.unchecked_minus_sign_string() }

    #[inline(always)]
    pub unsafe fn minus_0(self) -> TaggedInternalizedString { self.unchecked_minus_0() }

    #[inline(always)]
    pub unsafe fn minus_infinity_string(self) -> TaggedInternalizedString { self.unchecked_minus_infinity_string() }

    #[inline(always)]
    pub unsafe fn minus_infinity_value(self) -> TaggedHeapNumberReadOnly { self.unchecked_minus_infinity_value() }

    #[inline(always)]
    pub unsafe fn minus_string(self) -> TaggedInternalizedString { self.unchecked_minus_string() }

    #[inline(always)]
    pub unsafe fn minus_zero_value(self) -> TaggedHeapNumberReadOnly { self.unchecked_minus_zero_value() }

    #[inline(always)]
    pub unsafe fn minute_string(self) -> TaggedInternalizedString { self.unchecked_minute_string() }

    #[inline(always)]
    pub unsafe fn minutes_display_string(self) -> TaggedInternalizedString { self.unchecked_minutes_display_string() }

    #[inline(always)]
    pub unsafe fn minutes_string(self) -> TaggedInternalizedString { self.unchecked_minutes_string() }

    #[inline(always)]
    pub unsafe fn module_info_entry_map(self) -> TaggedMapReadOnly { self.unchecked_module_info_entry_map() }

    #[inline(always)]
    pub unsafe fn module_info_map(self) -> TaggedMapReadOnly { self.unchecked_module_info_map() }

    #[inline(always)]
    pub unsafe fn module_request_map(self) -> TaggedMapReadOnly { self.unchecked_module_request_map() }

    #[inline(always)]
    pub unsafe fn month_code_string(self) -> TaggedInternalizedString { self.unchecked_month_code_string() }

    #[inline(always)]
    pub unsafe fn month_day_from_fields_string(self) -> TaggedInternalizedString {
        self.unchecked_month_day_from_fields_string()
    }

    #[inline(always)]
    pub unsafe fn month_string(self) -> TaggedInternalizedString { self.unchecked_month_string() }

    #[inline(always)]
    pub unsafe fn months_display_string(self) -> TaggedInternalizedString { self.unchecked_months_display_string() }

    #[inline(always)]
    pub unsafe fn months_in_year_string(self) -> TaggedInternalizedString { self.unchecked_months_in_year_string() }

    #[inline(always)]
    pub unsafe fn months_string(self) -> TaggedInternalizedString { self.unchecked_months_string() }

    #[inline(always)]
    pub unsafe fn more_precision_string(self) -> TaggedInternalizedString { self.unchecked_more_precision_string() }

    #[inline(always)]
    pub unsafe fn multiline_string(self) -> TaggedInternalizedString { self.unchecked_multiline_string() }

    #[inline(always)]
    pub unsafe fn n_string_2(self) -> TaggedInternalizedString { self.unchecked_n_string_2() }

    #[inline(always)]
    pub unsafe fn name_dictionary_map(self) -> TaggedMapReadOnly { self.unchecked_name_dictionary_map() }

    #[inline(always)]
    pub unsafe fn name_string(self) -> TaggedInternalizedString { self.unchecked_name_string() }

    #[inline(always)]
    pub unsafe fn name_to_index_hash_table_map(self) -> TaggedMapReadOnly {
        self.unchecked_name_to_index_hash_table_map()
    }

    #[inline(always)]
    pub unsafe fn nan_string_2(self) -> TaggedInternalizedString { self.unchecked_nan_string_2() }

    #[inline(always)]
    pub unsafe fn nan_value(self) -> TaggedHeapNumberReadOnly { self.unchecked_nan_value() }

    #[inline(always)]
    pub unsafe fn nanosecond_string(self) -> TaggedInternalizedString { self.unchecked_nanosecond_string() }

    #[inline(always)]
    pub unsafe fn nanoseconds_display_string(self) -> TaggedInternalizedString {
        self.unchecked_nanoseconds_display_string()
    }

    #[inline(always)]
    pub unsafe fn nanoseconds_string(self) -> TaggedInternalizedString { self.unchecked_nanoseconds_string() }

    #[inline(always)]
    pub unsafe fn narrow_symbol_string(self) -> TaggedInternalizedString { self.unchecked_narrow_symbol_string() }

    #[inline(always)]
    pub unsafe fn narrow_string(self) -> TaggedInternalizedString { self.unchecked_narrow_string() }

    #[inline(always)]
    pub unsafe fn native_context_index_symbol(self) -> TaggedSymbol { self.unchecked_native_context_index_symbol() }

    #[inline(always)]
    pub unsafe fn native_scope_info(self) -> TaggedScopeInfoReadOnly { self.unchecked_native_scope_info() }

    #[inline(always)]
    pub unsafe fn native_string(self) -> TaggedInternalizedString { self.unchecked_native_string() }

    #[inline(always)]
    pub unsafe fn negative_string(self) -> TaggedInternalizedString { self.unchecked_negative_string() }

    #[inline(always)]
    pub unsafe fn never_string(self) -> TaggedInternalizedString { self.unchecked_never_string() }

    #[inline(always)]
    pub unsafe fn next_string(self) -> TaggedInternalizedString { self.unchecked_next_string() }

    #[inline(always)]
    pub unsafe fn nine_string(self) -> TaggedInternalizedString { self.unchecked_nine_string() }

    #[inline(always)]
    pub unsafe fn no_closures_cell_map(self) -> TaggedMapReadOnly { self.unchecked_no_closures_cell_map() }

    #[inline(always)]
    pub unsafe fn none_string(self) -> TaggedInternalizedString { self.unchecked_none_string() }

    #[inline(always)]
    pub unsafe fn nonextensible_symbol(self) -> TaggedSymbol { self.unchecked_nonextensible_symbol() }

    #[inline(always)]
    pub unsafe fn noop_indexed_interceptor_info(self) -> TaggedInterceptorInfo {
        self.unchecked_noop_indexed_interceptor_info()
    }

    #[inline(always)]
    pub unsafe fn noop_named_interceptor_info(self) -> TaggedInterceptorInfo {
        self.unchecked_noop_named_interceptor_info()
    }

    #[inline(always)]
    pub unsafe fn normal_string(self) -> TaggedInternalizedString { self.unchecked_normal_string() }

    #[inline(always)]
    pub unsafe fn not_equal_string(self) -> TaggedInternalizedString { self.unchecked_not_equal_string() }

    #[inline(always)]
    pub unsafe fn not_mapped_symbol(self) -> TaggedSymbol { self.unchecked_not_mapped_symbol() }

    #[inline(always)]
    pub unsafe fn notation_string(self) -> TaggedInternalizedString { self.unchecked_notation_string() }

    #[inline(always)]
    pub unsafe fn null_map(self) -> TaggedMapReadOnly { self.unchecked_null_map() }

    #[inline(always)]
    pub unsafe fn null_string(self) -> TaggedInternalizedString { self.unchecked_null_string() }

    #[inline(always)]
    pub unsafe fn null_to_string(self) -> TaggedInternalizedString { self.unchecked_null_to_string() }

    #[inline(always)]
    pub unsafe fn null_value(self) -> TaggedNullReadOnly { self.unchecked_null_value() }

    #[inline(always)]
    pub unsafe fn number_dictionary_map(self) -> TaggedMapReadOnly { self.unchecked_number_dictionary_map() }

    #[inline(always)]
    pub unsafe fn number_string_2(self) -> TaggedInternalizedString { self.unchecked_number_string_2() }

    #[inline(always)]
    pub unsafe fn number_to_string(self) -> TaggedInternalizedString { self.unchecked_number_to_string() }

    #[inline(always)]
    pub unsafe fn numbering_system_string(self) -> TaggedInternalizedString { self.unchecked_numbering_system_string() }

    #[inline(always)]
    pub unsafe fn numbering_systems_string(self) -> TaggedInternalizedString {
        self.unchecked_numbering_systems_string()
    }

    #[inline(always)]
    pub unsafe fn numeric_string(self) -> TaggedInternalizedString { self.unchecked_numeric_string() }

    #[inline(always)]
    pub unsafe fn o_string_2(self) -> TaggedInternalizedString { self.unchecked_o_string_2() }

    #[inline(always)]
    pub unsafe fn object_boilerplate_description_map(self) -> TaggedMapReadOnly {
        self.unchecked_object_boilerplate_description_map()
    }

    #[inline(always)]
    pub unsafe fn object_string_2(self) -> TaggedInternalizedString { self.unchecked_object_string_2() }

    #[inline(always)]
    pub unsafe fn object_template_info_map(self) -> TaggedMapReadOnly { self.unchecked_object_template_info_map() }

    #[inline(always)]
    pub unsafe fn object_to_string(self) -> TaggedInternalizedString { self.unchecked_object_to_string() }

    #[inline(always)]
    pub unsafe fn offset_nanoseconds_string(self) -> TaggedInternalizedString {
        self.unchecked_offset_nanoseconds_string()
    }

    #[inline(always)]
    pub unsafe fn offset_string(self) -> TaggedInternalizedString { self.unchecked_offset_string() }

    #[inline(always)]
    pub unsafe fn ok_string(self) -> TaggedInternalizedString { self.unchecked_ok_string() }

    #[inline(always)]
    pub unsafe fn on_heap_basic_block_profiler_data_map(self) -> TaggedMapReadOnly {
        self.unchecked_on_heap_basic_block_profiler_data_map()
    }

    #[inline(always)]
    pub unsafe fn one_closure_cell_map(self) -> TaggedMapReadOnly { self.unchecked_one_closure_cell_map() }

    #[inline(always)]
    pub unsafe fn one_pointer_filler_map(self) -> TaggedMapReadOnly { self.unchecked_one_pointer_filler_map() }

    #[inline(always)]
    pub unsafe fn one_string(self) -> TaggedInternalizedString { self.unchecked_one_string() }

    #[inline(always)]
    pub unsafe fn open_brace_string(self) -> TaggedInternalizedString { self.unchecked_open_brace_string() }

    #[inline(always)]
    pub unsafe fn open_bracket_string(self) -> TaggedInternalizedString { self.unchecked_open_bracket_string() }

    #[inline(always)]
    pub unsafe fn open_parenthesis_string(self) -> TaggedInternalizedString { self.unchecked_open_parenthesis_string() }

    #[inline(always)]
    pub unsafe fn optimized_out(self) -> TaggedOptimizedOut { self.unchecked_optimized_out() }

    #[inline(always)]
    pub unsafe fn ordered_hash_map_map(self) -> TaggedMapReadOnly { self.unchecked_ordered_hash_map_map() }

    #[inline(always)]
    pub unsafe fn ordered_hash_set_map(self) -> TaggedMapReadOnly { self.unchecked_ordered_hash_set_map() }

    #[inline(always)]
    pub unsafe fn ordered_name_dictionary_map(self) -> TaggedMapReadOnly {
        self.unchecked_ordered_name_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn ordinal_string(self) -> TaggedInternalizedString { self.unchecked_ordinal_string() }

    #[inline(always)]
    pub unsafe fn other_string(self) -> TaggedInternalizedString { self.unchecked_other_string() }

    #[inline(always)]
    pub unsafe fn overflow_string(self) -> TaggedInternalizedString { self.unchecked_overflow_string() }

    #[inline(always)]
    pub unsafe fn own_keys_string(self) -> TaggedInternalizedString { self.unchecked_own_keys_string() }

    #[inline(always)]
    pub unsafe fn p_string_2(self) -> TaggedInternalizedString { self.unchecked_p_string_2() }

    #[inline(always)]
    pub unsafe fn percent_sign_string(self) -> TaggedInternalizedString { self.unchecked_percent_sign_string() }

    #[inline(always)]
    pub unsafe fn percent_sign_string_2(self) -> TaggedInternalizedString { self.unchecked_percent_sign_string_2() }

    #[inline(always)]
    pub unsafe fn percent_string(self) -> TaggedInternalizedString { self.unchecked_percent_string() }

    #[inline(always)]
    pub unsafe fn pipe_string(self) -> TaggedInternalizedString { self.unchecked_pipe_string() }

    #[inline(always)]
    pub unsafe fn plain_date_string(self) -> TaggedInternalizedString { self.unchecked_plain_date_string() }

    #[inline(always)]
    pub unsafe fn plain_time_string(self) -> TaggedInternalizedString { self.unchecked_plain_time_string() }

    #[inline(always)]
    pub unsafe fn plus_sign_string(self) -> TaggedInternalizedString { self.unchecked_plus_sign_string() }

    #[inline(always)]
    pub unsafe fn plus_string(self) -> TaggedInternalizedString { self.unchecked_plus_string() }

    #[inline(always)]
    pub unsafe fn position_string(self) -> TaggedInternalizedString { self.unchecked_position_string() }

    #[inline(always)]
    pub unsafe fn preallocated_number_string_table(self) -> TaggedFixedArrayReadOnly {
        self.unchecked_preallocated_number_string_table()
    }

    #[inline(always)]
    pub unsafe fn preparse_data_map(self) -> TaggedMapReadOnly { self.unchecked_preparse_data_map() }

    #[inline(always)]
    pub unsafe fn prevent_extensions_string(self) -> TaggedInternalizedString {
        self.unchecked_prevent_extensions_string()
    }

    #[inline(always)]
    pub unsafe fn private_constructor_string(self) -> TaggedInternalizedString {
        self.unchecked_private_constructor_string()
    }

    #[inline(always)]
    pub unsafe fn promise_awaited_by_symbol(self) -> TaggedSymbol { self.unchecked_promise_awaited_by_symbol() }

    #[inline(always)]
    pub unsafe fn promise_capability_map(self) -> TaggedMapReadOnly { self.unchecked_promise_capability_map() }

    #[inline(always)]
    pub unsafe fn promise_debug_message_symbol(self) -> TaggedSymbol { self.unchecked_promise_debug_message_symbol() }

    #[inline(always)]
    pub unsafe fn promise_forwarding_handler_symbol(self) -> TaggedSymbol {
        self.unchecked_promise_forwarding_handler_symbol()
    }

    #[inline(always)]
    pub unsafe fn promise_fulfill_reaction_job_task_map(self) -> TaggedMapReadOnly {
        self.unchecked_promise_fulfill_reaction_job_task_map()
    }

    #[inline(always)]
    pub unsafe fn promise_handled_by_symbol(self) -> TaggedSymbol { self.unchecked_promise_handled_by_symbol() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn promise_hole_value(self) -> TaggedPromiseHole { self.unchecked_promise_hole_value() }

    #[inline(always)]
    pub unsafe fn promise_reaction_map(self) -> TaggedMapReadOnly { self.unchecked_promise_reaction_map() }

    #[inline(always)]
    pub unsafe fn promise_reject_reaction_job_task_map(self) -> TaggedMapReadOnly {
        self.unchecked_promise_reject_reaction_job_task_map()
    }

    #[inline(always)]
    pub unsafe fn promise_resolve_thenable_job_task_map(self) -> TaggedMapReadOnly {
        self.unchecked_promise_resolve_thenable_job_task_map()
    }

    #[inline(always)]
    pub unsafe fn promise_string_2(self) -> TaggedInternalizedString { self.unchecked_promise_string_2() }

    #[inline(always)]
    pub unsafe fn property_array_map(self) -> TaggedMapReadOnly { self.unchecked_property_array_map() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn property_cell_hole_value(self) -> TaggedPropertyCellHole { self.unchecked_property_cell_hole_value() }

    #[inline(always)]
    pub unsafe fn property_descriptor_object_map(self) -> TaggedMapReadOnly {
        self.unchecked_property_descriptor_object_map()
    }

    #[inline(always)]
    pub unsafe fn protected_fixed_array_map(self) -> TaggedMapReadOnly { self.unchecked_protected_fixed_array_map() }

    #[inline(always)]
    pub unsafe fn protected_weak_fixed_array_map(self) -> TaggedMapReadOnly {
        self.unchecked_protected_weak_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn proto_string(self) -> TaggedInternalizedString { self.unchecked_proto_string() }

    #[inline(always)]
    pub unsafe fn prototype_info_map(self) -> TaggedMapReadOnly { self.unchecked_prototype_info_map() }

    #[inline(always)]
    pub unsafe fn prototype_shared_closure_info_map(self) -> TaggedMapReadOnly {
        self.unchecked_prototype_shared_closure_info_map()
    }

    #[inline(always)]
    pub unsafe fn prototype_string(self) -> TaggedInternalizedString { self.unchecked_prototype_string() }

    #[inline(always)]
    pub unsafe fn proxy_string_2(self) -> TaggedInternalizedString { self.unchecked_proxy_string_2() }

    #[inline(always)]
    pub unsafe fn q_string_2(self) -> TaggedInternalizedString { self.unchecked_q_string_2() }

    #[inline(always)]
    pub unsafe fn quarter_string(self) -> TaggedInternalizedString { self.unchecked_quarter_string() }

    #[inline(always)]
    pub unsafe fn query_colon_string(self) -> TaggedInternalizedString { self.unchecked_query_colon_string() }

    #[inline(always)]
    pub unsafe fn question_mark_string(self) -> TaggedInternalizedString { self.unchecked_question_mark_string() }

    #[inline(always)]
    pub unsafe fn r_string_2(self) -> TaggedInternalizedString { self.unchecked_r_string_2() }

    #[inline(always)]
    pub unsafe fn raw_json_string(self) -> TaggedInternalizedString { self.unchecked_raw_json_string() }

    #[inline(always)]
    pub unsafe fn raw_string(self) -> TaggedInternalizedString { self.unchecked_raw_string() }

    #[inline(always)]
    pub unsafe fn read_string(self) -> TaggedInternalizedString { self.unchecked_read_string() }

    #[inline(always)]
    pub unsafe fn regexp_boilerplate_description_map(self) -> TaggedMapReadOnly {
        self.unchecked_regexp_boilerplate_description_map()
    }

    #[inline(always)]
    pub unsafe fn regexp_data_map(self) -> TaggedMapReadOnly { self.unchecked_regexp_data_map() }

    #[inline(always)]
    pub unsafe fn regexp_data_wrapper_map(self) -> TaggedMapReadOnly { self.unchecked_regexp_data_wrapper_map() }

    #[inline(always)]
    pub unsafe fn regexp_match_info_map(self) -> TaggedMapReadOnly { self.unchecked_regexp_match_info_map() }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_input_symbol(self) -> TaggedSymbol {
        self.unchecked_regexp_result_regexp_input_symbol()
    }

    #[inline(always)]
    pub unsafe fn regexp_result_regexp_last_index_symbol(self) -> TaggedSymbol {
        self.unchecked_regexp_result_regexp_last_index_symbol()
    }

    #[inline(always)]
    pub unsafe fn regexp_to_string(self) -> TaggedInternalizedString { self.unchecked_regexp_to_string() }

    #[inline(always)]
    pub unsafe fn region_string(self) -> TaggedInternalizedString { self.unchecked_region_string() }

    #[inline(always)]
    pub unsafe fn registered_symbol_table_map(self) -> TaggedMapReadOnly {
        self.unchecked_registered_symbol_table_map()
    }

    #[inline(always)]
    pub unsafe fn reject_string(self) -> TaggedInternalizedString { self.unchecked_reject_string() }

    #[inline(always)]
    pub unsafe fn related_year_string(self) -> TaggedInternalizedString { self.unchecked_related_year_string() }

    #[inline(always)]
    pub unsafe fn relative_to_string(self) -> TaggedInternalizedString { self.unchecked_relative_to_string() }

    #[inline(always)]
    pub unsafe fn replace_symbol(self) -> TaggedSymbol { self.unchecked_replace_symbol() }

    #[inline(always)]
    pub unsafe fn resizable_string(self) -> TaggedInternalizedString { self.unchecked_resizable_string() }

    #[inline(always)]
    pub unsafe fn resolve_string(self) -> TaggedInternalizedString { self.unchecked_resolve_string() }

    #[inline(always)]
    pub unsafe fn return_string(self) -> TaggedInternalizedString { self.unchecked_return_string() }

    #[inline(always)]
    pub unsafe fn revoke_string(self) -> TaggedInternalizedString { self.unchecked_revoke_string() }

    #[inline(always)]
    pub unsafe fn rounding_increment_string(self) -> TaggedInternalizedString {
        self.unchecked_rounding_increment_string()
    }

    #[inline(always)]
    pub unsafe fn rounding_mode_string(self) -> TaggedInternalizedString { self.unchecked_rounding_mode_string() }

    #[inline(always)]
    pub unsafe fn rounding_priority_string(self) -> TaggedInternalizedString {
        self.unchecked_rounding_priority_string()
    }

    #[inline(always)]
    pub unsafe fn rtl_string(self) -> TaggedInternalizedString { self.unchecked_rtl_string() }

    #[inline(always)]
    pub unsafe fn s_string_2(self) -> TaggedInternalizedString { self.unchecked_s_string_2() }

    #[inline(always)]
    pub unsafe fn scientific_string(self) -> TaggedInternalizedString { self.unchecked_scientific_string() }

    #[inline(always)]
    pub unsafe fn scope_info_map(self) -> TaggedMapReadOnly { self.unchecked_scope_info_map() }

    #[inline(always)]
    pub unsafe fn script_context_table_map(self) -> TaggedMapReadOnly { self.unchecked_script_context_table_map() }

    #[inline(always)]
    pub unsafe fn script_map(self) -> TaggedMapReadOnly { self.unchecked_script_map() }

    #[inline(always)]
    pub unsafe fn script_or_module_map(self) -> TaggedMapReadOnly { self.unchecked_script_or_module_map() }

    #[inline(always)]
    pub unsafe fn script_string_2(self) -> TaggedInternalizedString { self.unchecked_script_string_2() }

    #[inline(always)]
    pub unsafe fn sealed_symbol(self) -> TaggedSymbol { self.unchecked_sealed_symbol() }

    #[inline(always)]
    pub unsafe fn search_symbol(self) -> TaggedSymbol { self.unchecked_search_symbol() }

    #[inline(always)]
    pub unsafe fn second_string(self) -> TaggedInternalizedString { self.unchecked_second_string() }

    #[inline(always)]
    pub unsafe fn seconds_display_string(self) -> TaggedInternalizedString { self.unchecked_seconds_display_string() }

    #[inline(always)]
    pub unsafe fn seconds_string(self) -> TaggedInternalizedString { self.unchecked_seconds_string() }

    #[inline(always)]
    pub unsafe fn segment_string(self) -> TaggedInternalizedString { self.unchecked_segment_string() }

    #[inline(always)]
    pub unsafe fn self_reference_marker(self) -> TaggedSelfReferenceMarker { self.unchecked_self_reference_marker() }

    #[inline(always)]
    pub unsafe fn semicolon_string(self) -> TaggedInternalizedString { self.unchecked_semicolon_string() }

    #[inline(always)]
    pub unsafe fn sensitivity_string(self) -> TaggedInternalizedString { self.unchecked_sensitivity_string() }

    #[inline(always)]
    pub unsafe fn sentence_string(self) -> TaggedInternalizedString { self.unchecked_sentence_string() }

    #[inline(always)]
    pub unsafe fn sep_string(self) -> TaggedInternalizedString { self.unchecked_sep_string() }

    #[inline(always)]
    pub unsafe fn seq_one_byte_string_map(self) -> TaggedMapReadOnly { self.unchecked_seq_one_byte_string_map() }

    #[inline(always)]
    pub unsafe fn seq_two_byte_string_map(self) -> TaggedMapReadOnly { self.unchecked_seq_two_byte_string_map() }

    #[inline(always)]
    pub unsafe fn set_prototype_of_string(self) -> TaggedInternalizedString { self.unchecked_set_prototype_of_string() }

    #[inline(always)]
    pub unsafe fn set_space_string(self) -> TaggedInternalizedString { self.unchecked_set_space_string() }

    #[inline(always)]
    pub unsafe fn set_string_2(self) -> TaggedInternalizedString { self.unchecked_set_string_2() }

    #[inline(always)]
    pub unsafe fn seven_string(self) -> TaggedInternalizedString { self.unchecked_seven_string() }

    #[inline(always)]
    pub unsafe fn shadow_realm_scope_info(self) -> TaggedScopeInfoReadOnly { self.unchecked_shadow_realm_scope_info() }

    #[inline(always)]
    pub unsafe fn shared_external_one_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_shared_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_external_two_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_shared_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_function_info_map(self) -> TaggedMapReadOnly { self.unchecked_shared_function_info_map() }

    #[inline(always)]
    pub unsafe fn shared_function_info_wrapper_map(self) -> TaggedMapReadOnly {
        self.unchecked_shared_function_info_wrapper_map()
    }

    #[inline(always)]
    pub unsafe fn shared_seq_one_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_shared_seq_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_seq_two_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_shared_seq_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_string(self) -> TaggedInternalizedString { self.unchecked_shared_string() }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_one_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_shared_uncached_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn shared_uncached_external_two_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_shared_uncached_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn short_string(self) -> TaggedInternalizedString { self.unchecked_short_string() }

    #[inline(always)]
    pub unsafe fn sign_display_string(self) -> TaggedInternalizedString { self.unchecked_sign_display_string() }

    #[inline(always)]
    pub unsafe fn sign_string(self) -> TaggedInternalizedString { self.unchecked_sign_string() }

    #[inline(always)]
    pub unsafe fn simple_name_dictionary_map(self) -> TaggedMapReadOnly { self.unchecked_simple_name_dictionary_map() }

    #[inline(always)]
    pub unsafe fn simple_number_dictionary_map(self) -> TaggedMapReadOnly {
        self.unchecked_simple_number_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn single_quote_string(self) -> TaggedInternalizedString { self.unchecked_single_quote_string() }

    #[inline(always)]
    pub unsafe fn six_string(self) -> TaggedInternalizedString { self.unchecked_six_string() }

    #[inline(always)]
    pub unsafe fn size_string(self) -> TaggedInternalizedString { self.unchecked_size_string() }

    #[inline(always)]
    pub unsafe fn slash_string(self) -> TaggedInternalizedString { self.unchecked_slash_string() }

    #[inline(always)]
    pub unsafe fn sliced_one_byte_string_map(self) -> TaggedMapReadOnly { self.unchecked_sliced_one_byte_string_map() }

    #[inline(always)]
    pub unsafe fn sliced_two_byte_string_map(self) -> TaggedMapReadOnly { self.unchecked_sliced_two_byte_string_map() }

    #[inline(always)]
    pub unsafe fn sloppy_arguments_elements_map(self) -> TaggedMapReadOnly {
        self.unchecked_sloppy_arguments_elements_map()
    }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_map_map(self) -> TaggedMapReadOnly { self.unchecked_small_ordered_hash_map_map() }

    #[inline(always)]
    pub unsafe fn small_ordered_hash_set_map(self) -> TaggedMapReadOnly { self.unchecked_small_ordered_hash_set_map() }

    #[inline(always)]
    pub unsafe fn small_ordered_name_dictionary_map(self) -> TaggedMapReadOnly {
        self.unchecked_small_ordered_name_dictionary_map()
    }

    #[inline(always)]
    pub unsafe fn smallest_unit_string(self) -> TaggedInternalizedString { self.unchecked_smallest_unit_string() }

    #[inline(always)]
    pub unsafe fn smi_max_value_plus_one(self) -> TaggedHeapNumberReadOnly { self.unchecked_smi_max_value_plus_one() }

    #[inline(always)]
    pub unsafe fn smi_min_value(self) -> TaggedHeapNumberReadOnly { self.unchecked_smi_min_value() }

    #[inline(always)]
    pub unsafe fn sort_state_map(self) -> TaggedMapReadOnly { self.unchecked_sort_state_map() }

    #[inline(always)]
    pub unsafe fn source_text_string(self) -> TaggedInternalizedString { self.unchecked_source_text_string() }

    #[inline(always)]
    pub unsafe fn source_string(self) -> TaggedInternalizedString { self.unchecked_source_string() }

    #[inline(always)]
    pub unsafe fn source_text_module_map(self) -> TaggedMapReadOnly { self.unchecked_source_text_module_map() }

    #[inline(always)]
    pub unsafe fn space_string(self) -> TaggedInternalizedString { self.unchecked_space_string() }

    #[inline(always)]
    pub unsafe fn species_symbol(self) -> TaggedSymbol { self.unchecked_species_symbol() }

    #[inline(always)]
    pub unsafe fn split_symbol(self) -> TaggedSymbol { self.unchecked_split_symbol() }

    #[inline(always)]
    pub unsafe fn stack_trace_limit_string(self) -> TaggedInternalizedString {
        self.unchecked_stack_trace_limit_string()
    }

    #[inline(always)]
    pub unsafe fn stack_frame_info_map(self) -> TaggedMapReadOnly { self.unchecked_stack_frame_info_map() }

    #[inline(always)]
    pub unsafe fn stack_string(self) -> TaggedInternalizedString { self.unchecked_stack_string() }

    #[inline(always)]
    pub unsafe fn stack_trace_info_map(self) -> TaggedMapReadOnly { self.unchecked_stack_trace_info_map() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn stale_register(self) -> TaggedStaleRegister { self.unchecked_stale_register() }

    #[inline(always)]
    pub unsafe fn standard_string(self) -> TaggedInternalizedString { self.unchecked_standard_string() }

    #[inline(always)]
    pub unsafe fn start_range_string(self) -> TaggedInternalizedString { self.unchecked_start_range_string() }

    #[inline(always)]
    pub unsafe fn static_initializer_string(self) -> TaggedInternalizedString {
        self.unchecked_static_initializer_string()
    }

    #[inline(always)]
    pub unsafe fn sticky_string(self) -> TaggedInternalizedString { self.unchecked_sticky_string() }

    #[inline(always)]
    pub unsafe fn store_handler0_map(self) -> TaggedMapReadOnly { self.unchecked_store_handler0_map() }

    #[inline(always)]
    pub unsafe fn store_handler1_map(self) -> TaggedMapReadOnly { self.unchecked_store_handler1_map() }

    #[inline(always)]
    pub unsafe fn store_handler2_map(self) -> TaggedMapReadOnly { self.unchecked_store_handler2_map() }

    #[inline(always)]
    pub unsafe fn store_handler3_map(self) -> TaggedMapReadOnly { self.unchecked_store_handler3_map() }

    #[inline(always)]
    pub unsafe fn strict_string(self) -> TaggedInternalizedString { self.unchecked_strict_string() }

    #[inline(always)]
    pub unsafe fn string_string_2(self) -> TaggedInternalizedString { self.unchecked_string_string_2() }

    #[inline(always)]
    pub unsafe fn string_to_string(self) -> TaggedInternalizedString { self.unchecked_string_to_string() }

    #[inline(always)]
    pub unsafe fn strip_if_integer_string(self) -> TaggedInternalizedString { self.unchecked_strip_if_integer_string() }

    #[inline(always)]
    pub unsafe fn style_string(self) -> TaggedInternalizedString { self.unchecked_style_string() }

    #[inline(always)]
    pub unsafe fn suppressed_string(self) -> TaggedInternalizedString { self.unchecked_suppressed_string() }

    #[inline(always)]
    pub unsafe fn swiss_name_dictionary_map(self) -> TaggedMapReadOnly { self.unchecked_swiss_name_dictionary_map() }

    #[inline(always)]
    pub unsafe fn symbol_map(self) -> TaggedMapReadOnly { self.unchecked_symbol_map() }

    #[inline(always)]
    pub unsafe fn symbol_species_string_2(self) -> TaggedInternalizedString { self.unchecked_symbol_species_string_2() }

    #[inline(always)]
    pub unsafe fn symbol_string_2(self) -> TaggedInternalizedString { self.unchecked_symbol_string_2() }

    #[inline(always)]
    pub unsafe fn synthetic_module_map(self) -> TaggedMapReadOnly { self.unchecked_synthetic_module_map() }

    #[inline(always)]
    pub unsafe fn t_string_2(self) -> TaggedInternalizedString { self.unchecked_t_string_2() }

    #[inline(always)]
    pub unsafe fn target_string(self) -> TaggedInternalizedString { self.unchecked_target_string() }

    #[inline(always)]
    pub unsafe fn tdz_hole_value(self) -> TaggedTdzHole { self.unchecked_tdz_hole_value() }

    #[inline(always)]
    pub unsafe fn template_literal_function_literal_id_symbol(self) -> TaggedSymbol {
        self.unchecked_template_literal_function_literal_id_symbol()
    }

    #[inline(always)]
    pub unsafe fn template_literal_slot_id_symbol(self) -> TaggedSymbol {
        self.unchecked_template_literal_slot_id_symbol()
    }

    #[inline(always)]
    pub unsafe fn template_object_description_map(self) -> TaggedMapReadOnly {
        self.unchecked_template_object_description_map()
    }

    #[inline(always)]
    pub unsafe fn term_string(self) -> TaggedInternalizedString { self.unchecked_term_string() }

    #[inline(always)]
    pub unsafe fn termination_exception(self) -> TaggedTerminationException { self.unchecked_termination_exception() }

    #[inline(always)]
    pub unsafe fn text_info_string(self) -> TaggedInternalizedString { self.unchecked_text_info_string() }

    #[inline(always)]
    pub unsafe fn the_hole_value(self) -> TaggedTheHoleReadOnly { self.unchecked_the_hole_value() }

    #[inline(always)]
    pub unsafe fn then_string(self) -> TaggedInternalizedString { self.unchecked_then_string() }

    #[inline(always)]
    pub unsafe fn thin_one_byte_string_map(self) -> TaggedMapReadOnly { self.unchecked_thin_one_byte_string_map() }

    #[inline(always)]
    pub unsafe fn thin_two_byte_string_map(self) -> TaggedMapReadOnly { self.unchecked_thin_two_byte_string_map() }

    #[inline(always)]
    pub unsafe fn this_string(self) -> TaggedInternalizedString { self.unchecked_this_string() }

    #[inline(always)]
    pub unsafe fn three_string(self) -> TaggedInternalizedString { self.unchecked_three_string() }

    #[inline(always)]
    pub unsafe fn throw_string(self) -> TaggedInternalizedString { self.unchecked_throw_string() }

    #[inline(always)]
    pub unsafe fn tilde_string(self) -> TaggedInternalizedString { self.unchecked_tilde_string() }

    #[inline(always)]
    pub unsafe fn time_style_string(self) -> TaggedInternalizedString { self.unchecked_time_style_string() }

    #[inline(always)]
    pub unsafe fn time_zone_id_string(self) -> TaggedInternalizedString { self.unchecked_time_zone_id_string() }

    #[inline(always)]
    pub unsafe fn time_zone_name_string(self) -> TaggedInternalizedString { self.unchecked_time_zone_name_string() }

    #[inline(always)]
    pub unsafe fn time_zone_string(self) -> TaggedInternalizedString { self.unchecked_time_zone_string() }

    #[inline(always)]
    pub unsafe fn time_zones_string(self) -> TaggedInternalizedString { self.unchecked_time_zones_string() }

    #[inline(always)]
    pub unsafe fn timed_out_string(self) -> TaggedInternalizedString { self.unchecked_timed_out_string() }

    #[inline(always)]
    pub unsafe fn to_json_string(self) -> TaggedInternalizedString { self.unchecked_to_json_string() }

    #[inline(always)]
    pub unsafe fn to_string_string(self) -> TaggedInternalizedString { self.unchecked_to_string_string() }

    #[inline(always)]
    pub unsafe fn to_primitive_symbol(self) -> TaggedSymbol { self.unchecked_to_primitive_symbol() }

    #[inline(always)]
    pub unsafe fn to_string_tag_symbol(self) -> TaggedSymbol { self.unchecked_to_string_tag_symbol() }

    #[inline(always)]
    pub unsafe fn total_string(self) -> TaggedInternalizedString { self.unchecked_total_string() }

    #[inline(always)]
    pub unsafe fn trailing_zero_display_string(self) -> TaggedInternalizedString {
        self.unchecked_trailing_zero_display_string()
    }

    #[inline(always)]
    pub unsafe fn transition_array_map(self) -> TaggedMapReadOnly { self.unchecked_transition_array_map() }

    #[inline(always)]
    pub unsafe fn true_string(self) -> TaggedInternalizedString { self.unchecked_true_string() }

    #[inline(always)]
    pub unsafe fn true_value(self) -> TaggedTrue { self.unchecked_true_value() }

    #[inline(always)]
    pub unsafe fn trunc_string(self) -> TaggedInternalizedString { self.unchecked_trunc_string() }

    #[inline(always)]
    pub unsafe fn trusted_byte_array_map(self) -> TaggedMapReadOnly { self.unchecked_trusted_byte_array_map() }

    #[inline(always)]
    pub unsafe fn trusted_fixed_array_map(self) -> TaggedMapReadOnly { self.unchecked_trusted_fixed_array_map() }

    #[inline(always)]
    pub unsafe fn trusted_foreign_map(self) -> TaggedMapReadOnly { self.unchecked_trusted_foreign_map() }

    #[inline(always)]
    pub unsafe fn trusted_weak_fixed_array_map(self) -> TaggedMapReadOnly {
        self.unchecked_trusted_weak_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn tuple2_map(self) -> TaggedMapReadOnly { self.unchecked_tuple2_map() }

    #[inline(always)]
    pub unsafe fn turbofan_bitset_type_map(self) -> TaggedMapReadOnly { self.unchecked_turbofan_bitset_type_map() }

    #[inline(always)]
    pub unsafe fn turbofan_heap_constant_type_map(self) -> TaggedMapReadOnly {
        self.unchecked_turbofan_heap_constant_type_map()
    }

    #[inline(always)]
    pub unsafe fn turbofan_other_number_constant_type_map(self) -> TaggedMapReadOnly {
        self.unchecked_turbofan_other_number_constant_type_map()
    }

    #[inline(always)]
    pub unsafe fn turbofan_range_type_map(self) -> TaggedMapReadOnly { self.unchecked_turbofan_range_type_map() }

    #[inline(always)]
    pub unsafe fn turbofan_union_type_map(self) -> TaggedMapReadOnly { self.unchecked_turbofan_union_type_map() }

    #[inline(always)]
    pub unsafe fn turboshaft_float64range_type_map(self) -> TaggedMapReadOnly {
        self.unchecked_turboshaft_float64range_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_float64set_type_map(self) -> TaggedMapReadOnly {
        self.unchecked_turboshaft_float64set_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32range_type_map(self) -> TaggedMapReadOnly {
        self.unchecked_turboshaft_word32range_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word32set_type_map(self) -> TaggedMapReadOnly {
        self.unchecked_turboshaft_word32set_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64range_type_map(self) -> TaggedMapReadOnly {
        self.unchecked_turboshaft_word64range_type_map()
    }

    #[inline(always)]
    pub unsafe fn turboshaft_word64set_type_map(self) -> TaggedMapReadOnly {
        self.unchecked_turboshaft_word64set_type_map()
    }

    #[inline(always)]
    pub unsafe fn two_digit_string(self) -> TaggedInternalizedString { self.unchecked_two_digit_string() }

    #[inline(always)]
    pub unsafe fn two_pointer_filler_map(self) -> TaggedMapReadOnly { self.unchecked_two_pointer_filler_map() }

    #[inline(always)]
    pub unsafe fn two_string(self) -> TaggedInternalizedString { self.unchecked_two_string() }

    #[inline(always)]
    pub unsafe fn type_string(self) -> TaggedInternalizedString { self.unchecked_type_string() }

    #[inline(always)]
    pub unsafe fn u_string_2(self) -> TaggedInternalizedString { self.unchecked_u_string_2() }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_one_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_uncached_external_internalized_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn uncached_external_internalized_two_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_uncached_external_internalized_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn uncached_external_one_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_uncached_external_one_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn uncached_external_two_byte_string_map(self) -> TaggedMapReadOnly {
        self.unchecked_uncached_external_two_byte_string_map()
    }

    #[inline(always)]
    pub unsafe fn unchecked_a_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::A_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_aggregate_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::AggregateError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Arguments_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_buffer_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ArrayBuffer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_iterator_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ArrayIterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_b_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::B_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint64_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::BigInt64Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::BigInt_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_big_uint64_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::BigUint64Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Boolean_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_c_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::C_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_compile_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::CompileError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_d_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::D_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Date_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_deferred_module_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Deferred_Module_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_e_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::E_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Error_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_eval_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::EvalError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_f_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::F_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_finalization_registry_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::FinalizationRegistry_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_float16_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Float16Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_float32_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Float32Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_float64_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Float64Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_prototype_apply_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Function_prototype_apply_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_prototype_call_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Function_prototype_call_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Function_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_g_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::G_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_generator_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Generator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::H_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_i_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::I_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Infinity_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_int16_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Int16Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_int32_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Int32Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_int8_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Int8Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_invalid_date_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Invalid_Date_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iterator_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Iterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_j_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::J_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_k_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::K_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_l_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::L_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_link_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::LinkError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_m_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::M_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_map_iterator_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::MapIterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_map_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Map_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Module_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfc_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::NFC_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfd_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::NFD_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfkc_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::NFKC_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nfkd_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::NFKD_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_n_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::N_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::NaN_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Number_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_o_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::O_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_prototype_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Object_prototype_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Object_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_p_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::P_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Promise_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_proxy_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Proxy_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_q_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Q_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_r_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::R_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_range_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::RangeError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_reference_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ReferenceError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_reflect_get_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ReflectGet_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_reflect_has_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ReflectHas_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::RegExp_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_resizable_array_buffer_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ResizableArrayBuffer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_runtime_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::RuntimeError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_s_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::S_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Script_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_segment_iterator_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::SegmentIterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_segments_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Segments_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_iterator_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::SetIterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Set_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shadow_realm_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ShadowRealm_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_array_buffer_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::SharedArrayBuffer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::String_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_suppressed_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::SuppressedError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_suspend_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::SuspendError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_iterator_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Symbol_iterator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_match_all_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Symbol_match_all_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_replace_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Symbol_replace_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_species_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Symbol_species_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_split_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Symbol_split_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Symbol_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_syntax_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::SyntaxError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_t_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::T_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_type_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::TypeError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_typed_array_length_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::TypedArrayLength_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uri_error_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::URIError_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_utc_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::UTC_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_u_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::U_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint16_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Uint16Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint32_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Uint32Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint8_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Uint8Array_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uint8_clamped_array_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Uint8ClampedArray_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_v_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::V_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_w_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::W_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_map_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::WeakMap_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_ref_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::WeakRef_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_set_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::WeakSet_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_web_assembly_exception_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::WebAssemblyException_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_web_assembly_module_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::WebAssemblyModule_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_x_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::X_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_y_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Y_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_z_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::Z_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_a_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ka_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_access_check_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::AccessCheckInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accessor_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::AccessorInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accessor_pair_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::AccessorPairMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_accounting_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kaccounting_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_add_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kadd_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_adopt_text_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kadoptText_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_aliased_arguments_entry_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::AliasedArgumentsEntryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_allocation_site_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::AllocationSiteMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_alphabet_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kalphabet_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_always_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kalways_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ampersand_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kampersand_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_anonymous_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kanonymous_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_apply_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kapply_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_approximately_sign_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kapproximatelySign_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_marker(self) -> TaggedArgumentsMarker {
        unchecked_cast::<TaggedArgumentsMarker>(self.object_at(RootIndex::ArgumentsMarker))
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::karguments_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_arguments_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::karguments_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_boilerplate_description_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ArrayBoilerplateDescriptionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_buffer_wasm_memory_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::karray_buffer_wasm_memory_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_list_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ArrayListMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_array_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::karray_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_as_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kas_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ack_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_ack_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_bel_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_bel_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_bs_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_bs_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_can_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_can_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_cr_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_cr_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc1_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_dc1_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc2_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_dc2_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc3_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_dc3_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dc4_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_dc4_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_del_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_del_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_dle_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_dle_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_em_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_em_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_enq_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_enq_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_eot_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_eot_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_esc_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_esc_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_etb_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_etb_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_etx_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_etx_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ff_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_ff_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_fs_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_fs_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_gs_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_gs_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_ht_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_ht_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_lf_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_lf_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_nak_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_nak_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_nul_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_nul_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_rs_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_rs_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_si_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_si_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_so_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_so_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_soh_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_soh_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_stx_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_stx_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_sub_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_sub_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_syn_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_syn_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_us_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_us_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ascii_vt_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kascii_vt_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_assert_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kassert_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_asterisk_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kasterisk_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_dispose_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kasync_dispose_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_generator_request_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::AsyncGeneratorRequestMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_iterator_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kasync_iterator_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_resume_task_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::AsyncResumeTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_async_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kasync_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_at_sign_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kat_sign_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_atom_regexp_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::AtomRegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_auto_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kauto_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_b_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kb_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_backslash_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kbackslash_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_backtick_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kbacktick_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_base_name_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kbaseName_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_basic_block_counters_marker(self) -> TaggedBasicBlockCountersMarker {
        unchecked_cast::<TaggedBasicBlockCountersMarker>(self.object_at(RootIndex::BasicBlockCountersMarker))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::BigIntMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bigint_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kbigint_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bind_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kbind_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_blank_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kblank_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::BooleanMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kboolean_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_boolean_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kboolean_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bound__string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kbound__string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_type_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kbreakType_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_point_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::BreakPointInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_break_point_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::BreakPointMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_buffer_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kbuffer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ByteArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_length_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kbyte_length_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_byte_offset_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kbyte_offset_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bytecode_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::BytecodeArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_bytecode_wrapper_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::BytecodeWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_c_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kc_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendar_id_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcalendarId_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendar_name_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcalendarName_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendar_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcalendar_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_calendars_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcalendars_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_call_site_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::CallSiteInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_call_site_info_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kcall_site_info_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callable_task_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::CallableTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callback_task_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::CallbackTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_callee_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcallee_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_caller_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcaller_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cardinal_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcardinal_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_caret_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcaret_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_case_first_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcaseFirst_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cause_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcause_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ceil_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kceil_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cell_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::CellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_character_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcharacter_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_boilerplate_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ClassBoilerplateMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_fields_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kclass_fields_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_positions_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ClassPositionsMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_class_positions_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kclass_positions_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_brace_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kclose_brace_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_bracket_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kclose_bracket_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_close_parenthesis_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kclose_parenthesis_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_closure_feedback_cell_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ClosureFeedbackCellArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::CodeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcode_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_code_wrapper_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::CodeWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_collation_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcollation_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_collations_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcollations_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_colon_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcolon_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_column_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcolumn_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_comma_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcomma_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_compact_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcompactDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_compact_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcompact_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_compare_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcompare_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_computed_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcomputed_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_configurable_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kconfigurable_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_conjunction_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kconjunction_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cons_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ConsOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cons_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ConsTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_console_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kconsole_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_constrain_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kconstrain_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_construct_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kconstruct_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_constructor_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kconstructor_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_context_cell_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ContextCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_coverage_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::CoverageInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cpp_gc_managed_base_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::CppGCManagedBaseMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_cpp_heap_external_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::CppHeapExternalMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_currency_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcurrencyDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_currency_sign_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcurrencySign_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_currency_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcurrency_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_current_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kcurrent_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_d_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kd_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_add_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdateAdd_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_from_fields_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdateFromFields_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_style_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdateStyle_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_time_field_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdateTimeField_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_until_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdateUntil_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_date_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdate_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_of_week_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdayOfWeek_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_of_year_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdayOfYear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_period_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdayPeriod_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_day_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kday_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdaysDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_in_month_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdaysInMonth_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_in_week_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdaysInWeek_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_in_year_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdaysInYear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_days_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdays_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_debug_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::DebugInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_debug_script_scope_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::DebugScriptScopeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_decimal_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdecimal_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_default_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdefault_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_defer_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdefer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_define_property_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdefineProperty_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_delete_property_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdeleteProperty_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_descriptor_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::DescriptorArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_detached_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdetached_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_detached_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kdetached_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dialect_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdialect_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dictionary_template_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::DictionaryTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_digital_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdigital_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_direction_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdirection_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_disambiguation_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdisambiguation_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_disjunction_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdisjunction_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dispose_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kdispose_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_disposed_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdisposed_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dollar_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdollar_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_done_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdone_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_all_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdotAll_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_brand_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_brand_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_catch_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_catch_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_default_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_default_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_for_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_for_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_generator_object_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_generator_object_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_home_object_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_home_object_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_new_target_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_new_target_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_repl_result_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_repl_result_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_result_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_result_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_static_home_object_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_static_home_object_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_switch_tag_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_switch_tag_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_dot_this_function_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdot_this_function_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_double_quotes_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kdouble_quotes_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_double_string_cache_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::DoubleStringCacheMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_e_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ke_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_eight_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::keight_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_element_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kelement_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_elements_transition_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kelements_transition_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_embedder_data_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::EmbedderDataArrayMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_array_boilerplate_description(self) -> TaggedArrayBoilerplateDescription {
        unchecked_cast::<TaggedArrayBoilerplateDescription>(self.object_at(RootIndex::EmptyArrayBoilerplateDescription))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_array_list(self) -> TaggedArrayListReadOnly {
        unchecked_cast::<TaggedArrayListReadOnly>(self.object_at(RootIndex::EmptyArrayList))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_byte_array(self) -> TaggedByteArrayReadOnly {
        unchecked_cast::<TaggedByteArrayReadOnly>(self.object_at(RootIndex::EmptyByteArray))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_closure_feedback_cell_array(self) -> TaggedClosureFeedbackCellArray {
        unchecked_cast::<TaggedClosureFeedbackCellArray>(self.object_at(RootIndex::EmptyClosureFeedbackCellArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_descriptor_array(self) -> TaggedDescriptorArrayReadOnly {
        unchecked_cast::<TaggedDescriptorArrayReadOnly>(self.object_at(RootIndex::EmptyDescriptorArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_enum_cache(self) -> TaggedEnumCache {
        unchecked_cast::<TaggedEnumCache>(self.object_at(RootIndex::EmptyEnumCache))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_feedback_metadata(self) -> TaggedFeedbackMetadata {
        unchecked_cast::<TaggedFeedbackMetadata>(self.object_at(RootIndex::EmptyFeedbackMetadata))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_fixed_array(self) -> TaggedFixedArrayReadOnly {
        unchecked_cast::<TaggedFixedArrayReadOnly>(self.object_at(RootIndex::EmptyFixedArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_function_scope_info(self) -> TaggedScopeInfoReadOnly {
        unchecked_cast::<TaggedScopeInfoReadOnly>(self.object_at(RootIndex::EmptyFunctionScopeInfo))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_object_boilerplate_description(self) -> TaggedObjectBoilerplateDescription {
        unchecked_cast::<TaggedObjectBoilerplateDescription>(
            self.object_at(RootIndex::EmptyObjectBoilerplateDescription),
        )
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_hash_map(self) -> TaggedOrderedHashMap {
        unchecked_cast::<TaggedOrderedHashMap>(self.object_at(RootIndex::EmptyOrderedHashMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_hash_set(self) -> TaggedOrderedHashSet {
        unchecked_cast::<TaggedOrderedHashSet>(self.object_at(RootIndex::EmptyOrderedHashSet))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_empty_ordered_property_dictionary(self) -> TaggedOrderedNameDictionary {
        unchecked_cast::<TaggedOrderedNameDictionary>(self.object_at(RootIndex::EmptyOrderedPropertyDictionary))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_property_array(self) -> TaggedPropertyArray {
        unchecked_cast::<TaggedPropertyArray>(self.object_at(RootIndex::EmptyPropertyArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_property_dictionary(self) -> TaggedNameDictionaryReadOnly {
        unchecked_cast::<TaggedNameDictionaryReadOnly>(self.object_at(RootIndex::EmptyPropertyDictionary))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_scope_info(self) -> TaggedScopeInfoReadOnly {
        unchecked_cast::<TaggedScopeInfoReadOnly>(self.object_at(RootIndex::EmptyScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_slow_element_dictionary(self) -> TaggedNumberDictionaryReadOnly {
        unchecked_cast::<TaggedNumberDictionaryReadOnly>(self.object_at(RootIndex::EmptySlowElementDictionary))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kempty_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_swiss_property_dictionary(self) -> TaggedSwissNameDictionary {
        unchecked_cast::<TaggedSwissNameDictionary>(self.object_at(RootIndex::EmptySwissPropertyDictionary))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_symbol_table(self) -> TaggedRegisteredSymbolTable {
        unchecked_cast::<TaggedRegisteredSymbolTable>(self.object_at(RootIndex::EmptySymbolTable))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_weak_array_list(self) -> TaggedWeakArrayListReadOnly {
        unchecked_cast::<TaggedWeakArrayListReadOnly>(self.object_at(RootIndex::EmptyWeakArrayList))
    }

    #[inline(always)]
    pub unsafe fn unchecked_empty_weak_fixed_array(self) -> TaggedWeakFixedArrayReadOnly {
        unchecked_cast::<TaggedWeakFixedArrayReadOnly>(self.object_at(RootIndex::EmptyWeakFixedArray))
    }

    #[inline(always)]
    pub unsafe fn unchecked_end_range_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kendRange_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_engineering_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kengineering_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_enum_cache_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::EnumCacheMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_enumerable_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kenumerable_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ephemeron_hash_table_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::EphemeronHashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_epoch_milliseconds_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kepochMilliseconds_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_epoch_nanoseconds_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kepochNanoseconds_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_equals_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kequals_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_era_year_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::keraYear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_era_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kera_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_end_pos_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kerror_end_pos_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_message_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kerror_message_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_script_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kerror_script_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_stack_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ErrorStackDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_stack_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kerror_stack_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_start_pos_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kerror_start_pos_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kerror_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_error_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kerror_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_errors_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kerrors_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_eval_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::keval_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_except_zero_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kexceptZero_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exception(self) -> TaggedExceptionHoleReadOnly {
        unchecked_cast::<TaggedExceptionHoleReadOnly>(self.object_at(RootIndex::Exception))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exception_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kexception_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exclamation_mark_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kexclamation_mark_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exec_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kexec_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_expand_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kexpand_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponent_integer_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kexponentInteger_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponent_minus_sign_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kexponentMinusSign_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_exponent_separator_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kexponentSeparator_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_internalized_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ExternalInternalizedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_internalized_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ExternalInternalizedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ExternalMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ExternalOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_external_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ExternalTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_f_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kf_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fallback_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfallback_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_false_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfalse_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_false_value(self) -> TaggedFalse {
        unchecked_cast::<TaggedFalse>(self.object_at(RootIndex::FalseValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_feedback_metadata_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::FeedbackMetadataArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_feedback_vector_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::FeedbackVectorMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fields_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfields_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_first_day_of_week_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfirstDayOfWeek_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_first_day_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfirstDay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_first_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfirst_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_five_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfive_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::FixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_cow_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::FixedCOWArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fixed_double_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::FixedDoubleArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_flags_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kflags_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_floor_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfloor_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_for_in_enumerator_holder_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ForInEnumeratorHolderMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_foreign_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ForeignMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_format_matcher_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kformatMatcher_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_format_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kformat_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_four_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfour_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fraction_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfraction_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractional_digits_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfractionalDigits_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractional_second_digits_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfractionalSecondDigits_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_fractional_second_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfractionalSecond_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_free_space_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::FreeSpaceMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_from_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfrom_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_frozen_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kfrozen_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_full_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfull_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_native_code_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfunction_native_code_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfunction_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_template_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::FunctionTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_template_rare_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::FunctionTemplateRareDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_function_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kfunction_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_g_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kg_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_offset_nanoseconds_for_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgetOffsetNanosecondsFor_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_own_property_descriptor_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgetOwnPropertyDescriptor_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_possible_instants_for_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgetPossibleInstantsFor_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_prototype_of_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgetPrototypeOf_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_time_zone_transition_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgetTimeZoneTransition_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_space_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kget_space_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_get_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kget_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_this_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kglobalThis_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_dictionary_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::GlobalDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_property_cell_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::GlobalPropertyCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kglobal_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_global_this_binding_scope_info(self) -> TaggedScopeInfoReadOnly {
        unchecked_cast::<TaggedScopeInfoReadOnly>(self.object_at(RootIndex::GlobalThisBindingScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_granularity_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgranularity_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_grapheme_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgrapheme_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_greater_than_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgreater_than_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_group_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgroup_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_groups_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgroups_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_growable_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kgrowable_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h11_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kh11_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h12_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kh12_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h23_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kh23_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h24_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kh24_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_h_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kh_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_ceil_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khalfCeil_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_even_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khalfEven_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_expand_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khalfExpand_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_floor_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khalfFloor_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_half_trunc_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khalfTrunc_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_indices_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khasIndices_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_instance_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::khas_instance_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_has_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khas_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_seed(self) -> TaggedHashSeedWrapper {
        unchecked_cast::<TaggedHashSeedWrapper>(self.object_at(RootIndex::HashSeed))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_seed_wrapper_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::HashSeedWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khash_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_table_hole_value(self) -> TaggedHashTableHole {
        unchecked_cast::<TaggedHashTableHole>(self.object_at(RootIndex::HashTableHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hash_table_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::HashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_heap_number_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::HeapNumberMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hole_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::HoleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hole_nan_value(self) -> TaggedHeapNumberReadOnly {
        unchecked_cast::<TaggedHeapNumberReadOnly>(self.object_at(RootIndex::HoleNanValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour12_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khour12_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour_cycle_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khourCycle_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour_cycles_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khourCycles_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hour_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khour_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hours_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khoursDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hours_in_day_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khoursInDay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_hours_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::khours_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_i_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ki_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_id_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kid_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ideo_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kideo_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ignore_case_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kignoreCase_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ignore_punctuation_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kignorePunctuation_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_illegal_access_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::killegal_access_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_illegal_argument_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::killegal_argument_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_immutable_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kimmutable_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_in_leap_year_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kinLeapYear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_index_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kindex_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_indices_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kindices_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kinfinity_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_infinity_value(self) -> TaggedHeapNumberReadOnly {
        unchecked_cast::<TaggedHeapNumberReadOnly>(self.object_at(RootIndex::InfinityValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_input_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kinput_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_instance_members_initializer_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kinstance_members_initializer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_instruction_stream_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::InstructionStreamMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_integer_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kinteger_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_interceptor_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::InterceptorInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_internalized_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::InternalizedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_internalized_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::InternalizedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_interpreter_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::InterpreterDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_interpreter_trampoline_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kinterpreter_trampoline_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_intl_fallback_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kintl_fallback_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_invalid_prototype_validity_cell(self) -> TaggedCellReadOnly {
        unchecked_cast::<TaggedCellReadOnly>(self.object_at(RootIndex::InvalidPrototypeValidityCell))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ir_regexp_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::IrRegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_is_extensible_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisExtensible_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_is_word_like_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisWordLike_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_is_concat_spreadable_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kis_concat_spreadable_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso8601_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kiso8601_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_day_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisoDay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_hour_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisoHour_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_microsecond_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisoMicrosecond_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_millisecond_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisoMillisecond_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_minute_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisoMinute_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_month_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisoMonth_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_nanosecond_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisoNanosecond_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_second_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisoSecond_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iso_year_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kisoYear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_iterator_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kiterator_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_j_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kj_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_js_memory_estimate_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kjsMemoryEstimate_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_js_memory_range_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kjsMemoryRange_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_k_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kk_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_kana_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kkana_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_keys_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kkeys_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_l_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kl_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_language_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klanguageDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_language_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klanguage_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_largest_unit_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klargestUnit_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_last_index_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klastIndex_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_last_chunk_handling_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klast_chunk_handling_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_80_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_80_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_81_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_81_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_82_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_82_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_83_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_83_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_84_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_84_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_85_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_85_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_86_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_86_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_87_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_87_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_88_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_88_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_89_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_89_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8a_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_8a_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8b_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_8b_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8c_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_8c_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8d_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_8d_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8e_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_8e_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_8f_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_8f_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_90_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_90_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_91_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_91_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_92_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_92_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_93_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_93_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_94_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_94_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_95_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_95_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_96_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_96_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_97_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_97_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_98_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_98_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_99_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_99_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9a_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_9a_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9b_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_9b_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9c_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_9c_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9d_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_9d_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9e_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_9e_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_9f_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_9f_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a0_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_a0_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a1_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_a1_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a2_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_a2_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a3_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_a3_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a4_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_a4_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a5_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_a5_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a6_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_a6_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a7_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_a7_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a8_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_a8_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_a9_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_a9_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_aa_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_aa_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ab_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ab_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ac_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ac_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ad_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ad_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ae_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ae_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_af_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_af_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b0_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_b0_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b1_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_b1_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b2_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_b2_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b3_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_b3_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b4_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_b4_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b5_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_b5_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b6_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_b6_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b7_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_b7_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b8_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_b8_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_b9_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_b9_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ba_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ba_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bb_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_bb_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bc_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_bc_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bd_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_bd_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_be_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_be_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_bf_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_bf_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c0_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_c0_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c1_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_c1_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c2_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_c2_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c3_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_c3_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c4_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_c4_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c5_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_c5_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c6_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_c6_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c7_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_c7_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c8_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_c8_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_c9_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_c9_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ca_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ca_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cb_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_cb_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cc_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_cc_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cd_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_cd_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ce_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ce_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_cf_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_cf_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d0_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_d0_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d1_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_d1_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d2_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_d2_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d3_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_d3_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d4_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_d4_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d5_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_d5_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d6_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_d6_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d7_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_d7_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d8_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_d8_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_d9_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_d9_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_da_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_da_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_db_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_db_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_dc_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_dc_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_dd_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_dd_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_de_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_de_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_df_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_df_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e0_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_e0_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e1_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_e1_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e2_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_e2_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e3_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_e3_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e4_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_e4_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e5_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_e5_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e6_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_e6_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e7_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_e7_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e8_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_e8_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_e9_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_e9_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ea_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ea_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_eb_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_eb_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ec_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ec_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ed_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ed_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ee_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ee_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ef_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ef_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f0_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_f0_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f1_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_f1_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f2_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_f2_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f3_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_f3_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f4_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_f4_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f5_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_f5_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f6_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_f6_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f7_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_f7_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f8_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_f8_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_f9_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_f9_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fa_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_fa_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fb_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_fb_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fc_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_fc_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fd_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_fd_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_fe_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_fe_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_latin1_ff_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klatin1_ff_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_length_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klength_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_less_precision_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klessPrecision_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_less_than_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kless_than_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_let_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klet_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_letter_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kletter_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_line_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kline_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_linear_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klinear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_list_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klist_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_literal_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kliteral_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler1_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::LoadHandler1Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler2_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::LoadHandler2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler3_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::LoadHandler3Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler4_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::LoadHandler4Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_load_handler5_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::LoadHandler5Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_locale_matcher_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klocaleMatcher_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_locale_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klocale_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_long_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klong_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_loose_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kloose_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_lower_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::klower_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ltr_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kltr_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_m_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::km_string))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_many_closures_cell(self) -> TaggedFeedbackCell {
        unchecked_cast::<TaggedFeedbackCell>(self.object_at(RootIndex::ManyClosuresCell))
    }

    #[inline(always)]
    pub unsafe fn unchecked_many_closures_cell_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ManyClosuresCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_match_all_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kmatch_all_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_match_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kmatch_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_byte_length_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmax_byte_length_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_safe_integer(self) -> TaggedHeapNumberReadOnly {
        unchecked_cast::<TaggedHeapNumberReadOnly>(self.object_at(RootIndex::MaxSafeInteger))
    }

    #[inline(always)]
    pub unsafe fn unchecked_max_uint_32(self) -> TaggedHeapNumberReadOnly {
        unchecked_cast::<TaggedHeapNumberReadOnly>(self.object_at(RootIndex::MaxUInt32))
    }

    #[inline(always)]
    pub unsafe fn unchecked_maximum_fraction_digits_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmaximumFractionDigits_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_maximum_significant_digits_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmaximumSignificantDigits_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_medium_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmedium_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_mega_dom_handler_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::MegaDomHandlerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_mega_dom_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kmega_dom_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_megamorphic_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kmegamorphic_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_merge_fields_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmergeFields_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_message_object_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::JSMessageObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_message_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmessage_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_meta_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::MetaMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_meta_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmeta_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_microsecond_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmicrosecond_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_microseconds_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmicrosecondsDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_microseconds_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmicroseconds_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_millisecond_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmillisecond_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_milliseconds_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmillisecondsDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_milliseconds_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmilliseconds_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_min2_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmin2_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimal_days_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminimalDays_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimum_fraction_digits_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminimumFractionDigits_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimum_integer_digits_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminimumIntegerDigits_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minimum_significant_digits_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminimumSignificantDigits_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_sign_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminusSign_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_0(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminus_0))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_infinity_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminus_Infinity_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_infinity_value(self) -> TaggedHeapNumberReadOnly {
        unchecked_cast::<TaggedHeapNumberReadOnly>(self.object_at(RootIndex::MinusInfinityValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminus_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minus_zero_value(self) -> TaggedHeapNumberReadOnly {
        unchecked_cast::<TaggedHeapNumberReadOnly>(self.object_at(RootIndex::MinusZeroValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minute_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminute_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minutes_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminutesDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_minutes_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kminutes_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_info_entry_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SourceTextModuleInfoEntryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ModuleInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_module_request_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ModuleRequestMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_month_code_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmonthCode_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_month_day_from_fields_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmonthDayFromFields_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_month_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmonth_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_months_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmonthsDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_months_in_year_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmonthsInYear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_months_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmonths_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_more_precision_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmorePrecision_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_multiline_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kmultiline_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_n_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kn_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_dictionary_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::NameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kname_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_name_to_index_hash_table_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::NameToIndexHashTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knan_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nan_value(self) -> TaggedHeapNumberReadOnly {
        unchecked_cast::<TaggedHeapNumberReadOnly>(self.object_at(RootIndex::NanValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanosecond_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knanosecond_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanoseconds_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knanosecondsDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nanoseconds_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knanoseconds_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_narrow_symbol_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knarrowSymbol_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_narrow_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knarrow_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_context_index_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::knative_context_index_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_scope_info(self) -> TaggedScopeInfoReadOnly {
        unchecked_cast::<TaggedScopeInfoReadOnly>(self.object_at(RootIndex::NativeScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_native_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knative_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_negative_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knegative_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_never_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knever_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_next_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knext_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nine_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knine_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_no_closures_cell_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::NoClosuresCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_none_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knone_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_nonextensible_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::knonextensible_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_noop_indexed_interceptor_info(self) -> TaggedInterceptorInfo {
        unchecked_cast::<TaggedInterceptorInfo>(self.object_at(RootIndex::NoOpIndexedInterceptorInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_noop_named_interceptor_info(self) -> TaggedInterceptorInfo {
        unchecked_cast::<TaggedInterceptorInfo>(self.object_at(RootIndex::NoOpNamedInterceptorInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_normal_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knormal_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_not_equal_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knot_equal_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_not_mapped_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::knot_mapped_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_notation_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knotation_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::NullMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knull_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knull_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_null_value(self) -> TaggedNullReadOnly {
        unchecked_cast::<TaggedNullReadOnly>(self.object_at(RootIndex::NullValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_dictionary_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::NumberDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knumber_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_number_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knumber_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_numbering_system_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knumberingSystem_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_numbering_systems_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knumberingSystems_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_numeric_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::knumeric_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_o_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ko_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_boilerplate_description_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ObjectBoilerplateDescriptionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kobject_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_template_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ObjectTemplateInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_object_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kobject_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_offset_nanoseconds_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::koffsetNanoseconds_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_offset_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::koffset_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ok_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kok_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_on_heap_basic_block_profiler_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::OnHeapBasicBlockProfilerDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_closure_cell_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::OneClosureCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_pointer_filler_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::OnePointerFillerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_one_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kone_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_brace_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kopen_brace_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_bracket_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kopen_bracket_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_open_parenthesis_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kopen_parenthesis_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_optimized_out(self) -> TaggedOptimizedOut {
        unchecked_cast::<TaggedOptimizedOut>(self.object_at(RootIndex::OptimizedOut))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_hash_map_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::OrderedHashMapMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_hash_set_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::OrderedHashSetMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordered_name_dictionary_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::OrderedNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_ordinal_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kordinal_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_other_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kother_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_overflow_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::koverflow_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_own_keys_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kownKeys_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_p_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kp_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_sign_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kpercentSign_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_sign_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kpercent_sign_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_percent_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kpercent_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_pipe_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kpipe_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_plain_date_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kplainDate_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_plain_time_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kplainTime_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_plus_sign_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kplusSign_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_plus_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kplus_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_position_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kposition_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_preallocated_number_string_table(self) -> TaggedFixedArrayReadOnly {
        unchecked_cast::<TaggedFixedArrayReadOnly>(self.object_at(RootIndex::PreallocatedNumberStringTable))
    }

    #[inline(always)]
    pub unsafe fn unchecked_preparse_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::PreparseDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prevent_extensions_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kpreventExtensions_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_private_constructor_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kprivate_constructor_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_awaited_by_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kpromise_awaited_by_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_capability_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::PromiseCapabilityMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_debug_message_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kpromise_debug_message_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_forwarding_handler_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kpromise_forwarding_handler_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_fulfill_reaction_job_task_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::PromiseFulfillReactionJobTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_handled_by_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kpromise_handled_by_symbol))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_promise_hole_value(self) -> TaggedPromiseHole {
        unchecked_cast::<TaggedPromiseHole>(self.object_at(RootIndex::PromiseHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_reaction_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::PromiseReactionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_reject_reaction_job_task_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::PromiseRejectReactionJobTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_resolve_thenable_job_task_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::PromiseResolveThenableJobTaskMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_promise_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kpromise_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_property_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::PropertyArrayMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_property_cell_hole_value(self) -> TaggedPropertyCellHole {
        unchecked_cast::<TaggedPropertyCellHole>(self.object_at(RootIndex::PropertyCellHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_property_descriptor_object_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::PropertyDescriptorObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_protected_fixed_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ProtectedFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_protected_weak_fixed_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ProtectedWeakFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_proto_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kproto_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::PrototypeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_shared_closure_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::PrototypeSharedClosureInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_prototype_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kprototype_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_proxy_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kproxy_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_q_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kq_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_quarter_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kquarter_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_query_colon_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kquery_colon_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_question_mark_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kquestion_mark_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_r_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kr_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_raw_json_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kraw_json_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_raw_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kraw_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_read_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kread_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_boilerplate_description_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::RegExpBoilerplateDescriptionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::RegExpDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_data_wrapper_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::RegExpDataWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_match_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::RegExpMatchInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_result_regexp_input_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kregexp_result_regexp_input_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_result_regexp_last_index_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kregexp_result_regexp_last_index_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_regexp_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kregexp_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_region_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kregion_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_registered_symbol_table_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::RegisteredSymbolTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_reject_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kreject_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_related_year_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::krelatedYear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_relative_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::krelativeTo_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_replace_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kreplace_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_resizable_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kresizable_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_resolve_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kresolve_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_return_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kreturn_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_revoke_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::krevoke_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_rounding_increment_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kroundingIncrement_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_rounding_mode_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kroundingMode_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_rounding_priority_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kroundingPriority_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_rtl_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::krtl_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_s_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ks_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_scientific_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kscientific_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_scope_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ScopeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_context_table_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ScriptContextTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ScriptMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_or_module_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ScriptOrModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_script_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kscript_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sealed_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::ksealed_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_search_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::ksearch_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_second_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksecond_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seconds_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksecondsDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seconds_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kseconds_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_segment_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksegment_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_self_reference_marker(self) -> TaggedSelfReferenceMarker {
        unchecked_cast::<TaggedSelfReferenceMarker>(self.object_at(RootIndex::SelfReferenceMarker))
    }

    #[inline(always)]
    pub unsafe fn unchecked_semicolon_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksemicolon_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sensitivity_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksensitivity_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sentence_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksentence_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sep_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksep_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seq_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SeqOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seq_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SeqTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_prototype_of_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksetPrototypeOf_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_space_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kset_space_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_set_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kset_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_seven_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kseven_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shadow_realm_scope_info(self) -> TaggedScopeInfoReadOnly {
        unchecked_cast::<TaggedScopeInfoReadOnly>(self.object_at(RootIndex::ShadowRealmScopeInfo))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_external_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SharedExternalOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_external_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SharedExternalTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_function_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SharedFunctionInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_function_info_wrapper_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SharedFunctionInfoWrapperMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_seq_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SharedSeqOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_seq_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SharedSeqTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kshared_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_uncached_external_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SharedUncachedExternalOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_shared_uncached_external_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SharedUncachedExternalTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_short_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kshort_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sign_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksignDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sign_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksign_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_simple_name_dictionary_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SimpleNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_simple_number_dictionary_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SimpleNumberDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_single_quote_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksingle_quote_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_six_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksix_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_size_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksize_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_slash_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kslash_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sliced_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SlicedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sliced_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SlicedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sloppy_arguments_elements_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SloppyArgumentsElementsMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_hash_map_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SmallOrderedHashMapMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_hash_set_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SmallOrderedHashSetMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_small_ordered_name_dictionary_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SmallOrderedNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_smallest_unit_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksmallestUnit_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_smi_max_value_plus_one(self) -> TaggedHeapNumberReadOnly {
        unchecked_cast::<TaggedHeapNumberReadOnly>(self.object_at(RootIndex::SmiMaxValuePlusOne))
    }

    #[inline(always)]
    pub unsafe fn unchecked_smi_min_value(self) -> TaggedHeapNumberReadOnly {
        unchecked_cast::<TaggedHeapNumberReadOnly>(self.object_at(RootIndex::SmiMinValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sort_state_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SortStateMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_text_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksourceText_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksource_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_source_text_module_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SourceTextModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_space_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kspace_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_species_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kspecies_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_split_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::ksplit_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_trace_limit_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kstackTraceLimit_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_frame_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::StackFrameInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kstack_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_stack_trace_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::StackTraceInfoMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_stale_register(self) -> TaggedStaleRegister {
        unchecked_cast::<TaggedStaleRegister>(self.object_at(RootIndex::StaleRegister))
    }

    #[inline(always)]
    pub unsafe fn unchecked_standard_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kstandard_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_start_range_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kstartRange_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_static_initializer_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kstatic_initializer_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_sticky_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksticky_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler0_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::StoreHandler0Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler1_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::StoreHandler1Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler2_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::StoreHandler2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_store_handler3_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::StoreHandler3Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_strict_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kstrict_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kstring_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_string_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kstring_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_strip_if_integer_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kstripIfInteger_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_style_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kstyle_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_suppressed_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksuppressed_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_swiss_name_dictionary_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SwissNameDictionaryMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SymbolMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_species_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksymbol_species_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_symbol_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ksymbol_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_synthetic_module_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::SyntheticModuleMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_t_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kt_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_target_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktarget_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_tdz_hole_value(self) -> TaggedTdzHole {
        unchecked_cast::<TaggedTdzHole>(self.object_at(RootIndex::TdzHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_literal_function_literal_id_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::ktemplate_literal_function_literal_id_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_literal_slot_id_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::ktemplate_literal_slot_id_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_template_object_description_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TemplateObjectDescriptionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_term_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kterm_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_termination_exception(self) -> TaggedTerminationException {
        unchecked_cast::<TaggedTerminationException>(self.object_at(RootIndex::TerminationException))
    }

    #[inline(always)]
    pub unsafe fn unchecked_text_info_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktextInfo_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_the_hole_value(self) -> TaggedTheHoleReadOnly {
        unchecked_cast::<TaggedTheHoleReadOnly>(self.object_at(RootIndex::TheHoleValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_then_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kthen_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_thin_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ThinOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_thin_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::ThinTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_this_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kthis_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_three_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kthree_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_throw_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kthrow_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_tilde_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktilde_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_style_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktimeStyle_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zone_id_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktimeZoneId_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zone_name_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktimeZoneName_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zone_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktimeZone_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_time_zones_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktimeZones_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_timed_out_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktimed_out_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_json_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktoJSON_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_string_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktoString_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_primitive_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kto_primitive_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_to_string_tag_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kto_string_tag_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_total_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktotal_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trailing_zero_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktrailingZeroDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_transition_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TransitionArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_true_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktrue_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_true_value(self) -> TaggedTrue {
        unchecked_cast::<TaggedTrue>(self.object_at(RootIndex::TrueValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trunc_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktrunc_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_byte_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TrustedByteArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_fixed_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TrustedFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_foreign_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TrustedForeignMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_trusted_weak_fixed_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TrustedWeakFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_tuple2_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::Tuple2Map))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_bitset_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurbofanBitsetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_heap_constant_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurbofanHeapConstantTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_other_number_constant_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurbofanOtherNumberConstantTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_range_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurbofanRangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turbofan_union_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurbofanUnionTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_float64range_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurboshaftFloat64RangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_float64set_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurboshaftFloat64SetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word32range_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurboshaftWord32RangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word32set_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurboshaftWord32SetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word64range_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurboshaftWord64RangeTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_turboshaft_word64set_type_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TurboshaftWord64SetTypeMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_digit_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktwo_digit_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_pointer_filler_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::TwoPointerFillerMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_two_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktwo_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_type_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ktype_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_u_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ku_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_internalized_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::UncachedExternalInternalizedOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_internalized_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::UncachedExternalInternalizedTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_one_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::UncachedExternalOneByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncached_external_two_byte_string_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::UncachedExternalTwoByteStringMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_with_preparse_data_and_job_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::UncompiledDataWithPreparseDataAndJobMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_with_preparse_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::UncompiledDataWithPreparseDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_without_preparse_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::UncompiledDataWithoutPreparseDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uncompiled_data_without_preparse_data_with_job_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::UncompiledDataWithoutPreparseDataWithJobMap))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_undefined_context_cell(self) -> TaggedContextCell {
        unchecked_cast::<TaggedContextCell>(self.object_at(RootIndex::UndefinedContextCell))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::UndefinedMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_nan_value(self) -> TaggedHeapNumberReadOnly {
        unchecked_cast::<TaggedHeapNumberReadOnly>(self.object_at(RootIndex::UndefinedNanValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kundefined_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_to_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kundefined_to_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_undefined_value(self) -> TaggedUndefinedReadOnly {
        unchecked_cast::<TaggedUndefinedReadOnly>(self.object_at(RootIndex::UndefinedValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_underscore_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kunderscore_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unicode_sets_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kunicodeSets_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unicode_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kunicode_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_heap_number_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::UninitializedHeapNumberMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kuninitialized_symbol))
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn unchecked_uninitialized_value(self) -> TaggedUninitializedHole {
        unchecked_cast::<TaggedUninitializedHole>(self.object_at(RootIndex::UninitializedValue))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unit_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kunitDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unit_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kunit_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unknown_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kunknown_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_unscopables_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kunscopables_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_upper_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kupper_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_usage_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kusage_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_use_grouping_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kuseGrouping_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_v_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kv_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_value_of_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kvalueOf_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_value_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kvalue_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_variants_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kvariants_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_w_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kw_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_capi_function_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmCapiFunctionDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_continuation_object_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmContinuationObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_cross_instance_call_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kwasm_cross_instance_call_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_debug_proxy_cache_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kwasm_debug_proxy_cache_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_debug_proxy_names_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kwasm_debug_proxy_names_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_dispatch_table_for_imports_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmDispatchTableForImportsMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_dispatch_table_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmDispatchTableMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_tag_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmExceptionTagMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_tag_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kwasm_exception_tag_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exception_values_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kwasm_exception_values_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_exported_function_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmExportedFunctionDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_fast_api_call_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmFastApiCallDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_func_ref_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmFuncRefMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_import_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmImportDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_internal_function_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmInternalFunctionMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_null(self) -> TaggedWasmNull {
        unchecked_cast::<TaggedWasmNull>(self.object_at(RootIndex::WasmNull))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_null_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmNullMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_resume_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmResumeDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_stack_object_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmStackObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_string_view_iter_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmStringViewIterMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_suspender_object_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmSuspenderObjectMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_trusted_instance_data_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmTrustedInstanceDataMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_type_info_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WasmTypeInfoMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_wasm_uncatchable_symbol(self) -> TaggedSymbol {
        unchecked_cast::<TaggedSymbol>(self.object_at(RootIndex::kwasm_uncatchable_symbol))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_array_list_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WeakArrayListMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_cell_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WeakCellMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_fixed_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WeakFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weak_homomorphic_fixed_array_map(self) -> TaggedMapReadOnly {
        unchecked_cast::<TaggedMapReadOnly>(self.object_at(RootIndex::WeakHomomorphicFixedArrayMap))
    }

    #[inline(always)]
    pub unsafe fn unchecked_week_info_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kweekInfo_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_week_of_year_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kweekOfYear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_week_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kweek_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weekday_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kweekday_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weekend_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kweekend_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weeks_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kweeksDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_weeks_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kweeks_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_with_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kwith_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_word_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kword_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_writable_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kwritable_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_written_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kwritten_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_x_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kx_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_y_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::ky_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_month_from_fields_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kyearMonthFromFields_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_name_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kyearName_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_of_week_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kyearOfWeek_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_year_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kyear_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_years_display_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kyearsDisplay_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_years_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kyears_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_z_string_2(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kz_string))
    }

    #[inline(always)]
    pub unsafe fn unchecked_zero_string(self) -> TaggedInternalizedString {
        unchecked_cast::<TaggedInternalizedString>(self.object_at(RootIndex::kzero_string))
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map(self) -> TaggedMapReadOnly {
        self.unchecked_uncompiled_data_with_preparse_data_and_job_map()
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_with_preparse_data_map(self) -> TaggedMapReadOnly {
        self.unchecked_uncompiled_data_with_preparse_data_map()
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_map(self) -> TaggedMapReadOnly {
        self.unchecked_uncompiled_data_without_preparse_data_map()
    }

    #[inline(always)]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map(self) -> TaggedMapReadOnly {
        self.unchecked_uncompiled_data_without_preparse_data_with_job_map()
    }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn undefined_context_cell(self) -> TaggedContextCell { self.unchecked_undefined_context_cell() }

    #[inline(always)]
    pub unsafe fn undefined_map(self) -> TaggedMapReadOnly { self.unchecked_undefined_map() }

    #[inline(always)]
    pub unsafe fn undefined_nan_value(self) -> TaggedHeapNumberReadOnly { self.unchecked_undefined_nan_value() }

    #[inline(always)]
    pub unsafe fn undefined_string(self) -> TaggedInternalizedString { self.unchecked_undefined_string() }

    #[inline(always)]
    pub unsafe fn undefined_to_string(self) -> TaggedInternalizedString { self.unchecked_undefined_to_string() }

    #[inline(always)]
    pub unsafe fn undefined_value(self) -> TaggedUndefinedReadOnly { self.unchecked_undefined_value() }

    #[inline(always)]
    pub unsafe fn underscore_string(self) -> TaggedInternalizedString { self.unchecked_underscore_string() }

    #[inline(always)]
    pub unsafe fn unicode_sets_string(self) -> TaggedInternalizedString { self.unchecked_unicode_sets_string() }

    #[inline(always)]
    pub unsafe fn unicode_string(self) -> TaggedInternalizedString { self.unchecked_unicode_string() }

    #[inline(always)]
    pub unsafe fn uninitialized_heap_number_map(self) -> TaggedMapReadOnly {
        self.unchecked_uninitialized_heap_number_map()
    }

    #[inline(always)]
    pub unsafe fn uninitialized_symbol(self) -> TaggedSymbol { self.unchecked_uninitialized_symbol() }

    #[cfg(feature = "testing")]
    #[inline(always)]
    pub unsafe fn uninitialized_value(self) -> TaggedUninitializedHole { self.unchecked_uninitialized_value() }

    #[inline(always)]
    pub unsafe fn unit_display_string(self) -> TaggedInternalizedString { self.unchecked_unit_display_string() }

    #[inline(always)]
    pub unsafe fn unit_string(self) -> TaggedInternalizedString { self.unchecked_unit_string() }

    #[inline(always)]
    pub unsafe fn unknown_string(self) -> TaggedInternalizedString { self.unchecked_unknown_string() }

    #[inline(always)]
    pub unsafe fn unscopables_symbol(self) -> TaggedSymbol { self.unchecked_unscopables_symbol() }

    #[inline(always)]
    pub unsafe fn upper_string(self) -> TaggedInternalizedString { self.unchecked_upper_string() }

    #[inline(always)]
    pub unsafe fn usage_string(self) -> TaggedInternalizedString { self.unchecked_usage_string() }

    #[inline(always)]
    pub unsafe fn use_grouping_string(self) -> TaggedInternalizedString { self.unchecked_use_grouping_string() }

    #[inline(always)]
    pub unsafe fn v_string_2(self) -> TaggedInternalizedString { self.unchecked_v_string_2() }

    #[inline(always)]
    pub unsafe fn value_of_string(self) -> TaggedInternalizedString { self.unchecked_value_of_string() }

    #[inline(always)]
    pub unsafe fn value_string(self) -> TaggedInternalizedString { self.unchecked_value_string() }

    #[inline(always)]
    pub unsafe fn variants_string(self) -> TaggedInternalizedString { self.unchecked_variants_string() }

    #[inline(always)]
    pub unsafe fn w_string_2(self) -> TaggedInternalizedString { self.unchecked_w_string_2() }

    #[inline(always)]
    pub unsafe fn wasm_capi_function_data_map(self) -> TaggedMapReadOnly {
        self.unchecked_wasm_capi_function_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_continuation_object_map(self) -> TaggedMapReadOnly {
        self.unchecked_wasm_continuation_object_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_cross_instance_call_symbol(self) -> TaggedSymbol {
        self.unchecked_wasm_cross_instance_call_symbol()
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_cache_symbol(self) -> TaggedSymbol { self.unchecked_wasm_debug_proxy_cache_symbol() }

    #[inline(always)]
    pub unsafe fn wasm_debug_proxy_names_symbol(self) -> TaggedSymbol { self.unchecked_wasm_debug_proxy_names_symbol() }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_for_imports_map(self) -> TaggedMapReadOnly {
        self.unchecked_wasm_dispatch_table_for_imports_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_dispatch_table_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_dispatch_table_map() }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_exception_tag_map() }

    #[inline(always)]
    pub unsafe fn wasm_exception_tag_symbol(self) -> TaggedSymbol { self.unchecked_wasm_exception_tag_symbol() }

    #[inline(always)]
    pub unsafe fn wasm_exception_values_symbol(self) -> TaggedSymbol { self.unchecked_wasm_exception_values_symbol() }

    #[inline(always)]
    pub unsafe fn wasm_exported_function_data_map(self) -> TaggedMapReadOnly {
        self.unchecked_wasm_exported_function_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_fast_api_call_data_map(self) -> TaggedMapReadOnly {
        self.unchecked_wasm_fast_api_call_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_func_ref_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_func_ref_map() }

    #[inline(always)]
    pub unsafe fn wasm_import_data_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_import_data_map() }

    #[inline(always)]
    pub unsafe fn wasm_internal_function_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_internal_function_map() }

    #[inline(always)]
    pub unsafe fn wasm_null(self) -> TaggedWasmNull { self.unchecked_wasm_null() }

    #[inline(always)]
    pub unsafe fn wasm_null_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_null_map() }

    #[inline(always)]
    pub unsafe fn wasm_resume_data_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_resume_data_map() }

    #[inline(always)]
    pub unsafe fn wasm_stack_object_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_stack_object_map() }

    #[inline(always)]
    pub unsafe fn wasm_string_view_iter_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_string_view_iter_map() }

    #[inline(always)]
    pub unsafe fn wasm_suspender_object_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_suspender_object_map() }

    #[inline(always)]
    pub unsafe fn wasm_trusted_instance_data_map(self) -> TaggedMapReadOnly {
        self.unchecked_wasm_trusted_instance_data_map()
    }

    #[inline(always)]
    pub unsafe fn wasm_type_info_map(self) -> TaggedMapReadOnly { self.unchecked_wasm_type_info_map() }

    #[inline(always)]
    pub unsafe fn wasm_uncatchable_symbol(self) -> TaggedSymbol { self.unchecked_wasm_uncatchable_symbol() }

    #[inline(always)]
    pub unsafe fn weak_array_list_map(self) -> TaggedMapReadOnly { self.unchecked_weak_array_list_map() }

    #[inline(always)]
    pub unsafe fn weak_cell_map(self) -> TaggedMapReadOnly { self.unchecked_weak_cell_map() }

    #[inline(always)]
    pub unsafe fn weak_fixed_array_map(self) -> TaggedMapReadOnly { self.unchecked_weak_fixed_array_map() }

    #[inline(always)]
    pub unsafe fn weak_homomorphic_fixed_array_map(self) -> TaggedMapReadOnly {
        self.unchecked_weak_homomorphic_fixed_array_map()
    }

    #[inline(always)]
    pub unsafe fn week_info_string(self) -> TaggedInternalizedString { self.unchecked_week_info_string() }

    #[inline(always)]
    pub unsafe fn week_of_year_string(self) -> TaggedInternalizedString { self.unchecked_week_of_year_string() }

    #[inline(always)]
    pub unsafe fn week_string(self) -> TaggedInternalizedString { self.unchecked_week_string() }

    #[inline(always)]
    pub unsafe fn weekday_string(self) -> TaggedInternalizedString { self.unchecked_weekday_string() }

    #[inline(always)]
    pub unsafe fn weekend_string(self) -> TaggedInternalizedString { self.unchecked_weekend_string() }

    #[inline(always)]
    pub unsafe fn weeks_display_string(self) -> TaggedInternalizedString { self.unchecked_weeks_display_string() }

    #[inline(always)]
    pub unsafe fn weeks_string(self) -> TaggedInternalizedString { self.unchecked_weeks_string() }

    #[inline(always)]
    pub unsafe fn with_string(self) -> TaggedInternalizedString { self.unchecked_with_string() }

    #[inline(always)]
    pub unsafe fn word_string(self) -> TaggedInternalizedString { self.unchecked_word_string() }

    #[inline(always)]
    pub unsafe fn writable_string(self) -> TaggedInternalizedString { self.unchecked_writable_string() }

    #[inline(always)]
    pub unsafe fn written_string(self) -> TaggedInternalizedString { self.unchecked_written_string() }

    #[inline(always)]
    pub unsafe fn x_string_2(self) -> TaggedInternalizedString { self.unchecked_x_string_2() }

    #[inline(always)]
    pub unsafe fn y_string_2(self) -> TaggedInternalizedString { self.unchecked_y_string_2() }

    #[inline(always)]
    pub unsafe fn year_month_from_fields_string(self) -> TaggedInternalizedString {
        self.unchecked_year_month_from_fields_string()
    }

    #[inline(always)]
    pub unsafe fn year_name_string(self) -> TaggedInternalizedString { self.unchecked_year_name_string() }

    #[inline(always)]
    pub unsafe fn year_of_week_string(self) -> TaggedInternalizedString { self.unchecked_year_of_week_string() }

    #[inline(always)]
    pub unsafe fn year_string(self) -> TaggedInternalizedString { self.unchecked_year_string() }

    #[inline(always)]
    pub unsafe fn years_display_string(self) -> TaggedInternalizedString { self.unchecked_years_display_string() }

    #[inline(always)]
    pub unsafe fn years_string(self) -> TaggedInternalizedString { self.unchecked_years_string() }

    #[inline(always)]
    pub unsafe fn z_string_2(self) -> TaggedInternalizedString { self.unchecked_z_string_2() }

    #[inline(always)]
    pub unsafe fn zero_string(self) -> TaggedInternalizedString { self.unchecked_zero_string() }

    #[inline(always)]
    pub unsafe fn boolean_value(self, value: bool) -> TaggedBoolean {
        if value {
            TaggedBoolean::new::<True>(self.true_value())
        } else {
            TaggedBoolean::new::<False>(self.false_value())
        }
    }

    #[inline(always)]
    pub unsafe fn single_character_string(self, code: i32) -> TaggedStringReadOnly {
        unchecked_cast::<TaggedStringReadOnly>(self.object_at(RootsTable::single_character_string_index(code)))
    }

    #[inline(always)]
    pub unsafe fn first_name_for_protector(self) -> usize { self.address_at(RootIndex::FirstNameForProtector) }

    #[inline(always)]
    pub unsafe fn last_name_for_protector(self) -> usize { self.address_at(RootIndex::LastNameForProtector) }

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
        V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(crate::static_roots::AddressOf(root_index))
    }
}

const _: () = assert!(RootIndex::UndefinedValue as i32 == Internals::UNDEFINED_VALUE_ROOT_INDEX);

const _: () = assert!(RootIndex::TheHoleValue as i32 == Internals::THE_HOLE_VALUE_ROOT_INDEX);

const _: () = assert!(RootIndex::NullValue as i32 == Internals::NULL_VALUE_ROOT_INDEX);

const _: () = assert!(RootIndex::TrueValue as i32 == Internals::TRUE_VALUE_ROOT_INDEX);

const _: () = assert!(RootIndex::FalseValue as i32 == Internals::FALSE_VALUE_ROOT_INDEX);

const _: () = assert!(RootIndex::kempty_string as i32 == Internals::EMPTY_STRING_ROOT_INDEX);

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
        let mut pos = RootIndex::FirstHeapNumberRoot;
        while pos as u16 <= RootIndex::LastHeapNumberRoot as u16 {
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
        ((**(visitor as *const *const RootVisitorVtable)).visit_root_pointers)(
            visitor,
            Root::ReadOnlyRootList as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_ptr_ptr((*this).read_only_roots)),
            rt::same_bytes(FullObjectSlot::with_ptr_ptr((*this).read_only_roots.add(Self::ENTRIES_COUNT))),
        );
        ((**(visitor as *const *const RootVisitorVtable)).synchronize)(visitor, SyncTag::ReadOnlyRootList as u32);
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
        let mut pos = RootIndex::FirstReadOnlyRoot;
        while pos as u16 <= RootIndex::LastReadOnlyRoot as u16 {
            let ptr = V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(crate::static_roots::AddressOf(pos));
            *(*this).read_only_roots.add(pos as usize) = ptr;
            inc(&raw mut pos);
        }
    }
}
