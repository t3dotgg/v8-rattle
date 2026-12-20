// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_internal::{Internals, kHeapObjectTag, kNullAddress, kSmiTagSize, kWeakHeapObjectTag};
use crate::src::common::globals::{HeapObjectReferenceType, heap_object_reference_type};
use crate::src::debug::debug_wasm_objects::WasmValueObject;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::{AliasedArgumentsEntry, JSArgumentsObject, SloppyArgumentsElements};
use crate::src::objects::bigint::{BigInt, BigIntBase, MutableBigInt};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper, GcSafeCode};
use crate::src::objects::compilation_cache_table::CompilationCacheTable;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext, ScriptContextTable};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, CoverageInfo, DebugInfo, DebugScriptScopeInfo, ErrorStackData, StackFrameInfo,
    StackTraceInfo,
};
use crate::src::objects::deoptimization_data::{
    DeoptimizationData, DeoptimizationFrameTranslation, DeoptimizationLiteralArray,
};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    Dictionary_0d07, Dictionary_GlobalDictionary_84a6, Dictionary_NameDictionary_67b6,
    Dictionary_NumberDictionary_34b2, Dictionary_ffec, GlobalDictionary, NameDictionary, NumberDictionary,
    SimpleNameDictionary, SimpleNumberDictionary,
};
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, FixedArrayExact, ProtectedFixedArray, ProtectedWeakFixedArray,
    TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object, TrustedFixedArray,
    TrustedWeakFixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedDoubleArray, FixedInt32Array, FixedUInt16Array, FixedUInt32Array, TrustedByteArray,
    TrustedFixedAddressArray,
};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{
    EphemeronHashTable, NameToIndexHashTable, ObjectHashSet, ObjectHashTable, ObjectTwoHashTable, RegisteredSymbolTable,
};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, Hole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::{JSArray, JSArrayIterator, TemplateLiteralObject};
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSDataView, JSDataViewOrRabGsabDataView, JSDetachedTypedArray, JSRabGsabDataView,
    JSTypedArray, Uint8JSTypedArray,
};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_collection::{
    JSCollection, JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakCollection, JSWeakMap, JSWeakSet,
};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_display_names::JSDisplayNames;
use crate::src::objects::js_disposable_stack::{JSAsyncDisposableStack, JSDisposableStackBase, JSSyncDisposableStack};
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSFunctionWithPrototype,
    JSFunctionWithoutPrototype, JSWrappedFunction,
};
use crate::src::objects::js_generator::{
    AsyncGeneratorRequest, JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject,
};
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_iterator_helpers::{
    JSIteratorConcatHelper, JSIteratorDropHelper, JSIteratorFilterHelper, JSIteratorFlatMapHelper, JSIteratorHelper,
    JSIteratorHelperSimple, JSIteratorMapHelper, JSIteratorTakeHelper, JSIteratorZipHelper, JSIteratorZipKeyedHelper,
};
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{
    JSAPIObjectWithEmbedderSlots, JSAsyncFromSyncIterator, JSCustomElementsObject, JSDate, JSExternalObject,
    JSGlobalObject, JSGlobalProxy, JSIteratorResult, JSMessageObject, JSObject, JSObjectWithEmbedderSlots,
    JSPrimitiveWrapper, JSReceiver, JSSpecialObject, JSStringIterator, JSUint8ArraySetFromResult,
    JSValidIteratorWrapper,
};
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpResultIndices, RegExpData, RegExpDataWrapper,
};
use crate::src::objects::js_regexp_string_iterator::JSRegExpStringIterator;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segment_iterator::{JSSegmentDataObject, JSSegmentDataObjectWithIsWordLike, JSSegmentIterator};
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::js_temporal_objects::{
    JSTemporalDuration, JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay,
    JSTemporalPlainTime, JSTemporalPlainYearMonth, JSTemporalZonedDateTime,
};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, WeakCell};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ClassBoilerplate, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
    RegExpBoilerplateDescription,
};
use crate::src::objects::managed::{
    CppGCManagedBase, CppGCManaged_BackingStore, CppGCManaged_CodeCacheForTesting, CppGCManaged_DisplayNamesInternal,
    CppGCManaged_Duration, CppGCManaged_IcuBreakIteratorWithText, CppGCManaged_Instant, CppGCManaged_NativeModule,
    CppGCManaged_PlainDate, CppGCManaged_PlainDateTime, CppGCManaged_PlainMonthDay, CppGCManaged_PlainTime,
    CppGCManaged_PlainYearMonth, CppGCManaged_PluralRulesInternal, CppGCManaged_WasmStreaming,
    CppGCManaged_ZonedDateTime, Managed_BreakIterator, Managed_Collator, Managed_DateIntervalFormat,
    Managed_FutexManagedObjectWaitList, Managed_ListFormatter, Managed_Locale, Managed_LocalizedNumberFormatter,
    Managed_RelativeDateTimeFormatter, Managed_SimpleDateFormat, TrustedManaged_BackingStore,
    TrustedManaged_NativeModule, TrustedManaged_WasmDispatchTableData,
};
use crate::src::objects::map::{ExtendedMap, Map, NormalizedMapCache};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{AsyncResumeTask, CallableTask, CallbackTask, Microtask};
use crate::src::objects::module::{
    JSDeferredModuleNamespace, JSModuleNamespace, Module, Module_InState_Module_0, Module_InState_Module_1,
    Module_InState_Module_1_2, Module_InState_Module_3, Module_InState_Module_5, Module_InState_Module_6,
    Module_InState_Module_7, Module_InState_SourceTextModule_1, Module_InState_SourceTextModule_1_2,
    Module_InState_SourceTextModule_1_2_3_5_6_7, Module_InState_SourceTextModule_2,
    Module_InState_SourceTextModule_2_3_4_5_6_7, Module_InState_SourceTextModule_3,
    Module_InState_SourceTextModule_3_6, Module_InState_SourceTextModule_4, Module_InState_SourceTextModule_4_5,
    Module_InState_SourceTextModule_5, Module_InState_SourceTextModule_5_6, Module_InState_SourceTextModule_6,
    Module_InState_SourceTextModule_7, Module_InState_SyntheticModule_1, Module_InState_SyntheticModule_1_2_3_5_6_7,
    Module_InState_SyntheticModule_3, Module_InState_SyntheticModule_4, Module_InState_SyntheticModule_6,
    ScriptOrModule,
};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::oddball::{Boolean, False, Null, Oddball, True, Undefined};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, OrderedNameDictionary, SmallOrderedHashMap, SmallOrderedHashSet,
    SmallOrderedHashTableImpl_SmallOrderedHashMap, SmallOrderedHashTableImpl_SmallOrderedHashSet,
    SmallOrderedHashTableImpl_SmallOrderedNameDictionary, SmallOrderedNameDictionary,
};
use crate::src::objects::pod_array::{
    PodArray_State, PodArray_pair_i32_i32, TrustedPodArray_InliningPosition, TrustedPodArray_WireBytesRef,
};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::promise::{
    PromiseCapability, PromiseFulfillReactionJobTask, PromiseReaction, PromiseReactionJobTask,
    PromiseRejectReactionJobTask, PromiseResolveThenableJobTask,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    InterpreterData, OnHeapBasicBlockProfilerData, PreparseData, SharedFunctionInfo, SharedFunctionInfoWrapper,
    UncompiledData, UncompiledDataWithPreparseData, UncompiledDataWithPreparseDataAndJob,
    UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::sort_state::SortState;
use crate::src::objects::source_text_module::{
    ModuleRequest, SourceTextModule, SourceTextModuleInfo, SourceTextModuleInfoEntry,
};
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalString, ExternalTwoByteString, InternalizedString, SeqOneByteString,
    SeqString, SeqTwoByteString, SlicedString, String_, ThinString,
};
use crate::src::objects::string_set::StringSet;
use crate::src::objects::struct_::{AccessorPair, ClassPositions, ForInEnumeratorHolder, Struct, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged_impl::{TaggedImpl_0_usize, TaggedImpl_1_usize};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::{
    DictionaryTemplateInfo, FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo, TemplateInfo,
    TemplateInfoWithProperties,
};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::turbofan_types::{
    TurbofanBitsetType, TurbofanHeapConstantType, TurbofanOtherNumberConstantType, TurbofanRangeType, TurbofanType,
    TurbofanUnionType,
};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftFloat64SetType, TurboshaftFloat64Type, TurboshaftType,
    TurboshaftWord32RangeType, TurboshaftWord32SetType, TurboshaftWord32Type, TurboshaftWord64RangeType,
    TurboshaftWord64SetType, TurboshaftWord64Type,
};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCapiFunction, WasmCapiFunctionData, WasmContinuationObject, WasmCustomMap, WasmCustomMapWrapper,
    WasmDispatchTable, WasmDispatchTableForImports, WasmExceptionPackage, WasmExceptionTag, WasmExportedFunction,
    WasmExportedFunctionData, WasmExternalFunction, WasmFastApiCallData, WasmFuncRef, WasmFunctionData,
    WasmGlobalObject, WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmModuleObject,
    WasmNull, WasmObject, WasmResumeData, WasmStackObject, WasmStringViewIter, WasmStruct, WasmSuspenderObject,
    WasmSuspendingObject, WasmTableObject, WasmTagObject, WasmTrustedInstanceData, WasmTypeInfo,
};

// Specialization for Object, where it's unknown whether this is a Smi or a
// HeapObject.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Object {
    pub base: TaggedImpl_1_usize,
}

impl Tagged_Object {
    #[inline(always)]
    pub unsafe fn new_usize(o: usize) -> Self { Self { base: TaggedImpl_1_usize::new_usize(o) } }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_1_usize::new_usize(kNullAddress) } }

    #[inline(always)]
    pub unsafe fn new_HeapObject_ptr(ptr: *const HeapObject) -> Self {
        Self::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize))
    }

    #[inline(always)]
    pub unsafe fn new_TaggedImpl_1_usize(other: TaggedImpl_1_usize) -> Self {
        Self { base: TaggedImpl_1_usize::new_usize(other.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: TaggedImpl_1_usize) -> *mut Self {
        *this = Self::new_TaggedImpl_1_usize(other);
        this
    }
}

// Specialization for Smi disallowing any implicit creation or access via ->,
// but offering instead a cast from Object and an int32_t value() method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Smi {
    pub base: TaggedImpl_1_usize,
}

impl Tagged_Smi {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_1_usize::new() } }

    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: TaggedImpl_1_usize::new_usize(ptr) } }

    #[inline(always)]
    pub unsafe fn value(self) -> i32 { Internals::SmiValue(self.base.ptr()) }
}

// Specialization for TaggedIndex disallowing any implicit creation or access
// via ->, but offering instead a cast from Object and an intptr_t value()
// method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TaggedIndex {
    pub base: TaggedImpl_1_usize,
}

impl Tagged_TaggedIndex {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_1_usize::new_usize(ptr) } }

    #[inline(always)]
    pub unsafe fn value(self) -> isize {
        // Truncate and shift down (requires >> to be sign extending).
        (self.base.ptr() as isize).wrapping_shr(kSmiTagSize as u32)
    }
}

// Specialization for HeapObject, to group together functions shared between all
// HeapObjects
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_HeapObject {
    pub base: TaggedImpl_1_usize,
}

impl Tagged_HeapObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_1_usize::new() } }

    #[inline(always)]
    pub unsafe fn new_HeapObject_ptr(ptr: *const HeapObject) -> Self {
        Self::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize))
    }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.base.ptr() as u32 == kNullAddress as u32 }

    #[inline(always)]
    pub unsafe fn IsHeapObject(self) -> bool { !self.is_null() }

    #[inline]
    pub unsafe fn address(self) -> usize { self.base.ptr().wrapping_sub(kHeapObjectTag as usize) }

    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: TaggedImpl_1_usize::new_usize(ptr) } }
}

// Specialization for Weak<HeapObject>, to group together functions shared
// between all HeapObjects
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_HeapObject {
    pub base: TaggedImpl_0_usize,
}

impl Tagged_Weak_HeapObject {
    #[inline(always)]
    pub unsafe fn IsSmi(self) -> bool { false }

    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

// Generic Tagged<T> for Unions. This doesn't allow direct access to the object,
// aside from casting.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_ArrayList_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_531d {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_ByteArray_FixedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_a326 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_5761 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Cell_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Tagged_f805_8f805 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Code_BytecodeArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_CoverageInfo_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_DependentCode_Map {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_DescriptorArray_WasmStruct {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_e1bc {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_ExceptionHole_String_ {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_bf90 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_803d {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_e64c {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_FunctionTemplateInfo_Null {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_24bc {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_17a2 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_e6f4 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_HeapObjectReference {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_JSArrayBuffer_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_2e84 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSCallable {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_142c {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_JSFunction_Smi {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_JSFunction_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_0862 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ea67 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_JSObject_JSProxy {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_JSObject_TheHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSObjectOrUndefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_2564 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_JSPromise_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_2a73 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_5e7b {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_JSReceiver_Null_Hole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSPrototype {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_JSReceiver_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_6463 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_211f {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Map_PropertyCell {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Name_Smi {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Name_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Null_Weak_Map {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Object_Hole {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_faf3 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_487e {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_ScopeInfo_TheHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_ScopeInfo_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_0e25 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_SharedFunctionInfo_Script {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_99d4 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_AllocationSite {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_ByteArray {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_BytecodeArray {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ac1b {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_Cell {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_Code {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_CppGCManagedBase {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_4e56 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_FixedArray_Undefined {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_FixedArray {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_Foreign_Undefined {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_Foreign {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_2663 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Tagged_f805_ef805 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_a5ac {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_f2bd {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_d16a {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_7275 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_accb {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_1e08 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_5b87 {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSAny {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_8d97 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Number {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_MaybeObject {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_Hole {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_a613 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_a697 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_JSFunction {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_JSObject {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_LoadHandler {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_9f24 {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_5473 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_PromiseReaction {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_b0e7 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_SharedFunctionInfo {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_d2ec {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_String__ScopeInfo {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_String_ {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_1f9b {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_TrustedByteArray {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_TrustedFixedArray {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_8d14 {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_TrustedObject {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_UncompiledData {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_6ebe {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_Undefined {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_WasmCapiFunctionData {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_1cd4 {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_WasmFunctionData {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_WeakArrayList {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_SourceTextModule_TheHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_StackTraceInfo_TheHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_String__Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_3308 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_af7b {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_TheHole_JSObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_TheHole_StringSet {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_TheHole_WeakFixedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_a6bc {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_e5ba {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Undefined_AccessCheckInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_69f1 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Undefined_FixedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Undefined_FixedDoubleArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_cc7d {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Undefined_InterceptorInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Undefined_JSFunction {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_a4a9 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Undefined_JSReceiver {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_afe1 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Undefined_WeakCell {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_WasmCustomMapWrapper_Null {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_8a87 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_WeakArrayList_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_WeakCell_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_efc8 {
    pub base: Tagged_HeapObject,
}

impl Tagged_Union_ByteArray_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_a326 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_Union_Code_BytecodeArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_e1bc {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSPrototype {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSAny {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_Object::new() } }
}

impl Tagged_MaybeObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_0_usize::new() } }
}

impl Tagged_Union_Smi_String_ {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_Object::new() } }
}

impl Tagged_Union_ByteArray_FixedArray {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn op_assign_ByteArray(this: *mut Self, other: Tagged_ByteArray) -> *mut Self {
        *this = Self::new_ByteArray(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_FixedArray(this: *mut Self, other: Tagged_FixedArray) -> *mut Self {
        *this = Self::new_FixedArray(other);
        this
    }
}

impl Tagged_a326 {
    #[inline(always)]
    pub unsafe fn op_assign_6808(this: *mut Self, other: Tagged_5761) -> *mut Self {
        *this = Self::new_5078(other);
        this
    }
}

impl Tagged_JSPrototype {
    #[inline(always)]
    pub unsafe fn op_assign_JSReceiver(this: *mut Self, other: Tagged_JSReceiver) -> *mut Self {
        *this = Self::new_JSReceiver(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_ReadOnly_Null(this: *mut Self, other: Tagged_ReadOnly_Null) -> *mut Self {
        *this = Self::new_ReadOnly_Null(other);
        this
    }
}

impl Tagged_MaybeObject {
    #[inline(always)]
    pub unsafe fn op_assign_BytecodeWrapper(this: *mut Self, other: Tagged_BytecodeWrapper) -> *mut Self {
        *this = Self::new_BytecodeWrapper(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_Object(this: *mut Self, other: Tagged_Object) -> *mut Self {
        *this = Self::new_Object(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_RegExpDataWrapper(this: *mut Self, other: Tagged_RegExpDataWrapper) -> *mut Self {
        *this = Self::new_RegExpDataWrapper(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_Smi(this: *mut Self, other: Tagged_Smi) -> *mut Self {
        *this = Self::new_Smi(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_Weak_HeapObject(this: *mut Self, other: Tagged_Weak_HeapObject) -> *mut Self {
        *this = Self::new_Weak_HeapObject(other);
        this
    }
}

impl Tagged_Union_Smi_TrustedObject {
    #[inline(always)]
    pub unsafe fn op_assign_232c(this: *mut Self, other: Tagged_5761) -> *mut Self {
        *this = Self::new_5ed1(other);
        this
    }
}

impl Tagged_Union_Undefined_WeakCell {
    #[inline(always)]
    pub unsafe fn op_assign_WeakCell(this: *mut Self, other: Tagged_WeakCell) -> *mut Self {
        *this = Self::new_WeakCell(other);
        this
    }
}

impl Tagged_Union_ArrayList_Undefined {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_ArrayList(other: Tagged_ArrayList) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_Union_ByteArray_FixedArray {
    #[inline(always)]
    pub unsafe fn new_ByteArray(other: Tagged_ByteArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_a326 {
    #[inline(always)]
    pub unsafe fn new_5078(other: Tagged_5761) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_5761 {
    #[inline(always)]
    pub unsafe fn new_InterpreterData(other: Tagged_InterpreterData) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Cell_Undefined {
    #[inline(always)]
    pub unsafe fn new_Cell(other: Tagged_Cell) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_Union_CoverageInfo_Undefined {
    #[inline(always)]
    pub unsafe fn new_CoverageInfo(other: Tagged_CoverageInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_DependentCode_Map {
    #[inline(always)]
    pub unsafe fn new_DependentCode(other: Tagged_DependentCode) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Map(other: Tagged_Map) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_DescriptorArray_WasmStruct {
    #[inline(always)]
    pub unsafe fn new_DescriptorArray(other: Tagged_DescriptorArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmStruct(other: Tagged_WasmStruct) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_e1bc {
    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_ExceptionHole(other: Tagged_ReadOnly_ExceptionHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Null(other: Tagged_ReadOnly_Null) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_Union_ExceptionHole_String_ {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_ExceptionHole(other: Tagged_ReadOnly_ExceptionHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_InternalizedString(other: Tagged_ReadOnly_InternalizedString) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_SeqOneByteString(other: Tagged_SeqOneByteString) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_SeqTwoByteString(other: Tagged_SeqTwoByteString) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_String_(other: Tagged_String_) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_bf90 {
    #[inline(always)]
    pub unsafe fn new_BreakPoint(other: Tagged_BreakPoint) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_803d {
    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_NumberDictionary(other: Tagged_NumberDictionary) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_e64c {
    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfo(other: Tagged_SharedFunctionInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_24bc {
    #[inline(always)]
    pub unsafe fn new_FunctionTemplateInfo(other: Tagged_FunctionTemplateInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_17a2 {
    #[inline(always)]
    pub unsafe fn new_FunctionTemplateRareData(other: Tagged_FunctionTemplateRareData) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_HeapObjectReference {
    #[inline(always)]
    pub unsafe fn new_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }
}

impl Tagged_Union_JSArrayBuffer_Undefined {
    #[inline(always)]
    pub unsafe fn new_JSArrayBuffer(other: Tagged_JSArrayBuffer) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_2e84 {
    #[inline(always)]
    pub unsafe fn new_395d(other: Tagged_a4a9) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_142c {
    #[inline(always)]
    pub unsafe fn new_JSFinalizationRegistry(other: Tagged_JSFinalizationRegistry) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_Union_JSFunction_Smi {
    #[inline(always)]
    pub unsafe fn new_Union_Smi_JSFunction(other: Tagged_Union_Smi_JSFunction) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_JSFunction_Undefined {
    #[inline(always)]
    pub unsafe fn new_JSFunction(other: Tagged_JSFunction) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_0862 {
    #[inline(always)]
    pub unsafe fn new_JSModuleNamespace(other: Tagged_JSModuleNamespace) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_ea67 {
    #[inline(always)]
    pub unsafe fn new_CppGCManagedBase(other: Tagged_CppGCManagedBase) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_CppHeapExternalObject(other: Tagged_CppHeapExternalObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ExternalString(other: Tagged_ExternalString) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSObject(other: Tagged_JSObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_NativeContext(other: Tagged_NativeContext) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_JSObject_TheHole {
    #[inline(always)]
    pub unsafe fn new_Union_TheHole_JSObject(other: Tagged_Union_TheHole_JSObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_JSObjectOrUndefined {
    #[inline(always)]
    pub unsafe fn new_JSObject(other: Tagged_JSObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_JSPromise_Undefined {
    #[inline(always)]
    pub unsafe fn new_JSPromise(other: Tagged_JSPromise) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_5e7b {
    #[inline(always)]
    pub unsafe fn new_JSObject(other: Tagged_JSObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSReceiver(other: Tagged_JSReceiver) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Map(other: Tagged_Map) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Tuple2(other: Tagged_Tuple2) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_JSPrototype {
    #[inline(always)]
    pub unsafe fn new_JSObject(other: Tagged_JSObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSReceiver(other: Tagged_JSReceiver) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Null(other: Tagged_ReadOnly_Null) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_Union_JSReceiver_Undefined {
    #[inline(always)]
    pub unsafe fn new_JSPromise(other: Tagged_JSPromise) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Union_Undefined_JSReceiver(other: Tagged_Union_Undefined_JSReceiver) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Name_Undefined {
    #[inline(always)]
    pub unsafe fn new_Name(other: Tagged_Name) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Null_Weak_Map {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Null(other: Tagged_ReadOnly_Null) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_Union_Object_Hole {
    #[inline(always)]
    pub unsafe fn new_Object(other: Tagged_Object) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_UninitializedHole(other: Tagged_UninitializedHole) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_faf3 {
    #[inline(always)]
    pub unsafe fn new_PrototypeSharedClosureInfo(other: Tagged_PrototypeSharedClosureInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_487e {
    #[inline(always)]
    pub unsafe fn new_FeedbackMetadata(other: Tagged_FeedbackMetadata) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ScopeInfo(other: Tagged_ScopeInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Union_ScopeInfo_TheHole(other: Tagged_Union_ScopeInfo_TheHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_ScopeInfo_TheHole {
    #[inline(always)]
    pub unsafe fn new_ScopeInfo(other: Tagged_ScopeInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_ScopeInfo_Undefined {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_0e25 {
    #[inline(always)]
    pub unsafe fn new_JSFunction(other: Tagged_JSFunction) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSGeneratorObject(other: Tagged_JSGeneratorObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfo(other: Tagged_SharedFunctionInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_SharedFunctionInfo_Script {
    #[inline(always)]
    pub unsafe fn new_Script(other: Tagged_Script) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_99d4 {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfo(other: Tagged_SharedFunctionInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_AllocationSite {
    #[inline(always)]
    pub unsafe fn new_AllocationSite(other: Tagged_AllocationSite) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_Union_Smi_ByteArray {
    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_Union_Smi_BytecodeArray {
    #[inline(always)]
    pub unsafe fn new_BytecodeArray(other: Tagged_BytecodeArray) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_ac1b {
    #[inline(always)]
    pub unsafe fn new_Cell(other: Tagged_Cell) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_Cell {
    #[inline(always)]
    pub unsafe fn new_Cell(other: Tagged_Cell) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Cell(other: Tagged_ReadOnly_Cell) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_Union_Smi_Code {
    #[inline(always)]
    pub unsafe fn new_Code(other: Tagged_Code) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_Union_Smi_CppGCManagedBase {
    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_4e56 {
    #[inline(always)]
    pub unsafe fn new_6c76(other: internal_Tagged_f805_ef805) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSAny(other: Tagged_JSAny) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_FixedArray_Undefined {
    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_Union_Smi_FixedArray {
    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_Union_Smi_Foreign_Undefined {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Union_Smi_Foreign(other: Tagged_Union_Smi_Foreign) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_2663 {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_668d(other: Tagged_f2bd) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_a5ac {
    #[inline(always)]
    pub unsafe fn new_FixedArrayBase(other: Tagged_FixedArrayBase) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_String_(other: Tagged_String_) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSAny(other: Tagged_JSAny) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_accb {
    #[inline(always)]
    pub unsafe fn new_JSAny(other: Tagged_JSAny) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_1e08 {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSAny(other: Tagged_JSAny) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_JSAny {
    #[inline(always)]
    pub unsafe fn new_BigInt(other: Tagged_BigInt) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSFunction(other: Tagged_JSFunction) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSObject(other: Tagged_JSObject) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_False(other: Tagged_ReadOnly_False) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_InternalizedString(other: Tagged_ReadOnly_InternalizedString) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_True(other: Tagged_ReadOnly_True) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_String_(other: Tagged_String_) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSPrototype(other: Tagged_JSPrototype) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Number(other: Tagged_Number) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_8d97 {
    #[inline(always)]
    pub unsafe fn new_98bb(other: Tagged_6ebe) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Number {
    #[inline(always)]
    pub unsafe fn new_HeapNumber(other: Tagged_HeapNumber) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_MaybeObject {
    #[inline(always)]
    pub unsafe fn new_AllocationSite(other: Tagged_AllocationSite) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_BytecodeWrapper(other: Tagged_BytecodeWrapper) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FieldType(other: Tagged_FieldType) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_HeapObject(other: Tagged_HeapObject) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_InterceptorInfo(other: Tagged_InterceptorInfo) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Name(other: Tagged_Name) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Object(other: Tagged_Object) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Null(other: Tagged_ReadOnly_Null) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_RegExpBoilerplateDescription(other: Tagged_RegExpBoilerplateDescription) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_RegExpDataWrapper(other: Tagged_RegExpDataWrapper) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_SimpleNameDictionary(other: Tagged_SimpleNameDictionary) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_String_(other: Tagged_String_) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Symbol(other: Tagged_Symbol) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_TheHole(other: Tagged_TheHole) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_HeapObjectReference(other: Tagged_HeapObjectReference) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_0de9(other: Tagged_ac1b) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Union_Smi_Code(other: Tagged_Union_Smi_Code) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_989b(other: Tagged_5b87) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_d23e(other: Tagged_9f24) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_CodeWrapper(other: Tagged_Weak_CodeWrapper) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_HeapObject(other: Tagged_Weak_HeapObject) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_JSArrayBufferView(other: Tagged_Weak_JSArrayBufferView) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_JSFunction(other: Tagged_Weak_JSFunction) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_JSGeneratorObject(other: Tagged_Weak_JSGeneratorObject) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_Map(other: Tagged_Weak_Map) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_NativeContext(other: Tagged_Weak_NativeContext) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_Null(other: Tagged_Weak_Null) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_PropertyCell(other: Tagged_Weak_PropertyCell) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_ScopeInfo(other: Tagged_Weak_ScopeInfo) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_SharedFunctionInfo(other: Tagged_Weak_SharedFunctionInfo) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_WasmMemoryObject(other: Tagged_Weak_WasmMemoryObject) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WeakFixedArray(other: Tagged_WeakFixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WeakHomomorphicFixedArray(other: Tagged_WeakHomomorphicFixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_Hole {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_TheHole(other: Tagged_TheHole) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_a613 {
    #[inline(always)]
    pub unsafe fn new_InterceptorInfo(other: Tagged_InterceptorInfo) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_a697 {
    #[inline(always)]
    pub unsafe fn new_InternalizedString(other: Tagged_InternalizedString) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_JSObject {
    #[inline(always)]
    pub unsafe fn new_JSObject(other: Tagged_JSObject) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_Union_Smi_LoadHandler {
    #[inline(always)]
    pub unsafe fn new_LoadHandler(other: Tagged_LoadHandler) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_9f24 {
    #[inline(always)]
    pub unsafe fn new_Map(other: Tagged_Map) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_1170(other: Tagged_b0e7) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_74c7(other: Tagged_a6bc) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }
}

impl Tagged_5473 {
    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_JSAny(other: Tagged_JSAny) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_PromiseReaction {
    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_b0e7 {
    #[inline(always)]
    pub unsafe fn new_PrototypeInfo(other: Tagged_PrototypeInfo) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_PrototypeSharedClosureInfo(other: Tagged_PrototypeSharedClosureInfo) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_d2ec {
    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfoWrapper(other: Tagged_SharedFunctionInfoWrapper) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_Union_Smi_String__ScopeInfo {
    #[inline(always)]
    pub unsafe fn new_ScopeInfo(other: Tagged_ScopeInfo) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_String_(other: Tagged_String_) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_String_ {
    #[inline(always)]
    pub unsafe fn new_String_(other: Tagged_String_) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_1f9b {
    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FixedArrayBase(other: Tagged_FixedArrayBase) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_GlobalDictionary(other: Tagged_GlobalDictionary) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_NameDictionary(other: Tagged_NameDictionary) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_NameDictionary(other: Tagged_ReadOnly_NameDictionary) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_5fe9(other: Tagged_3308) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_TrustedByteArray(other: Tagged_TrustedByteArray) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_8d14 {
    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_Weak_Code(other: Tagged_Weak_Code) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_WasmTrustedInstanceData(other: Tagged_Weak_WasmTrustedInstanceData) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_TrustedObject {
    #[inline(always)]
    pub unsafe fn new_DeoptimizationFrameTranslation(other: Tagged_DeoptimizationFrameTranslation) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_DeoptimizationLiteralArray(other: Tagged_DeoptimizationLiteralArray) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ProtectedFixedArray(other: Tagged_ProtectedFixedArray) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_TrustedManaged_BackingStore(other: Tagged_TrustedManaged_BackingStore) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_TrustedObject(other: Tagged_TrustedObject) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_TrustedPodArray_InliningPosition(other: Tagged_TrustedPodArray_InliningPosition) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_5ed1(other: Tagged_5761) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_4e29(other: Tagged_d2ec) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmDispatchTable(other: Tagged_WasmDispatchTable) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_Undefined {
    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }
}

impl Tagged_Union_Smi_WeakArrayList {
    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: Tagged_Object::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_WeakArrayList(other: Tagged_WeakArrayList) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_SourceTextModule_TheHole {
    #[inline(always)]
    pub unsafe fn new_InState_SourceTextModule_4(other: Tagged_InState_SourceTextModule_4) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_Union_StackTraceInfo_TheHole {
    #[inline(always)]
    pub unsafe fn new_StackTraceInfo(other: Tagged_StackTraceInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_TheHole(other: Tagged_TheHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_String__Undefined {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_String_(other: Tagged_String_) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_3308 {
    #[inline(always)]
    pub unsafe fn new_NameDictionary(other: Tagged_NameDictionary) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_PropertyArray(other: Tagged_PropertyArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_af7b {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_TheHole_JSObject {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Union_JSObject_TheHole(other: Tagged_Union_JSObject_TheHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_TheHole_StringSet {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_StringSet(other: Tagged_StringSet) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_TheHole(other: Tagged_TheHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_TheHole_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WeakFixedArray(other: Tagged_WeakFixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_a6bc {
    #[inline(always)]
    pub unsafe fn new_TransitionArray(other: Tagged_TransitionArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_Map(other: Tagged_Weak_Map) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Undefined_AccessCheckInfo {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_69f1 {
    #[inline(always)]
    pub unsafe fn new_ClosureFeedbackCellArray(other: Tagged_ClosureFeedbackCellArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FeedbackVector(other: Tagged_FeedbackVector) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_Union_Undefined_FixedDoubleArray {
    #[inline(always)]
    pub unsafe fn new_FixedDoubleArray(other: Tagged_FixedDoubleArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_cc7d {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Undefined_InterceptorInfo {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Undefined_JSFunction {
    #[inline(always)]
    pub unsafe fn new_JSFunction(other: Tagged_JSFunction) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_afe1 {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Undefined_WeakCell {
    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Union_WeakCell_Undefined(other: Tagged_Union_WeakCell_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WeakCell(other: Tagged_WeakCell) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_WasmCustomMapWrapper_Null {
    #[inline(always)]
    pub unsafe fn new_Null(other: Tagged_Null) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmCustomMapWrapper(other: Tagged_WasmCustomMapWrapper) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_WeakArrayList_Undefined {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WeakArrayList(other: Tagged_WeakArrayList) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_WeakCell_Undefined {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Undefined(other: Tagged_Undefined) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Union_Undefined_WeakCell(other: Tagged_Union_Undefined_WeakCell) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WeakCell(other: Tagged_WeakCell) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_efc8 {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_WeakFixedArray(other: Tagged_ReadOnly_WeakFixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WeakArrayList(other: Tagged_WeakArrayList) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_WeakFixedArray(other: Tagged_WeakFixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_HeapObjectReference {
    #[inline(always)]
    pub unsafe fn new_HeapObject(other: Tagged_HeapObject, type_: HeapObjectReferenceType) -> Self {
        Self {
            base: TaggedImpl_0_usize::new_usize(if type_ == heap_object_reference_type::WEAK {
                MakeWeak_HeapObject(other).base.ptr()
            } else {
                MakeStrong_HeapObject(other).base.ptr()
            }),
        }
    }
}

impl Tagged_MaybeObject {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_Union_ArrayList_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_531d {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_ByteArray_FixedArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_a326 {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_5761 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Cell_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl internal_Tagged_f805_8f805 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Code_BytecodeArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_CoverageInfo_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_DependentCode_Map {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_DescriptorArray_WasmStruct {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_bf90 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_803d {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_e64c {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_FunctionTemplateInfo_Null {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_24bc {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_17a2 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_e6f4 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_HeapObjectReference {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_Union_JSArrayBuffer_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSCallable {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_142c {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_JSFunction_Smi {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_JSFunction_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_0862 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ea67 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_JSObject_JSProxy {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_JSObject_TheHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSObjectOrUndefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_2564 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_JSPromise_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_2a73 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_5e7b {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_JSReceiver_Null_Hole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSPrototype {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_JSReceiver_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_6463 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_211f {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Map_PropertyCell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Name_Smi {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Name_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Object_Hole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_faf3 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_487e {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_ScopeInfo_TheHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_ScopeInfo_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_0e25 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_SharedFunctionInfo_Script {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_99d4 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Smi_AllocationSite {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_ByteArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_BytecodeArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_ac1b {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_Union_Smi_Cell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_Code {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_CppGCManagedBase {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_4e56 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_FixedArray_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_FixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_Foreign_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_Foreign {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl internal_Tagged_f805_ef805 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_f2bd {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_d16a {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_7275 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_accb {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_5b87 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_JSAny {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_8d97 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Number {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_Hole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_a613 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_a697 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_JSFunction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_JSObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_LoadHandler {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_9f24 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_5473 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_PromiseReaction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_b0e7 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_d2ec {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_String__ScopeInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_String_ {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_1f9b {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_TrustedFixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_8d14 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_Union_Smi_TrustedObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_UncompiledData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_6ebe {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_WasmCapiFunctionData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_1cd4 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_WasmFunctionData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_WeakArrayList {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_SourceTextModule_TheHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_StackTraceInfo_TheHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_String__Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_3308 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_af7b {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_TheHole_JSObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_TheHole_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_e5ba {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Undefined_AccessCheckInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_69f1 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Undefined_FixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Undefined_FixedDoubleArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_cc7d {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Undefined_InterceptorInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Undefined_JSFunction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_a4a9 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_Undefined_JSReceiver {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_afe1 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_WasmCustomMapWrapper_Null {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_8a87 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_WeakArrayList_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_WeakCell_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_efc8 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

// Generic Tagged<T> for any T that is a subclass of HeapObject. There are
// separate Tagged<T> specialaizations for T==Smi and T==Object, so we know that
// all other Tagged<T> are definitely pointers and not Smis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_AbstractCode {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_AccessCheckInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_AccessorInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_AccessorPair {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_AliasedArgumentsEntry {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_AllocationSite {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ArgumentsMarker {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ArrayBoilerplateDescription {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ArrayList {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_AsyncGeneratorRequest {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_AsyncResumeTask {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_AtomRegExpData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_BasicBlockCountersMarker {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_BigInt {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_BigIntBase {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Boolean {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_BreakPoint {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_BreakPointInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ByteArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_BytecodeArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_BytecodeWrapper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CallSiteInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CallableTask {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CallbackTask {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Cell {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ClassBoilerplate {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ClassPositions {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ClosureFeedbackCellArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Code {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CodeWrapper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CompilationCacheTable {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ConsString {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Context {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ContextCell {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CoverageInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_Duration {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_Instant {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_PlainDate {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_PlainDateTime {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_PlainMonthDay {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_PlainTime {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_PlainYearMonth {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_ZonedDateTime {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_WasmStreaming {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_CodeCacheForTesting {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_BackingStore {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_d84f {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_99ae {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_PluralRulesInternal {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_NativeModule {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManagedBase {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppHeapExternalObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_DataHandler {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_DebugInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_DebugScriptScopeInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_DeoptimizationData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_DeoptimizationFrameTranslation {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_DeoptimizationLiteralArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_DependentCode {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_DescriptorArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_99a5 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ca7e {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_0ec5 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_19df {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_318a {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_DictionaryTemplateInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_DoubleStringCache {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_EmbedderDataArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_EnumCache {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_EphemeronHashTable {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ErrorStackData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ExceptionHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ExposedTrustedObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ExtendedMap {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ExternalOneByteString {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ExternalString {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ExternalTwoByteString {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_False {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FeedbackCell {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FeedbackMetadata {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FeedbackVector {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FieldType {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FixedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FixedArrayBase {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FixedArrayExact {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FixedDoubleArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FixedInt32Array {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FixedUInt32Array {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FixedUInt16Array {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ForInEnumeratorHolder {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Foreign {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FreeSpace {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FreshlyAllocatedBigInt {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FunctionTemplateInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_FunctionTemplateRareData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_GcSafeCode {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_GlobalDictionary {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_HashSeedWrapper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_HashTableHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_HeapNumber {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Hole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InstructionStream {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InterceptorInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InternalizedString {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InterpreterData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_IrRegExpData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSAPIObjectWithEmbedderSlots {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSArgumentsObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSArrayBuffer {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSArrayBufferView {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSArrayIterator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSAsyncDisposableStack {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSAsyncFromSyncIterator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSAsyncFunctionObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSAsyncGeneratorObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSBoundFunction {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSCollator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSCollection {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSCollectionIterator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSCustomElementsObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSDataView {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSDataViewOrRabGsabDataView {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSDate {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSDateTimeFormat {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSDeferredModuleNamespace {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSDetachedTypedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSDisplayNames {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSDisposableStackBase {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSDurationFormat {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSExternalObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSFinalizationRegistry {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSFunction {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_9a5c {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSFunctionWithPrototype {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSFunctionWithoutPrototype {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSGeneratorObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSGlobalObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSGlobalProxy {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSInterceptorMap {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorConcatHelper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorDropHelper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorFilterHelper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorFlatMapHelper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorHelper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorHelperSimple {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorMapHelper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorResult {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorTakeHelper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorZipHelper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSIteratorZipKeyedHelper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSListFormat {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSLocale {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSMap {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSMapIterator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSMessageObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSModuleNamespace {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSNumberFormat {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSObjectWithEmbedderSlots {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSPluralRules {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSPrimitiveWrapper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSPromise {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSProxy {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSRabGsabDataView {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSRawJson {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSReceiver {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSRegExp {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSRegExpResultIndices {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSRegExpStringIterator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSRelativeTimeFormat {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSSegmentDataObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_e0e9 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSSegmentIterator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSSegmenter {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSSegments {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSSet {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSSetIterator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSShadowRealm {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSSpecialObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSStringIterator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSSyncDisposableStack {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSTemporalDuration {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSTemporalInstant {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSTemporalPlainDate {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSTemporalPlainDateTime {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSTemporalPlainMonthDay {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSTemporalPlainTime {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSTemporalPlainYearMonth {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSTemporalZonedDateTime {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSTypedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSUint8ArraySetFromResult {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSV8BreakIterator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSValidIteratorWrapper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSWeakCollection {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSWeakMap {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSWeakRef {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSWeakSet {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSWrappedFunction {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_LoadHandler {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Managed_BreakIterator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Managed_Collator {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Managed_DateIntervalFormat {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Managed_ListFormatter {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Managed_Locale {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_2f4e {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Managed_SimpleDateFormat {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Managed_LocalizedNumberFormatter {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_9b98 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Map {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_MegaDomHandler {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Microtask {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_Module_6 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_Module_7 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_Module_5 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_Module_0 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_Module_3 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_Module_1_2 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_Module_1 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_6 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_7 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_4_5 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_4 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_5_6 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_5 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_3_6 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_3 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_419c {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_2 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_d7e1 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_1_2 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SourceTextModule_1 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SyntheticModule_6 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SyntheticModule_4 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SyntheticModule_3 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_b946 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_InState_SyntheticModule_1 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Module {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ModuleRequest {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_MutableBigInt {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Name {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_NameDictionary {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_NameToIndexHashTable {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_NativeContext {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_NormalizedMapCache {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Null {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_NumberDictionary {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ObjectBoilerplateDescription {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ObjectHashSet {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ObjectHashTable {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ObjectTemplateInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ObjectTwoHashTable {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Oddball {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_OnHeapBasicBlockProfilerData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_OptimizedOut {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_OrderedHashMap {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_OrderedHashSet {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_OrderedNameDictionary {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PodArray_pair_i32_i32 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PodArray_State {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PreparseData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PrimitiveHeapObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PromiseCapability {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PromiseFulfillReactionJobTask {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PromiseHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PromiseReaction {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PromiseReactionJobTask {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PromiseRejectReactionJobTask {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PromiseResolveThenableJobTask {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PropertyArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PropertyCell {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PropertyCellHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PropertyDescriptorObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ProtectedFixedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ProtectedWeakFixedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PrototypeInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_PrototypeSharedClosureInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_RegExpBoilerplateDescription {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_RegExpData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_RegExpDataWrapper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_RegExpMatchInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_RegisteredSymbolTable {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ScopeInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Script {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ScriptContextTable {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ScriptOrModule {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SelfReferenceMarker {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SeqOneByteString {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SeqString {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SeqTwoByteString {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SharedFunctionInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SharedFunctionInfoWrapper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SimpleNameDictionary {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SimpleNumberDictionary {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SlicedString {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SloppyArgumentsElements {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SmallOrderedHashMap {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SmallOrderedHashSet {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_d1dd {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_4012 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_69de {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SmallOrderedNameDictionary {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SmiStringCache {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SortState {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SourceTextModule {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SourceTextModuleInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SourceTextModuleInfoEntry {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_StackFrameInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_StackTraceInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_StaleRegister {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_StoreHandler {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_String_ {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_StringSet {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Struct {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SwissNameDictionary {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Symbol {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_SyntheticModule {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_137b {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_d38a {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TdzHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TemplateInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TemplateInfoWithProperties {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TemplateLiteralObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TemplateObjectDescription {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TerminationException {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TheHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ThinString {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TransitionArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_True {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedByteArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedFixedAddressArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedFixedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedFixedArrayBase {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedForeign {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedManaged_BackingStore {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_7ba8 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedManaged_NativeModule {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedPodArray_InliningPosition {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedPodArray_WireBytesRef {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedWeakFixedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Tuple2 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurbofanBitsetType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurbofanHeapConstantType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurbofanOtherNumberConstantType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurbofanRangeType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurbofanType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurbofanUnionType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurboshaftFloat64RangeType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurboshaftFloat64SetType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurboshaftFloat64Type {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurboshaftType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurboshaftWord32RangeType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurboshaftWord32SetType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurboshaftWord32Type {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurboshaftWord64RangeType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurboshaftWord64SetType {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TurboshaftWord64Type {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Uint8JSTypedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_UncompiledData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_UncompiledDataWithPreparseData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_466b {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_b477 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_c912 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Undefined {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_UninitializedHeapNumber {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_UninitializedHole {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmCapiFunction {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmCapiFunctionData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmContinuationObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmCustomMap {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmCustomMapWrapper {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmDispatchTable {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmDispatchTableForImports {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmExceptionPackage {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmExceptionTag {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmExportedFunction {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmExportedFunctionData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmExternalFunction {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmFastApiCallData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmFuncRef {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmFunctionData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmGlobalObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmImportData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmInstanceObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmInternalFunction {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmMemoryObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmModuleObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmNull {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmResumeData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmStackObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmStringViewIter {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmStruct {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmSuspenderObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmSuspendingObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmTableObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmTagObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmTrustedInstanceData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmTypeInfo {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WasmValueObject {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WeakArrayList {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WeakCell {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WeakFixedArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_WeakHomomorphicFixedArray {
    pub base: Tagged_HeapObject,
}

impl Tagged_AbstractCode {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_AccessCheckInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_AccessorPair {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_AllocationSite {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_BytecodeArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_Code {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_ConsString {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_Context {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_DataHandler {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_DebugInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_DeoptimizationData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_DeoptimizationLiteralArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_DescriptorArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_ExposedTrustedObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_ExternalString {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_FeedbackVector {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_FreeSpace {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_FunctionTemplateInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_GcSafeCode {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_HeapNumber {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_Hole {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_InternalizedString {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_InterpreterData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSFinalizationRegistry {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSFunction {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSGlobalObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSReceiver {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSTypedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_JSWeakRef {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_Map {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_MutableBigInt {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_Name {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_NativeContext {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_ObjectTemplateInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_Oddball {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_OptimizedOut {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_PreparseData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_PropertyArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_ProtectedFixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_ProtectedWeakFixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_PrototypeInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_PrototypeSharedClosureInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_RegExpData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_Script {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_SourceTextModule {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_String_ {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_Symbol {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_TemplateInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_TheHole {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_TransitionArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_TrustedFixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_TrustedObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_Tuple2 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_UncompiledDataWithPreparseData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_466b {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_b477 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_c912 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WasmContinuationObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WasmDispatchTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WasmExportedFunctionData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WasmFuncRef {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WasmFunctionData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WasmImportData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WasmNull {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WasmStackObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WasmSuspenderObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WeakArrayList {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WeakCell {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_AbstractCode {
    #[inline(always)]
    pub unsafe fn new_AbstractCode_ptr(ptr: *const AbstractCode) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_AccessCheckInfo {
    #[inline(always)]
    pub unsafe fn new_AccessCheckInfo_ptr(ptr: *const AccessCheckInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_AccessorPair {
    #[inline(always)]
    pub unsafe fn new_AccessorPair_ptr(ptr: *const AccessorPair) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_AliasedArgumentsEntry {
    #[inline(always)]
    pub unsafe fn new_AliasedArgumentsEntry_ptr(ptr: *const AliasedArgumentsEntry) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_ArrayBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn new_ArrayBoilerplateDescription_ptr(ptr: *const ArrayBoilerplateDescription) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_BreakPoint {
    #[inline(always)]
    pub unsafe fn new_BreakPoint_ptr(ptr: *const BreakPoint) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_BreakPointInfo {
    #[inline(always)]
    pub unsafe fn new_BreakPointInfo_ptr(ptr: *const BreakPointInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_BytecodeArray {
    #[inline(always)]
    pub unsafe fn new_BytecodeArray_ptr(ptr: *const BytecodeArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_BytecodeWrapper {
    #[inline(always)]
    pub unsafe fn new_BytecodeWrapper_ptr(ptr: *const BytecodeWrapper) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_CallSiteInfo {
    #[inline(always)]
    pub unsafe fn new_CallSiteInfo_ptr(ptr: *const CallSiteInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_CallableTask {
    #[inline(always)]
    pub unsafe fn new_CallableTask_ptr(ptr: *const CallableTask) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_CallbackTask {
    #[inline(always)]
    pub unsafe fn new_CallbackTask_ptr(ptr: *const CallbackTask) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_Cell {
    #[inline(always)]
    pub unsafe fn new_Cell_ptr(ptr: *const Cell) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_ClassBoilerplate {
    #[inline(always)]
    pub unsafe fn new_ClassBoilerplate_ptr(ptr: *const ClassBoilerplate) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_ClassPositions {
    #[inline(always)]
    pub unsafe fn new_ClassPositions_ptr(ptr: *const ClassPositions) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_Code {
    #[inline(always)]
    pub unsafe fn new_Code_ptr(ptr: *const Code) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_CodeWrapper {
    #[inline(always)]
    pub unsafe fn new_CodeWrapper_ptr(ptr: *const CodeWrapper) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_ConsString {
    #[inline(always)]
    pub unsafe fn new_ConsString_ptr(ptr: *const ConsString) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_Context {
    #[inline(always)]
    pub unsafe fn new_Context_ptr(ptr: *const Context) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_CoverageInfo {
    #[inline(always)]
    pub unsafe fn new_CoverageInfo_ptr(ptr: *const CoverageInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_DebugScriptScopeInfo {
    #[inline(always)]
    pub unsafe fn new_DebugScriptScopeInfo_ptr(ptr: *const DebugScriptScopeInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_99a5 {
    #[inline(always)]
    pub unsafe fn new(ptr: *const Dictionary_GlobalDictionary_84a6) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_ca7e {
    #[inline(always)]
    pub unsafe fn new(ptr: *const Dictionary_NameDictionary_67b6) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_0ec5 {
    #[inline(always)]
    pub unsafe fn new(ptr: *const Dictionary_NumberDictionary_34b2) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_19df {
    #[inline(always)]
    pub unsafe fn new(ptr: *const Dictionary_0d07) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_318a {
    #[inline(always)]
    pub unsafe fn new(ptr: *const Dictionary_ffec) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_EnumCache {
    #[inline(always)]
    pub unsafe fn new_EnumCache_ptr(ptr: *const EnumCache) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn new_EphemeronHashTable_ptr(ptr: *const EphemeronHashTable) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_ErrorStackData {
    #[inline(always)]
    pub unsafe fn new_ErrorStackData_ptr(ptr: *const ErrorStackData) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_ExternalString {
    #[inline(always)]
    pub unsafe fn new_ExternalString_ptr(ptr: *const ExternalString) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_FeedbackCell {
    #[inline(always)]
    pub unsafe fn new_FeedbackCell_ptr(ptr: *const FeedbackCell) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn new_FeedbackMetadata_ptr(ptr: *const FeedbackMetadata) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_FeedbackVector {
    #[inline(always)]
    pub unsafe fn new_FeedbackVector_ptr(ptr: *const FeedbackVector) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_FixedArray {
    #[inline(always)]
    pub unsafe fn new_FixedArray_ptr(ptr: *const FixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_ForInEnumeratorHolder {
    #[inline(always)]
    pub unsafe fn new_ForInEnumeratorHolder_ptr(ptr: *const ForInEnumeratorHolder) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_FunctionTemplateRareData {
    #[inline(always)]
    pub unsafe fn new_FunctionTemplateRareData_ptr(ptr: *const FunctionTemplateRareData) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_HeapNumber {
    #[inline(always)]
    pub unsafe fn new_HeapNumber_ptr(ptr: *const HeapNumber) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_InstructionStream {
    #[inline(always)]
    pub unsafe fn new_InstructionStream_ptr(ptr: *const InstructionStream) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_JSArrayBuffer_ptr(ptr: *const JSArrayBuffer) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_JSFunction {
    #[inline(always)]
    pub unsafe fn new_JSFunction_ptr(ptr: *const JSFunction) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_JSGlobalObject {
    #[inline(always)]
    pub unsafe fn new_JSGlobalObject_ptr(ptr: *const JSGlobalObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_JSObject {
    #[inline(always)]
    pub unsafe fn new_JSObject_ptr(ptr: *const JSObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_JSReceiver_ptr(ptr: *const JSReceiver) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_JSTypedArray {
    #[inline(always)]
    pub unsafe fn new_JSTypedArray_ptr(ptr: *const JSTypedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_Map {
    #[inline(always)]
    pub unsafe fn new_Map_ptr(ptr: *const Map) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_Module {
    #[inline(always)]
    pub unsafe fn new_Module_ptr(ptr: *const Module) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_ModuleRequest {
    #[inline(always)]
    pub unsafe fn new_ModuleRequest_ptr(ptr: *const ModuleRequest) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_Name {
    #[inline(always)]
    pub unsafe fn new_Name_ptr(ptr: *const Name) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_NativeContext {
    #[inline(always)]
    pub unsafe fn new_NativeContext_ptr(ptr: *const NativeContext) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_NumberDictionary {
    #[inline(always)]
    pub unsafe fn new_NumberDictionary_ptr(ptr: *const NumberDictionary) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_PreparseData {
    #[inline(always)]
    pub unsafe fn new_PreparseData_ptr(ptr: *const PreparseData) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_PromiseCapability {
    #[inline(always)]
    pub unsafe fn new_PromiseCapability_ptr(ptr: *const PromiseCapability) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_PromiseResolveThenableJobTask {
    #[inline(always)]
    pub unsafe fn new_PromiseResolveThenableJobTask_ptr(ptr: *const PromiseResolveThenableJobTask) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_PropertyCell {
    #[inline(always)]
    pub unsafe fn new_PropertyCell_ptr(ptr: *const PropertyCell) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_PropertyDescriptorObject {
    #[inline(always)]
    pub unsafe fn new_PropertyDescriptorObject_ptr(ptr: *const PropertyDescriptorObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_PrototypeInfo {
    #[inline(always)]
    pub unsafe fn new_PrototypeInfo_ptr(ptr: *const PrototypeInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_PrototypeSharedClosureInfo {
    #[inline(always)]
    pub unsafe fn new_PrototypeSharedClosureInfo_ptr(ptr: *const PrototypeSharedClosureInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_RegExpBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn new_RegExpBoilerplateDescription_ptr(ptr: *const RegExpBoilerplateDescription) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_RegExpData {
    #[inline(always)]
    pub unsafe fn new_RegExpData_ptr(ptr: *const RegExpData) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_RegExpDataWrapper {
    #[inline(always)]
    pub unsafe fn new_RegExpDataWrapper_ptr(ptr: *const RegExpDataWrapper) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_Script {
    #[inline(always)]
    pub unsafe fn new_Script_ptr(ptr: *const Script) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_SeqString {
    #[inline(always)]
    pub unsafe fn new_SeqString_ptr(ptr: *const SeqString) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfo_ptr(ptr: *const SharedFunctionInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_d1dd {
    #[inline(always)]
    pub unsafe fn new(ptr: *const SmallOrderedHashTableImpl_SmallOrderedHashMap) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_4012 {
    #[inline(always)]
    pub unsafe fn new(ptr: *const SmallOrderedHashTableImpl_SmallOrderedHashSet) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_69de {
    #[inline(always)]
    pub unsafe fn new(ptr: *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_SourceTextModule {
    #[inline(always)]
    pub unsafe fn new_SourceTextModule_ptr(ptr: *const SourceTextModule) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_SourceTextModuleInfoEntry {
    #[inline(always)]
    pub unsafe fn new_SourceTextModuleInfoEntry_ptr(ptr: *const SourceTextModuleInfoEntry) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_StackFrameInfo {
    #[inline(always)]
    pub unsafe fn new_StackFrameInfo_ptr(ptr: *const StackFrameInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_StackTraceInfo {
    #[inline(always)]
    pub unsafe fn new_StackTraceInfo_ptr(ptr: *const StackTraceInfo) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_String_ {
    #[inline(always)]
    pub unsafe fn new_String__ptr(ptr: *const String_) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_SwissNameDictionary {
    #[inline(always)]
    pub unsafe fn new_SwissNameDictionary_ptr(ptr: *const SwissNameDictionary) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_137b {
    #[inline(always)]
    pub unsafe fn new(ptr: *const TaggedArrayBase_ArrayList_Object_HeapObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_d38a {
    #[inline(always)]
    pub unsafe fn new(ptr: *const TaggedArrayBase_FixedArray_Object) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_TemplateObjectDescription {
    #[inline(always)]
    pub unsafe fn new_TemplateObjectDescription_ptr(ptr: *const TemplateObjectDescription) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_TrustedObject {
    #[inline(always)]
    pub unsafe fn new_TrustedObject_ptr(ptr: *const TrustedObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_Tuple2 {
    #[inline(always)]
    pub unsafe fn new_Tuple2_ptr(ptr: *const Tuple2) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_UninitializedHeapNumber {
    #[inline(always)]
    pub unsafe fn new_UninitializedHeapNumber_ptr(ptr: *const UninitializedHeapNumber) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WasmArray {
    #[inline(always)]
    pub unsafe fn new_WasmArray_ptr(ptr: *const WasmArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WasmCustomMap {
    #[inline(always)]
    pub unsafe fn new_WasmCustomMap_ptr(ptr: *const WasmCustomMap) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WasmDispatchTable {
    #[inline(always)]
    pub unsafe fn new_WasmDispatchTable_ptr(ptr: *const WasmDispatchTable) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WasmDispatchTableForImports {
    #[inline(always)]
    pub unsafe fn new_WasmDispatchTableForImports_ptr(ptr: *const WasmDispatchTableForImports) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WasmExceptionTag {
    #[inline(always)]
    pub unsafe fn new_WasmExceptionTag_ptr(ptr: *const WasmExceptionTag) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WasmFuncRef {
    #[inline(always)]
    pub unsafe fn new_WasmFuncRef_ptr(ptr: *const WasmFuncRef) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WasmInternalFunction {
    #[inline(always)]
    pub unsafe fn new_WasmInternalFunction_ptr(ptr: *const WasmInternalFunction) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new_WasmMemoryObject_ptr(ptr: *const WasmMemoryObject) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WasmStruct {
    #[inline(always)]
    pub unsafe fn new_WasmStruct_ptr(ptr: *const WasmStruct) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn new_WasmTrustedInstanceData_ptr(ptr: *const WasmTrustedInstanceData) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WeakArrayList {
    #[inline(always)]
    pub unsafe fn new_WeakArrayList_ptr(ptr: *const WeakArrayList) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_WeakCell {
    #[inline(always)]
    pub unsafe fn new_WeakCell_ptr(ptr: *const WeakCell) -> Self {
        Self { base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)) }
    }
}

impl Tagged_FixedArray {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn op_assign_EphemeronHashTable(this: *mut Self, other: Tagged_EphemeronHashTable) -> *mut Self {
        *this = Self::new_EphemeronHashTable(other);
        this
    }
}

impl Tagged_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn op_assign_FixedArray(this: *mut Self, other: Tagged_FixedArray) -> *mut Self {
        *this = Self::new_FixedArray(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_FixedDoubleArray(this: *mut Self, other: Tagged_FixedDoubleArray) -> *mut Self {
        *this = Self::new_FixedDoubleArray(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_ReadOnly_ByteArray(this: *mut Self, other: Tagged_ReadOnly_ByteArray) -> *mut Self {
        *this = Self::new_ReadOnly_ByteArray(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_ReadOnly_FixedArray(this: *mut Self, other: Tagged_ReadOnly_FixedArray) -> *mut Self {
        *this = Self::new_ReadOnly_FixedArray(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_ReadOnly_NumberDictionary(
        this: *mut Self,
        other: Tagged_ReadOnly_NumberDictionary,
    ) -> *mut Self {
        *this = Self::new_ReadOnly_NumberDictionary(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_d2e5(this: *mut Self, other: Tagged_803d) -> *mut Self {
        *this = Self::new_2105(other);
        this
    }
}

impl Tagged_JSReceiver {
    #[inline(always)]
    pub unsafe fn op_assign_JSCallable(this: *mut Self, other: Tagged_JSCallable) -> *mut Self {
        *this = Self::new_JSCallable(other);
        this
    }
}

impl Tagged_Map {
    #[inline(always)]
    pub unsafe fn op_assign_ReadOnly_Map(this: *mut Self, other: Tagged_ReadOnly_Map) -> *mut Self {
        *this = Self::new_ReadOnly_Map(other);
        this
    }
}

impl Tagged_String_ {
    #[inline(always)]
    pub unsafe fn op_assign_InternalizedString(this: *mut Self, other: Tagged_InternalizedString) -> *mut Self {
        *this = Self::new_InternalizedString(other);
        this
    }
}

impl Tagged_Symbol {
    #[inline(always)]
    pub unsafe fn op_assign_ReadOnly_Symbol(this: *mut Self, other: Tagged_ReadOnly_Symbol) -> *mut Self {
        *this = Self::new_ReadOnly_Symbol(other);
        this
    }
}

impl Tagged_ArrayList {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_ReadOnly_ArrayList(other: Tagged_ReadOnly_ArrayList) -> Self { Self { base: other.base.base } }
}

impl Tagged_Boolean {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Boolean(other: Tagged_ReadOnly_Boolean) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_False(other: Tagged_ReadOnly_False) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_True(other: Tagged_ReadOnly_True) -> Self { Self { base: other.base.base } }
}

impl Tagged_ByteArray {
    #[inline(always)]
    pub unsafe fn new_FixedInt32Array(other: Tagged_FixedInt32Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_FixedUInt32Array(other: Tagged_FixedUInt32Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_PodArray_pair_i32_i32(other: Tagged_PodArray_pair_i32_i32) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_PodArray_State(other: Tagged_PodArray_State) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_ByteArray(other: Tagged_ReadOnly_ByteArray) -> Self { Self { base: other.base.base } }
}

impl Tagged_Cell {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Cell(other: Tagged_ReadOnly_Cell) -> Self { Self { base: other.base.base } }
}

impl Tagged_Context {
    #[inline(always)]
    pub unsafe fn new_NativeContext(other: Tagged_NativeContext) -> Self { Self { base: other.base } }
}

impl Tagged_DescriptorArray {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_DescriptorArray(other: Tagged_ReadOnly_DescriptorArray) -> Self {
        Self { base: other.base.base }
    }
}

impl Tagged_EnumCache {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_EnumCache(other: Tagged_ReadOnly_EnumCache) -> Self { Self { base: other.base.base } }
}

impl Tagged_ExposedTrustedObject {
    #[inline(always)]
    pub unsafe fn new_BytecodeArray(other: Tagged_BytecodeArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Code(other: Tagged_Code) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_InterpreterData(other: Tagged_InterpreterData) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_RegExpData(other: Tagged_RegExpData) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_UncompiledData(other: Tagged_UncompiledData) -> Self { Self { base: other.base } }
}

impl Tagged_ExternalString {
    #[inline(always)]
    pub unsafe fn new_ExternalOneByteString(other: Tagged_ExternalOneByteString) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ExternalTwoByteString(other: Tagged_ExternalTwoByteString) -> Self { Self { base: other.base } }
}

impl Tagged_FixedArray {
    #[inline(always)]
    pub unsafe fn new_EphemeronHashTable(other: Tagged_EphemeronHashTable) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_NumberDictionary(other: Tagged_NumberDictionary) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new_8330(other: Tagged_803d) -> Self { Self { base: other.base } }
}

impl Tagged_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_FixedDoubleArray(other: Tagged_FixedDoubleArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_NumberDictionary(other: Tagged_NumberDictionary) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_ByteArray(other: Tagged_ReadOnly_ByteArray) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_NumberDictionary(other: Tagged_ReadOnly_NumberDictionary) -> Self {
        Self { base: other.base.base }
    }

    #[inline(always)]
    pub unsafe fn new_SloppyArgumentsElements(other: Tagged_SloppyArgumentsElements) -> Self {
        Self { base: other.base }
    }

    #[inline(always)]
    pub unsafe fn new_2105(other: Tagged_803d) -> Self { Self { base: other.base } }
}

impl Tagged_Foreign {
    #[inline(always)]
    pub unsafe fn new_Managed_BreakIterator(other: Tagged_Managed_BreakIterator) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Managed_Collator(other: Tagged_Managed_Collator) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Managed_DateIntervalFormat(other: Tagged_Managed_DateIntervalFormat) -> Self {
        Self { base: other.base }
    }

    #[inline(always)]
    pub unsafe fn new_Managed_ListFormatter(other: Tagged_Managed_ListFormatter) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Managed_Locale(other: Tagged_Managed_Locale) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_7421(other: Tagged_2f4e) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Managed_SimpleDateFormat(other: Tagged_Managed_SimpleDateFormat) -> Self {
        Self { base: other.base }
    }

    #[inline(always)]
    pub unsafe fn new_Managed_LocalizedNumberFormatter(other: Tagged_Managed_LocalizedNumberFormatter) -> Self {
        Self { base: other.base }
    }
}

impl Tagged_HeapNumber {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_HeapNumber(other: Tagged_ReadOnly_HeapNumber) -> Self { Self { base: other.base.base } }
}

impl Tagged_Hole {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_HashTableHole(other: Tagged_ReadOnly_HashTableHole) -> Self {
        Self { base: other.base.base }
    }
}

impl Tagged_InterceptorInfo {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_InterceptorInfo(other: Tagged_ReadOnly_InterceptorInfo) -> Self {
        Self { base: other.base.base }
    }
}

impl Tagged_JSArrayBufferView {
    #[inline(always)]
    pub unsafe fn new_JSDataViewOrRabGsabDataView(other: Tagged_JSDataViewOrRabGsabDataView) -> Self {
        Self { base: other.base }
    }
}

impl Tagged_JSCollection {
    #[inline(always)]
    pub unsafe fn new_JSMap(other: Tagged_JSMap) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSSet(other: Tagged_JSSet) -> Self { Self { base: other.base } }
}

impl Tagged_JSObject {
    #[inline(always)]
    pub unsafe fn new_JSArray(other: Tagged_JSArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSArrayBuffer(other: Tagged_JSArrayBuffer) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSArrayBufferView(other: Tagged_JSArrayBufferView) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSFunction(other: Tagged_JSFunction) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSGlobalObject(other: Tagged_JSGlobalObject) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSGlobalProxy(other: Tagged_JSGlobalProxy) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSPrimitiveWrapper(other: Tagged_JSPrimitiveWrapper) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSPromise(other: Tagged_JSPromise) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSTypedArray(other: Tagged_JSTypedArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(other: Tagged_WasmModuleObject) -> Self { Self { base: other.base } }
}

impl Tagged_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_JSObject(other: Tagged_JSObject) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSPrimitiveWrapper(other: Tagged_JSPrimitiveWrapper) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSPromise(other: Tagged_JSPromise) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSCallable(other: Tagged_JSCallable) -> Self { Self { base: other.base } }
}

impl Tagged_JSWeakCollection {
    #[inline(always)]
    pub unsafe fn new_JSWeakMap(other: Tagged_JSWeakMap) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_JSWeakSet(other: Tagged_JSWeakSet) -> Self { Self { base: other.base } }
}

impl Tagged_Map {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Map(other: Tagged_ReadOnly_Map) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new_WasmCustomMap(other: Tagged_WasmCustomMap) -> Self { Self { base: other.base } }
}

impl Tagged_Microtask {
    #[inline(always)]
    pub unsafe fn new_CallableTask(other: Tagged_CallableTask) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_CallbackTask(other: Tagged_CallbackTask) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_PromiseReactionJobTask(other: Tagged_PromiseReactionJobTask) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_PromiseResolveThenableJobTask(other: Tagged_PromiseResolveThenableJobTask) -> Self {
        Self { base: other.base }
    }
}

impl Tagged_Module {
    #[inline(always)]
    pub unsafe fn new_SourceTextModule(other: Tagged_SourceTextModule) -> Self { Self { base: other.base } }
}

impl Tagged_Name {
    #[inline(always)]
    pub unsafe fn new_InternalizedString(other: Tagged_InternalizedString) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_InternalizedString(other: Tagged_ReadOnly_InternalizedString) -> Self {
        Self { base: other.base.base }
    }

    #[inline(always)]
    pub unsafe fn new_String_(other: Tagged_String_) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Symbol(other: Tagged_Symbol) -> Self { Self { base: other.base } }
}

impl Tagged_NameDictionary {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_NameDictionary(other: Tagged_ReadOnly_NameDictionary) -> Self {
        Self { base: other.base.base }
    }
}

impl Tagged_Oddball {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self { Self { base: other.base.base } }
}

impl Tagged_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn new_Name(other: Tagged_Name) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Null(other: Tagged_ReadOnly_Null) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new_Union_String__Undefined(other: Tagged_Union_String__Undefined) -> Self {
        Self { base: other.base }
    }
}

impl Tagged_PropertyArray {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_PropertyArray(other: Tagged_ReadOnly_PropertyArray) -> Self {
        Self { base: other.base.base }
    }
}

impl Tagged_RegExpData {
    #[inline(always)]
    pub unsafe fn new_AtomRegExpData(other: Tagged_AtomRegExpData) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_IrRegExpData(other: Tagged_IrRegExpData) -> Self { Self { base: other.base } }
}

impl Tagged_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_ScopeInfo(other: Tagged_ReadOnly_ScopeInfo) -> Self { Self { base: other.base.base } }
}

impl Tagged_SourceTextModule {
    #[inline(always)]
    pub unsafe fn new_InState_SourceTextModule_1_2(other: Tagged_InState_SourceTextModule_1_2) -> Self {
        Self { base: other.base }
    }
}

impl Tagged_String_ {
    #[inline(always)]
    pub unsafe fn new_ConsString(other: Tagged_ConsString) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ExternalOneByteString(other: Tagged_ExternalOneByteString) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ExternalString(other: Tagged_ExternalString) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ExternalTwoByteString(other: Tagged_ExternalTwoByteString) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_InternalizedString(other: Tagged_InternalizedString) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_InternalizedString(other: Tagged_ReadOnly_InternalizedString) -> Self {
        Self { base: other.base.base }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_String_(other: Tagged_ReadOnly_String_) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new_SeqOneByteString(other: Tagged_SeqOneByteString) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_SeqTwoByteString(other: Tagged_SeqTwoByteString) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_SlicedString(other: Tagged_SlicedString) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ThinString(other: Tagged_ThinString) -> Self { Self { base: other.base } }
}

impl Tagged_Symbol {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Symbol(other: Tagged_ReadOnly_Symbol) -> Self { Self { base: other.base.base } }
}

impl Tagged_TemplateInfo {
    #[inline(always)]
    pub unsafe fn new_DictionaryTemplateInfo(other: Tagged_DictionaryTemplateInfo) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_TemplateInfoWithProperties(other: Tagged_TemplateInfoWithProperties) -> Self {
        Self { base: other.base }
    }
}

impl Tagged_TemplateInfoWithProperties {
    #[inline(always)]
    pub unsafe fn new_FunctionTemplateInfo(other: Tagged_FunctionTemplateInfo) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ObjectTemplateInfo(other: Tagged_ObjectTemplateInfo) -> Self { Self { base: other.base } }
}

impl Tagged_TheHole {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_TheHole(other: Tagged_ReadOnly_TheHole) -> Self { Self { base: other.base.base } }
}

impl Tagged_TrustedObject {
    #[inline(always)]
    pub unsafe fn new_BytecodeArray(other: Tagged_BytecodeArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Code(other: Tagged_Code) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_DeoptimizationData(other: Tagged_DeoptimizationData) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ExposedTrustedObject(other: Tagged_ExposedTrustedObject) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_InstructionStream(other: Tagged_InstructionStream) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ProtectedFixedArray(other: Tagged_ProtectedFixedArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ProtectedWeakFixedArray(other: Tagged_ProtectedWeakFixedArray) -> Self {
        Self { base: other.base }
    }

    #[inline(always)]
    pub unsafe fn new_TrustedByteArray(other: Tagged_TrustedByteArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_TrustedFixedAddressArray(other: Tagged_TrustedFixedAddressArray) -> Self {
        Self { base: other.base }
    }

    #[inline(always)]
    pub unsafe fn new_TrustedFixedArray(other: Tagged_TrustedFixedArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_7147(other: Tagged_7ba8) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_TrustedManaged_NativeModule(other: Tagged_TrustedManaged_NativeModule) -> Self {
        Self { base: other.base }
    }

    #[inline(always)]
    pub unsafe fn new_TrustedPodArray_WireBytesRef(other: Tagged_TrustedPodArray_WireBytesRef) -> Self {
        Self { base: other.base }
    }

    #[inline(always)]
    pub unsafe fn new_2253(other: Tagged_5761) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_9dc0(other: Tagged_8a87) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_WasmDispatchTable(other: Tagged_WasmDispatchTable) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_WasmDispatchTableForImports(other: Tagged_WasmDispatchTableForImports) -> Self {
        Self { base: other.base }
    }
}

impl Tagged_UncompiledData {
    #[inline(always)]
    pub unsafe fn new_2938(other: Tagged_466b) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_1715(other: Tagged_c912) -> Self { Self { base: other.base } }
}

impl Tagged_Undefined {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(other: Tagged_ReadOnly_Undefined) -> Self { Self { base: other.base.base } }
}

impl Tagged_WeakArrayList {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_WeakArrayList(other: Tagged_ReadOnly_WeakArrayList) -> Self {
        Self { base: other.base.base }
    }
}

impl Tagged_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_WeakFixedArray(other: Tagged_ReadOnly_WeakFixedArray) -> Self {
        Self { base: other.base.base }
    }
}

impl Tagged_DoubleStringCache {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> *mut DoubleStringCache { self.ToRawPtr() }
}

impl Tagged_EmbedderDataArray {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> *mut EmbedderDataArray { self.ToRawPtr() }
}

impl Tagged_Symbol {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> *mut Symbol { self.ToRawPtr() }
}

impl Tagged_AbstractCode {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut AbstractCode { self.ToRawPtr() }
}

impl Tagged_AccessCheckInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut AccessCheckInfo { self.ToRawPtr() }
}

impl Tagged_AccessorInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut AccessorInfo { self.ToRawPtr() }
}

impl Tagged_AccessorPair {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut AccessorPair { self.ToRawPtr() }
}

impl Tagged_AliasedArgumentsEntry {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut AliasedArgumentsEntry { self.ToRawPtr() }
}

impl Tagged_AllocationSite {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut AllocationSite { self.ToRawPtr() }
}

impl Tagged_ArgumentsMarker {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ArgumentsMarker { self.ToRawPtr() }
}

impl Tagged_ArrayBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ArrayBoilerplateDescription { self.ToRawPtr() }
}

impl Tagged_ArrayList {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ArrayList { self.ToRawPtr() }
}

impl Tagged_AsyncGeneratorRequest {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut AsyncGeneratorRequest { self.ToRawPtr() }
}

impl Tagged_AsyncResumeTask {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut AsyncResumeTask { self.ToRawPtr() }
}

impl Tagged_AtomRegExpData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut AtomRegExpData { self.ToRawPtr() }
}

impl Tagged_BasicBlockCountersMarker {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut BasicBlockCountersMarker { self.ToRawPtr() }
}

impl Tagged_BigInt {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut BigInt { self.ToRawPtr() }
}

impl Tagged_BigIntBase {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut BigIntBase { self.ToRawPtr() }
}

impl Tagged_Boolean {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Boolean { self.ToRawPtr() }
}

impl Tagged_BreakPoint {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut BreakPoint { self.ToRawPtr() }
}

impl Tagged_BreakPointInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut BreakPointInfo { self.ToRawPtr() }
}

impl Tagged_ByteArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ByteArray { self.ToRawPtr() }
}

impl Tagged_BytecodeArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut BytecodeArray { self.ToRawPtr() }
}

impl Tagged_BytecodeWrapper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut BytecodeWrapper { self.ToRawPtr() }
}

impl Tagged_CallSiteInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CallSiteInfo { self.ToRawPtr() }
}

impl Tagged_CallableTask {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CallableTask { self.ToRawPtr() }
}

impl Tagged_CallbackTask {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CallbackTask { self.ToRawPtr() }
}

impl Tagged_Cell {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Cell { self.ToRawPtr() }
}

impl Tagged_ClassBoilerplate {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ClassBoilerplate { self.ToRawPtr() }
}

impl Tagged_ClassPositions {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ClassPositions { self.ToRawPtr() }
}

impl Tagged_ClosureFeedbackCellArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ClosureFeedbackCellArray { self.ToRawPtr() }
}

impl Tagged_Code {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Code { self.ToRawPtr() }
}

impl Tagged_CodeWrapper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CodeWrapper { self.ToRawPtr() }
}

impl Tagged_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CompilationCacheTable { self.ToRawPtr() }
}

impl Tagged_ConsString {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ConsString { self.ToRawPtr() }
}

impl Tagged_Context {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Context { self.ToRawPtr() }
}

impl Tagged_ContextCell {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ContextCell { self.ToRawPtr() }
}

impl Tagged_CoverageInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CoverageInfo { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_Duration {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_Duration { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_Instant {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_Instant { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_PlainDate {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_PlainDate { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_PlainDateTime {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_PlainDateTime { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_PlainMonthDay {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_PlainMonthDay { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_PlainTime {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_PlainTime { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_PlainYearMonth {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_PlainYearMonth { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_ZonedDateTime {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_ZonedDateTime { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_WasmStreaming {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_WasmStreaming { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_CodeCacheForTesting {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_CodeCacheForTesting { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_BackingStore {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_BackingStore { self.ToRawPtr() }
}

impl Tagged_d84f {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_DisplayNamesInternal { self.ToRawPtr() }
}

impl Tagged_99ae {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_IcuBreakIteratorWithText { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_PluralRulesInternal {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_PluralRulesInternal { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_NativeModule {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_NativeModule { self.ToRawPtr() }
}

impl Tagged_CppGCManagedBase {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManagedBase { self.ToRawPtr() }
}

impl Tagged_CppHeapExternalObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppHeapExternalObject { self.ToRawPtr() }
}

impl Tagged_DataHandler {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut DataHandler { self.ToRawPtr() }
}

impl Tagged_DebugInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut DebugInfo { self.ToRawPtr() }
}

impl Tagged_DebugScriptScopeInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut DebugScriptScopeInfo { self.ToRawPtr() }
}

impl Tagged_DeoptimizationData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut DeoptimizationData { self.ToRawPtr() }
}

impl Tagged_DeoptimizationFrameTranslation {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut DeoptimizationFrameTranslation { self.ToRawPtr() }
}

impl Tagged_DeoptimizationLiteralArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut DeoptimizationLiteralArray { self.ToRawPtr() }
}

impl Tagged_DependentCode {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut DependentCode { self.ToRawPtr() }
}

impl Tagged_DescriptorArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut DescriptorArray { self.ToRawPtr() }
}

impl Tagged_DictionaryTemplateInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut DictionaryTemplateInfo { self.ToRawPtr() }
}

impl Tagged_DoubleStringCache {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut DoubleStringCache { self.ToRawPtr() }
}

impl Tagged_EmbedderDataArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut EmbedderDataArray { self.ToRawPtr() }
}

impl Tagged_EnumCache {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut EnumCache { self.ToRawPtr() }
}

impl Tagged_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut EphemeronHashTable { self.ToRawPtr() }
}

impl Tagged_ErrorStackData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ErrorStackData { self.ToRawPtr() }
}

impl Tagged_ExceptionHole {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ExceptionHole { self.ToRawPtr() }
}

impl Tagged_ExposedTrustedObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ExposedTrustedObject { self.ToRawPtr() }
}

impl Tagged_ExtendedMap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ExtendedMap { self.ToRawPtr() }
}

impl Tagged_ExternalOneByteString {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ExternalOneByteString { self.ToRawPtr() }
}

impl Tagged_ExternalString {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ExternalString { self.ToRawPtr() }
}

impl Tagged_ExternalTwoByteString {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ExternalTwoByteString { self.ToRawPtr() }
}

impl Tagged_False {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut False { self.ToRawPtr() }
}

impl Tagged_FeedbackCell {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FeedbackCell { self.ToRawPtr() }
}

impl Tagged_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FeedbackMetadata { self.ToRawPtr() }
}

impl Tagged_FeedbackVector {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FeedbackVector { self.ToRawPtr() }
}

impl Tagged_FixedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FixedArray { self.ToRawPtr() }
}

impl Tagged_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FixedArrayBase { self.ToRawPtr() }
}

impl Tagged_FixedArrayExact {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FixedArrayExact { self.ToRawPtr() }
}

impl Tagged_FixedDoubleArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FixedDoubleArray { self.ToRawPtr() }
}

impl Tagged_FixedInt32Array {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FixedInt32Array { self.ToRawPtr() }
}

impl Tagged_FixedUInt32Array {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FixedUInt32Array { self.ToRawPtr() }
}

impl Tagged_FixedUInt16Array {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FixedUInt16Array { self.ToRawPtr() }
}

impl Tagged_ForInEnumeratorHolder {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ForInEnumeratorHolder { self.ToRawPtr() }
}

impl Tagged_Foreign {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Foreign { self.ToRawPtr() }
}

impl Tagged_FreeSpace {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FreeSpace { self.ToRawPtr() }
}

impl Tagged_FunctionTemplateInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FunctionTemplateInfo { self.ToRawPtr() }
}

impl Tagged_FunctionTemplateRareData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut FunctionTemplateRareData { self.ToRawPtr() }
}

impl Tagged_GcSafeCode {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut GcSafeCode { self.ToRawPtr() }
}

impl Tagged_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut GlobalDictionary { self.ToRawPtr() }
}

impl Tagged_HashSeedWrapper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut HashSeedWrapper { self.ToRawPtr() }
}

impl Tagged_HashTableHole {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut HashTableHole { self.ToRawPtr() }
}

impl Tagged_HeapNumber {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut HeapNumber { self.ToRawPtr() }
}

impl Tagged_Hole {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Hole { self.ToRawPtr() }
}

impl Tagged_InstructionStream {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut InstructionStream { self.ToRawPtr() }
}

impl Tagged_InterceptorInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut InterceptorInfo { self.ToRawPtr() }
}

impl Tagged_InternalizedString {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut InternalizedString { self.ToRawPtr() }
}

impl Tagged_InterpreterData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut InterpreterData { self.ToRawPtr() }
}

impl Tagged_IrRegExpData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut IrRegExpData { self.ToRawPtr() }
}

impl Tagged_JSAPIObjectWithEmbedderSlots {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSAPIObjectWithEmbedderSlots { self.ToRawPtr() }
}

impl Tagged_JSArgumentsObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSArgumentsObject { self.ToRawPtr() }
}

impl Tagged_JSArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSArray { self.ToRawPtr() }
}

impl Tagged_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSArrayBuffer { self.ToRawPtr() }
}

impl Tagged_JSArrayBufferView {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSArrayBufferView { self.ToRawPtr() }
}

impl Tagged_JSArrayIterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSArrayIterator { self.ToRawPtr() }
}

impl Tagged_JSAsyncDisposableStack {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSAsyncDisposableStack { self.ToRawPtr() }
}

impl Tagged_JSAsyncFromSyncIterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSAsyncFromSyncIterator { self.ToRawPtr() }
}

impl Tagged_JSAsyncFunctionObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSAsyncFunctionObject { self.ToRawPtr() }
}

impl Tagged_JSAsyncGeneratorObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSAsyncGeneratorObject { self.ToRawPtr() }
}

impl Tagged_JSBoundFunction {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSBoundFunction { self.ToRawPtr() }
}

impl Tagged_JSCollator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSCollator { self.ToRawPtr() }
}

impl Tagged_JSCollection {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSCollection { self.ToRawPtr() }
}

impl Tagged_JSCollectionIterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSCollectionIterator { self.ToRawPtr() }
}

impl Tagged_JSCustomElementsObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSCustomElementsObject { self.ToRawPtr() }
}

impl Tagged_JSDataView {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSDataView { self.ToRawPtr() }
}

impl Tagged_JSDataViewOrRabGsabDataView {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSDataViewOrRabGsabDataView { self.ToRawPtr() }
}

impl Tagged_JSDate {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSDate { self.ToRawPtr() }
}

impl Tagged_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSDateTimeFormat { self.ToRawPtr() }
}

impl Tagged_JSDeferredModuleNamespace {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSDeferredModuleNamespace { self.ToRawPtr() }
}

impl Tagged_JSDetachedTypedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSDetachedTypedArray { self.ToRawPtr() }
}

impl Tagged_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSDisplayNames { self.ToRawPtr() }
}

impl Tagged_JSDisposableStackBase {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSDisposableStackBase { self.ToRawPtr() }
}

impl Tagged_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSDurationFormat { self.ToRawPtr() }
}

impl Tagged_JSExternalObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSExternalObject { self.ToRawPtr() }
}

impl Tagged_JSFinalizationRegistry {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSFinalizationRegistry { self.ToRawPtr() }
}

impl Tagged_JSFunction {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSFunction { self.ToRawPtr() }
}

impl Tagged_9a5c {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSFunctionOrBoundFunctionOrWrappedFunction { self.ToRawPtr() }
}

impl Tagged_JSFunctionWithPrototype {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSFunctionWithPrototype { self.ToRawPtr() }
}

impl Tagged_JSFunctionWithoutPrototype {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSFunctionWithoutPrototype { self.ToRawPtr() }
}

impl Tagged_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSGeneratorObject { self.ToRawPtr() }
}

impl Tagged_JSGlobalObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSGlobalObject { self.ToRawPtr() }
}

impl Tagged_JSGlobalProxy {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSGlobalProxy { self.ToRawPtr() }
}

impl Tagged_JSInterceptorMap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSInterceptorMap { self.ToRawPtr() }
}

impl Tagged_JSIteratorConcatHelper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorConcatHelper { self.ToRawPtr() }
}

impl Tagged_JSIteratorDropHelper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorDropHelper { self.ToRawPtr() }
}

impl Tagged_JSIteratorFilterHelper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorFilterHelper { self.ToRawPtr() }
}

impl Tagged_JSIteratorFlatMapHelper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorFlatMapHelper { self.ToRawPtr() }
}

impl Tagged_JSIteratorHelper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorHelper { self.ToRawPtr() }
}

impl Tagged_JSIteratorHelperSimple {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorHelperSimple { self.ToRawPtr() }
}

impl Tagged_JSIteratorMapHelper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorMapHelper { self.ToRawPtr() }
}

impl Tagged_JSIteratorResult {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorResult { self.ToRawPtr() }
}

impl Tagged_JSIteratorTakeHelper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorTakeHelper { self.ToRawPtr() }
}

impl Tagged_JSIteratorZipHelper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorZipHelper { self.ToRawPtr() }
}

impl Tagged_JSIteratorZipKeyedHelper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSIteratorZipKeyedHelper { self.ToRawPtr() }
}

impl Tagged_JSListFormat {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSListFormat { self.ToRawPtr() }
}

impl Tagged_JSLocale {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSLocale { self.ToRawPtr() }
}

impl Tagged_JSMap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSMap { self.ToRawPtr() }
}

impl Tagged_JSMapIterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSMapIterator { self.ToRawPtr() }
}

impl Tagged_JSMessageObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSMessageObject { self.ToRawPtr() }
}

impl Tagged_JSModuleNamespace {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSModuleNamespace { self.ToRawPtr() }
}

impl Tagged_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSNumberFormat { self.ToRawPtr() }
}

impl Tagged_JSObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSObject { self.ToRawPtr() }
}

impl Tagged_JSObjectWithEmbedderSlots {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSObjectWithEmbedderSlots { self.ToRawPtr() }
}

impl Tagged_JSPluralRules {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSPluralRules { self.ToRawPtr() }
}

impl Tagged_JSPrimitiveWrapper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSPrimitiveWrapper { self.ToRawPtr() }
}

impl Tagged_JSPromise {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSPromise { self.ToRawPtr() }
}

impl Tagged_JSProxy {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSProxy { self.ToRawPtr() }
}

impl Tagged_JSRabGsabDataView {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSRabGsabDataView { self.ToRawPtr() }
}

impl Tagged_JSRawJson {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSRawJson { self.ToRawPtr() }
}

impl Tagged_JSReceiver {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSReceiver { self.ToRawPtr() }
}

impl Tagged_JSRegExp {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSRegExp { self.ToRawPtr() }
}

impl Tagged_JSRegExpResultIndices {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSRegExpResultIndices { self.ToRawPtr() }
}

impl Tagged_JSRegExpStringIterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSRegExpStringIterator { self.ToRawPtr() }
}

impl Tagged_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSRelativeTimeFormat { self.ToRawPtr() }
}

impl Tagged_JSSegmentDataObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSSegmentDataObject { self.ToRawPtr() }
}

impl Tagged_e0e9 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSSegmentDataObjectWithIsWordLike { self.ToRawPtr() }
}

impl Tagged_JSSegmentIterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSSegmentIterator { self.ToRawPtr() }
}

impl Tagged_JSSegmenter {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSSegmenter { self.ToRawPtr() }
}

impl Tagged_JSSegments {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSSegments { self.ToRawPtr() }
}

impl Tagged_JSSet {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSSet { self.ToRawPtr() }
}

impl Tagged_JSSetIterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSSetIterator { self.ToRawPtr() }
}

impl Tagged_JSShadowRealm {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSShadowRealm { self.ToRawPtr() }
}

impl Tagged_JSSpecialObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSSpecialObject { self.ToRawPtr() }
}

impl Tagged_JSStringIterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSStringIterator { self.ToRawPtr() }
}

impl Tagged_JSSyncDisposableStack {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSSyncDisposableStack { self.ToRawPtr() }
}

impl Tagged_JSTemporalDuration {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSTemporalDuration { self.ToRawPtr() }
}

impl Tagged_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSTemporalInstant { self.ToRawPtr() }
}

impl Tagged_JSTemporalPlainDate {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSTemporalPlainDate { self.ToRawPtr() }
}

impl Tagged_JSTemporalPlainDateTime {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSTemporalPlainDateTime { self.ToRawPtr() }
}

impl Tagged_JSTemporalPlainMonthDay {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSTemporalPlainMonthDay { self.ToRawPtr() }
}

impl Tagged_JSTemporalPlainTime {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSTemporalPlainTime { self.ToRawPtr() }
}

impl Tagged_JSTemporalPlainYearMonth {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSTemporalPlainYearMonth { self.ToRawPtr() }
}

impl Tagged_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSTemporalZonedDateTime { self.ToRawPtr() }
}

impl Tagged_JSTypedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSTypedArray { self.ToRawPtr() }
}

impl Tagged_JSUint8ArraySetFromResult {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSUint8ArraySetFromResult { self.ToRawPtr() }
}

impl Tagged_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSV8BreakIterator { self.ToRawPtr() }
}

impl Tagged_JSValidIteratorWrapper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSValidIteratorWrapper { self.ToRawPtr() }
}

impl Tagged_JSWeakCollection {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSWeakCollection { self.ToRawPtr() }
}

impl Tagged_JSWeakMap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSWeakMap { self.ToRawPtr() }
}

impl Tagged_JSWeakRef {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSWeakRef { self.ToRawPtr() }
}

impl Tagged_JSWeakSet {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSWeakSet { self.ToRawPtr() }
}

impl Tagged_JSWrappedFunction {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut JSWrappedFunction { self.ToRawPtr() }
}

impl Tagged_LoadHandler {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut LoadHandler { self.ToRawPtr() }
}

impl Tagged_Managed_BreakIterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Managed_BreakIterator { self.ToRawPtr() }
}

impl Tagged_Managed_Collator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Managed_Collator { self.ToRawPtr() }
}

impl Tagged_Managed_DateIntervalFormat {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Managed_DateIntervalFormat { self.ToRawPtr() }
}

impl Tagged_Managed_ListFormatter {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Managed_ListFormatter { self.ToRawPtr() }
}

impl Tagged_Managed_Locale {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Managed_Locale { self.ToRawPtr() }
}

impl Tagged_2f4e {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Managed_RelativeDateTimeFormatter { self.ToRawPtr() }
}

impl Tagged_Managed_SimpleDateFormat {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Managed_SimpleDateFormat { self.ToRawPtr() }
}

impl Tagged_Managed_LocalizedNumberFormatter {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Managed_LocalizedNumberFormatter { self.ToRawPtr() }
}

impl Tagged_9b98 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Managed_FutexManagedObjectWaitList { self.ToRawPtr() }
}

impl Tagged_Map {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Map { self.ToRawPtr() }
}

impl Tagged_MegaDomHandler {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut MegaDomHandler { self.ToRawPtr() }
}

impl Tagged_Microtask {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Microtask { self.ToRawPtr() }
}

impl Tagged_InState_Module_6 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_Module_6 { self.ToRawPtr() }
}

impl Tagged_InState_Module_7 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_Module_7 { self.ToRawPtr() }
}

impl Tagged_InState_Module_5 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_Module_5 { self.ToRawPtr() }
}

impl Tagged_InState_Module_0 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_Module_0 { self.ToRawPtr() }
}

impl Tagged_InState_Module_3 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_Module_3 { self.ToRawPtr() }
}

impl Tagged_InState_Module_1_2 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_Module_1_2 { self.ToRawPtr() }
}

impl Tagged_InState_Module_1 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_Module_1 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_6 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_6 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_7 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_7 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_4_5 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_4_5 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_4 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_4 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_5_6 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_5_6 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_5 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_5 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_3_6 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_3_6 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_3 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_3 { self.ToRawPtr() }
}

impl Tagged_419c {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_2_3_4_5_6_7 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_2 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_2 { self.ToRawPtr() }
}

impl Tagged_d7e1 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_1_2_3_5_6_7 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_1_2 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_1_2 { self.ToRawPtr() }
}

impl Tagged_InState_SourceTextModule_1 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SourceTextModule_1 { self.ToRawPtr() }
}

impl Tagged_InState_SyntheticModule_6 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SyntheticModule_6 { self.ToRawPtr() }
}

impl Tagged_InState_SyntheticModule_4 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SyntheticModule_4 { self.ToRawPtr() }
}

impl Tagged_InState_SyntheticModule_3 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SyntheticModule_3 { self.ToRawPtr() }
}

impl Tagged_b946 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SyntheticModule_1_2_3_5_6_7 { self.ToRawPtr() }
}

impl Tagged_InState_SyntheticModule_1 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module_InState_SyntheticModule_1 { self.ToRawPtr() }
}

impl Tagged_Module {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Module { self.ToRawPtr() }
}

impl Tagged_ModuleRequest {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ModuleRequest { self.ToRawPtr() }
}

impl Tagged_MutableBigInt {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut MutableBigInt { self.ToRawPtr() }
}

impl Tagged_Name {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Name { self.ToRawPtr() }
}

impl Tagged_NameDictionary {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut NameDictionary { self.ToRawPtr() }
}

impl Tagged_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut NameToIndexHashTable { self.ToRawPtr() }
}

impl Tagged_NativeContext {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut NativeContext { self.ToRawPtr() }
}

impl Tagged_NormalizedMapCache {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut NormalizedMapCache { self.ToRawPtr() }
}

impl Tagged_Null {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Null { self.ToRawPtr() }
}

impl Tagged_NumberDictionary {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut NumberDictionary { self.ToRawPtr() }
}

impl Tagged_ObjectBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ObjectBoilerplateDescription { self.ToRawPtr() }
}

impl Tagged_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ObjectHashSet { self.ToRawPtr() }
}

impl Tagged_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ObjectHashTable { self.ToRawPtr() }
}

impl Tagged_ObjectTemplateInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ObjectTemplateInfo { self.ToRawPtr() }
}

impl Tagged_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ObjectTwoHashTable { self.ToRawPtr() }
}

impl Tagged_Oddball {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Oddball { self.ToRawPtr() }
}

impl Tagged_OnHeapBasicBlockProfilerData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut OnHeapBasicBlockProfilerData { self.ToRawPtr() }
}

impl Tagged_OptimizedOut {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut OptimizedOut { self.ToRawPtr() }
}

impl Tagged_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut OrderedHashMap { self.ToRawPtr() }
}

impl Tagged_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut OrderedHashSet { self.ToRawPtr() }
}

impl Tagged_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut OrderedNameDictionary { self.ToRawPtr() }
}

impl Tagged_PodArray_pair_i32_i32 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PodArray_pair_i32_i32 { self.ToRawPtr() }
}

impl Tagged_PodArray_State {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PodArray_State { self.ToRawPtr() }
}

impl Tagged_PreparseData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PreparseData { self.ToRawPtr() }
}

impl Tagged_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PrimitiveHeapObject { self.ToRawPtr() }
}

impl Tagged_PromiseCapability {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PromiseCapability { self.ToRawPtr() }
}

impl Tagged_PromiseFulfillReactionJobTask {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PromiseFulfillReactionJobTask { self.ToRawPtr() }
}

impl Tagged_PromiseHole {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PromiseHole { self.ToRawPtr() }
}

impl Tagged_PromiseReaction {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PromiseReaction { self.ToRawPtr() }
}

impl Tagged_PromiseReactionJobTask {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PromiseReactionJobTask { self.ToRawPtr() }
}

impl Tagged_PromiseRejectReactionJobTask {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PromiseRejectReactionJobTask { self.ToRawPtr() }
}

impl Tagged_PromiseResolveThenableJobTask {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PromiseResolveThenableJobTask { self.ToRawPtr() }
}

impl Tagged_PropertyArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PropertyArray { self.ToRawPtr() }
}

impl Tagged_PropertyCell {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PropertyCell { self.ToRawPtr() }
}

impl Tagged_PropertyCellHole {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PropertyCellHole { self.ToRawPtr() }
}

impl Tagged_PropertyDescriptorObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PropertyDescriptorObject { self.ToRawPtr() }
}

impl Tagged_ProtectedFixedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ProtectedFixedArray { self.ToRawPtr() }
}

impl Tagged_ProtectedWeakFixedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ProtectedWeakFixedArray { self.ToRawPtr() }
}

impl Tagged_PrototypeInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PrototypeInfo { self.ToRawPtr() }
}

impl Tagged_PrototypeSharedClosureInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut PrototypeSharedClosureInfo { self.ToRawPtr() }
}

impl Tagged_RegExpBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut RegExpBoilerplateDescription { self.ToRawPtr() }
}

impl Tagged_RegExpData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut RegExpData { self.ToRawPtr() }
}

impl Tagged_RegExpDataWrapper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut RegExpDataWrapper { self.ToRawPtr() }
}

impl Tagged_RegExpMatchInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut RegExpMatchInfo { self.ToRawPtr() }
}

impl Tagged_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut RegisteredSymbolTable { self.ToRawPtr() }
}

impl Tagged_ScopeInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ScopeInfo { self.ToRawPtr() }
}

impl Tagged_Script {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Script { self.ToRawPtr() }
}

impl Tagged_ScriptContextTable {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ScriptContextTable { self.ToRawPtr() }
}

impl Tagged_ScriptOrModule {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ScriptOrModule { self.ToRawPtr() }
}

impl Tagged_SelfReferenceMarker {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SelfReferenceMarker { self.ToRawPtr() }
}

impl Tagged_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SeqOneByteString { self.ToRawPtr() }
}

impl Tagged_SeqString {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SeqString { self.ToRawPtr() }
}

impl Tagged_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SeqTwoByteString { self.ToRawPtr() }
}

impl Tagged_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SharedFunctionInfo { self.ToRawPtr() }
}

impl Tagged_SharedFunctionInfoWrapper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SharedFunctionInfoWrapper { self.ToRawPtr() }
}

impl Tagged_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SimpleNameDictionary { self.ToRawPtr() }
}

impl Tagged_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SimpleNumberDictionary { self.ToRawPtr() }
}

impl Tagged_SlicedString {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SlicedString { self.ToRawPtr() }
}

impl Tagged_SloppyArgumentsElements {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SloppyArgumentsElements { self.ToRawPtr() }
}

impl Tagged_SmallOrderedHashMap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SmallOrderedHashMap { self.ToRawPtr() }
}

impl Tagged_SmallOrderedHashSet {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SmallOrderedHashSet { self.ToRawPtr() }
}

impl Tagged_d1dd {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SmallOrderedHashTableImpl_SmallOrderedHashMap { self.ToRawPtr() }
}

impl Tagged_4012 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SmallOrderedHashTableImpl_SmallOrderedHashSet { self.ToRawPtr() }
}

impl Tagged_69de {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary { self.ToRawPtr() }
}

impl Tagged_SmallOrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SmallOrderedNameDictionary { self.ToRawPtr() }
}

impl Tagged_SmiStringCache {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SmiStringCache { self.ToRawPtr() }
}

impl Tagged_SortState {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SortState { self.ToRawPtr() }
}

impl Tagged_SourceTextModule {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SourceTextModule { self.ToRawPtr() }
}

impl Tagged_SourceTextModuleInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SourceTextModuleInfo { self.ToRawPtr() }
}

impl Tagged_SourceTextModuleInfoEntry {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SourceTextModuleInfoEntry { self.ToRawPtr() }
}

impl Tagged_StackFrameInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut StackFrameInfo { self.ToRawPtr() }
}

impl Tagged_StackTraceInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut StackTraceInfo { self.ToRawPtr() }
}

impl Tagged_StaleRegister {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut StaleRegister { self.ToRawPtr() }
}

impl Tagged_StoreHandler {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut StoreHandler { self.ToRawPtr() }
}

impl Tagged_String_ {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut String_ { self.ToRawPtr() }
}

impl Tagged_StringSet {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut StringSet { self.ToRawPtr() }
}

impl Tagged_Struct {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Struct { self.ToRawPtr() }
}

impl Tagged_SwissNameDictionary {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SwissNameDictionary { self.ToRawPtr() }
}

impl Tagged_Symbol {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Symbol { self.ToRawPtr() }
}

impl Tagged_SyntheticModule {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut SyntheticModule { self.ToRawPtr() }
}

impl Tagged_TdzHole {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TdzHole { self.ToRawPtr() }
}

impl Tagged_TemplateInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TemplateInfo { self.ToRawPtr() }
}

impl Tagged_TemplateInfoWithProperties {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TemplateInfoWithProperties { self.ToRawPtr() }
}

impl Tagged_TemplateLiteralObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TemplateLiteralObject { self.ToRawPtr() }
}

impl Tagged_TemplateObjectDescription {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TemplateObjectDescription { self.ToRawPtr() }
}

impl Tagged_TerminationException {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TerminationException { self.ToRawPtr() }
}

impl Tagged_TheHole {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TheHole { self.ToRawPtr() }
}

impl Tagged_ThinString {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut ThinString { self.ToRawPtr() }
}

impl Tagged_TransitionArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TransitionArray { self.ToRawPtr() }
}

impl Tagged_True {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut True { self.ToRawPtr() }
}

impl Tagged_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedByteArray { self.ToRawPtr() }
}

impl Tagged_TrustedFixedAddressArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedFixedAddressArray { self.ToRawPtr() }
}

impl Tagged_TrustedFixedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedFixedArray { self.ToRawPtr() }
}

impl Tagged_TrustedFixedArrayBase {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedFixedArrayBase { self.ToRawPtr() }
}

impl Tagged_TrustedForeign {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedForeign { self.ToRawPtr() }
}

impl Tagged_TrustedManaged_BackingStore {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedManaged_BackingStore { self.ToRawPtr() }
}

impl Tagged_7ba8 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedManaged_WasmDispatchTableData { self.ToRawPtr() }
}

impl Tagged_TrustedManaged_NativeModule {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedManaged_NativeModule { self.ToRawPtr() }
}

impl Tagged_TrustedObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedObject { self.ToRawPtr() }
}

impl Tagged_TrustedPodArray_InliningPosition {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedPodArray_InliningPosition { self.ToRawPtr() }
}

impl Tagged_TrustedPodArray_WireBytesRef {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedPodArray_WireBytesRef { self.ToRawPtr() }
}

impl Tagged_TrustedWeakFixedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedWeakFixedArray { self.ToRawPtr() }
}

impl Tagged_Tuple2 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Tuple2 { self.ToRawPtr() }
}

impl Tagged_TurbofanBitsetType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurbofanBitsetType { self.ToRawPtr() }
}

impl Tagged_TurbofanHeapConstantType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurbofanHeapConstantType { self.ToRawPtr() }
}

impl Tagged_TurbofanOtherNumberConstantType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurbofanOtherNumberConstantType { self.ToRawPtr() }
}

impl Tagged_TurbofanRangeType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurbofanRangeType { self.ToRawPtr() }
}

impl Tagged_TurbofanType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurbofanType { self.ToRawPtr() }
}

impl Tagged_TurbofanUnionType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurbofanUnionType { self.ToRawPtr() }
}

impl Tagged_TurboshaftFloat64RangeType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurboshaftFloat64RangeType { self.ToRawPtr() }
}

impl Tagged_TurboshaftFloat64SetType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurboshaftFloat64SetType { self.ToRawPtr() }
}

impl Tagged_TurboshaftFloat64Type {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurboshaftFloat64Type { self.ToRawPtr() }
}

impl Tagged_TurboshaftType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurboshaftType { self.ToRawPtr() }
}

impl Tagged_TurboshaftWord32RangeType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurboshaftWord32RangeType { self.ToRawPtr() }
}

impl Tagged_TurboshaftWord32SetType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurboshaftWord32SetType { self.ToRawPtr() }
}

impl Tagged_TurboshaftWord32Type {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurboshaftWord32Type { self.ToRawPtr() }
}

impl Tagged_TurboshaftWord64RangeType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurboshaftWord64RangeType { self.ToRawPtr() }
}

impl Tagged_TurboshaftWord64SetType {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurboshaftWord64SetType { self.ToRawPtr() }
}

impl Tagged_TurboshaftWord64Type {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TurboshaftWord64Type { self.ToRawPtr() }
}

impl Tagged_Uint8JSTypedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Uint8JSTypedArray { self.ToRawPtr() }
}

impl Tagged_UncompiledData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut UncompiledData { self.ToRawPtr() }
}

impl Tagged_UncompiledDataWithPreparseData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut UncompiledDataWithPreparseData { self.ToRawPtr() }
}

impl Tagged_466b {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut UncompiledDataWithPreparseDataAndJob { self.ToRawPtr() }
}

impl Tagged_b477 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut UncompiledDataWithoutPreparseData { self.ToRawPtr() }
}

impl Tagged_c912 {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut UncompiledDataWithoutPreparseDataWithJob { self.ToRawPtr() }
}

impl Tagged_Undefined {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Undefined { self.ToRawPtr() }
}

impl Tagged_UninitializedHeapNumber {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut UninitializedHeapNumber { self.ToRawPtr() }
}

impl Tagged_UninitializedHole {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut UninitializedHole { self.ToRawPtr() }
}

impl Tagged_WasmArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmArray { self.ToRawPtr() }
}

impl Tagged_WasmCapiFunction {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmCapiFunction { self.ToRawPtr() }
}

impl Tagged_WasmCapiFunctionData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmCapiFunctionData { self.ToRawPtr() }
}

impl Tagged_WasmContinuationObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmContinuationObject { self.ToRawPtr() }
}

impl Tagged_WasmCustomMap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmCustomMap { self.ToRawPtr() }
}

impl Tagged_WasmCustomMapWrapper {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmCustomMapWrapper { self.ToRawPtr() }
}

impl Tagged_WasmDispatchTable {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmDispatchTable { self.ToRawPtr() }
}

impl Tagged_WasmDispatchTableForImports {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmDispatchTableForImports { self.ToRawPtr() }
}

impl Tagged_WasmExceptionPackage {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmExceptionPackage { self.ToRawPtr() }
}

impl Tagged_WasmExceptionTag {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmExceptionTag { self.ToRawPtr() }
}

impl Tagged_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmExportedFunction { self.ToRawPtr() }
}

impl Tagged_WasmExportedFunctionData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmExportedFunctionData { self.ToRawPtr() }
}

impl Tagged_WasmExternalFunction {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmExternalFunction { self.ToRawPtr() }
}

impl Tagged_WasmFastApiCallData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmFastApiCallData { self.ToRawPtr() }
}

impl Tagged_WasmFuncRef {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmFuncRef { self.ToRawPtr() }
}

impl Tagged_WasmFunctionData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmFunctionData { self.ToRawPtr() }
}

impl Tagged_WasmGlobalObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmGlobalObject { self.ToRawPtr() }
}

impl Tagged_WasmImportData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmImportData { self.ToRawPtr() }
}

impl Tagged_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmInstanceObject { self.ToRawPtr() }
}

impl Tagged_WasmInternalFunction {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmInternalFunction { self.ToRawPtr() }
}

impl Tagged_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmMemoryObject { self.ToRawPtr() }
}

impl Tagged_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmModuleObject { self.ToRawPtr() }
}

impl Tagged_WasmNull {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmNull { self.ToRawPtr() }
}

impl Tagged_WasmObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmObject { self.ToRawPtr() }
}

impl Tagged_WasmResumeData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmResumeData { self.ToRawPtr() }
}

impl Tagged_WasmStackObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmStackObject { self.ToRawPtr() }
}

impl Tagged_WasmStringViewIter {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmStringViewIter { self.ToRawPtr() }
}

impl Tagged_WasmStruct {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmStruct { self.ToRawPtr() }
}

impl Tagged_WasmSuspenderObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmSuspenderObject { self.ToRawPtr() }
}

impl Tagged_WasmSuspendingObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmSuspendingObject { self.ToRawPtr() }
}

impl Tagged_WasmTableObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmTableObject { self.ToRawPtr() }
}

impl Tagged_WasmTagObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmTagObject { self.ToRawPtr() }
}

impl Tagged_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmTrustedInstanceData { self.ToRawPtr() }
}

impl Tagged_WasmTypeInfo {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmTypeInfo { self.ToRawPtr() }
}

impl Tagged_WasmValueObject {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WasmValueObject { self.ToRawPtr() }
}

impl Tagged_WeakArrayList {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WeakArrayList { self.ToRawPtr() }
}

impl Tagged_WeakCell {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WeakCell { self.ToRawPtr() }
}

impl Tagged_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WeakFixedArray { self.ToRawPtr() }
}

impl Tagged_WeakHomomorphicFixedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut WeakHomomorphicFixedArray { self.ToRawPtr() }
}

impl Tagged_AbstractCode {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_AccessCheckInfo {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_AccessorInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_AccessorPair {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_AliasedArgumentsEntry {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_AllocationSite {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ArgumentsMarker {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ArrayBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ArrayList {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_AsyncGeneratorRequest {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_AsyncResumeTask {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_AtomRegExpData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_BasicBlockCountersMarker {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_BigInt {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_BigIntBase {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Boolean {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_BreakPoint {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_BreakPointInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ByteArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_BytecodeArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_BytecodeWrapper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CallSiteInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CallableTask {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CallbackTask {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Cell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ClassBoilerplate {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ClassPositions {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ClosureFeedbackCellArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Code {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CodeWrapper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ConsString {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Context {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ContextCell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CoverageInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_Duration {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_Instant {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_PlainDate {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_PlainDateTime {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_PlainMonthDay {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_PlainTime {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_PlainYearMonth {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_ZonedDateTime {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_WasmStreaming {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_CodeCacheForTesting {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_BackingStore {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_d84f {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_99ae {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_PluralRulesInternal {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_NativeModule {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManagedBase {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppHeapExternalObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_DataHandler {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_DebugInfo {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_DebugScriptScopeInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_DeoptimizationData {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_DeoptimizationFrameTranslation {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_DeoptimizationLiteralArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_DependentCode {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_DescriptorArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_DictionaryTemplateInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_DoubleStringCache {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_EmbedderDataArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_EnumCache {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ErrorStackData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ExceptionHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ExposedTrustedObject {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ExtendedMap {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ExternalOneByteString {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ExternalString {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ExternalTwoByteString {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_False {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FeedbackCell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FeedbackVector {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FieldType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_FixedArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FixedArrayExact {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FixedDoubleArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FixedInt32Array {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FixedUInt32Array {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FixedUInt16Array {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ForInEnumeratorHolder {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Foreign {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FreeSpace {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FreshlyAllocatedBigInt {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FunctionTemplateInfo {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_FunctionTemplateRareData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_GcSafeCode {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_HashSeedWrapper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_HashTableHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_HeapNumber {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Hole {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InstructionStream {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InterceptorInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InternalizedString {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InterpreterData {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_IrRegExpData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSAPIObjectWithEmbedderSlots {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSArgumentsObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSArrayBufferView {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSArrayIterator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSAsyncDisposableStack {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSAsyncFromSyncIterator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSAsyncFunctionObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSAsyncGeneratorObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSBoundFunction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSCollator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSCollection {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSCollectionIterator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSCustomElementsObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSDataView {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSDataViewOrRabGsabDataView {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSDate {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSDeferredModuleNamespace {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSDetachedTypedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSDisposableStackBase {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSExternalObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSFinalizationRegistry {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSFunction {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_9a5c {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSFunctionWithPrototype {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSFunctionWithoutPrototype {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSGlobalObject {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSGlobalProxy {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSInterceptorMap {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorConcatHelper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorDropHelper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorFilterHelper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorFlatMapHelper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorHelper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorHelperSimple {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorMapHelper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorResult {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorTakeHelper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorZipHelper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSIteratorZipKeyedHelper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSListFormat {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSLocale {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSMap {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSMapIterator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSMessageObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSModuleNamespace {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSObject {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSObjectWithEmbedderSlots {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSPluralRules {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSPrimitiveWrapper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSPromise {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSProxy {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSRabGsabDataView {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSRawJson {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSRegExp {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSRegExpResultIndices {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSRegExpStringIterator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSSegmentDataObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_e0e9 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSSegmentIterator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSSegmenter {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSSegments {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSSet {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSSetIterator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSShadowRealm {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSSpecialObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSStringIterator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSSyncDisposableStack {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSTemporalDuration {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSTemporalPlainDate {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSTemporalPlainDateTime {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSTemporalPlainMonthDay {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSTemporalPlainTime {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSTemporalPlainYearMonth {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSTypedArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSUint8ArraySetFromResult {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSValidIteratorWrapper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSWeakCollection {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSWeakMap {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSWeakRef {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSWeakSet {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_JSWrappedFunction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_LoadHandler {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Managed_BreakIterator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Managed_Collator {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Managed_DateIntervalFormat {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Managed_ListFormatter {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Managed_Locale {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_2f4e {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Managed_SimpleDateFormat {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Managed_LocalizedNumberFormatter {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_9b98 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Map {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_MegaDomHandler {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Microtask {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_Module_6 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_Module_7 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_Module_5 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_Module_0 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_Module_3 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_Module_1_2 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_Module_1 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_6 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_7 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_4_5 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_4 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_5_6 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_5 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_3_6 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_3 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_419c {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_2 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_d7e1 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_1_2 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SourceTextModule_1 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SyntheticModule_6 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SyntheticModule_4 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SyntheticModule_3 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_b946 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_InState_SyntheticModule_1 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Module {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ModuleRequest {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_MutableBigInt {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Name {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_NameDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_NativeContext {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_NormalizedMapCache {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Null {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_NumberDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ObjectBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ObjectTemplateInfo {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Oddball {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_OnHeapBasicBlockProfilerData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_OptimizedOut {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PodArray_pair_i32_i32 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PodArray_State {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PreparseData {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PromiseCapability {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PromiseFulfillReactionJobTask {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PromiseHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PromiseReaction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PromiseReactionJobTask {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PromiseRejectReactionJobTask {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PromiseResolveThenableJobTask {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PropertyArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PropertyCell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PropertyCellHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PropertyDescriptorObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ProtectedFixedArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ProtectedWeakFixedArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PrototypeInfo {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_PrototypeSharedClosureInfo {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_RegExpBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_RegExpData {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_RegExpDataWrapper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_RegExpMatchInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Script {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ScriptContextTable {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ScriptOrModule {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SelfReferenceMarker {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SeqString {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SharedFunctionInfoWrapper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SlicedString {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SloppyArgumentsElements {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SmallOrderedHashMap {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SmallOrderedHashSet {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SmallOrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SmiStringCache {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SortState {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SourceTextModule {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SourceTextModuleInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SourceTextModuleInfoEntry {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_StackFrameInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_StackTraceInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_StaleRegister {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_StoreHandler {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_String_ {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_StringSet {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Struct {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SwissNameDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Symbol {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_SyntheticModule {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TdzHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TemplateInfo {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TemplateInfoWithProperties {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TemplateLiteralObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TemplateObjectDescription {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TerminationException {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TheHole {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_ThinString {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TransitionArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_True {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedFixedAddressArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedFixedArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedFixedArrayBase {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedForeign {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedManaged_BackingStore {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_7ba8 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedManaged_NativeModule {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedObject {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedPodArray_InliningPosition {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedPodArray_WireBytesRef {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedWeakFixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Tuple2 {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurbofanBitsetType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurbofanHeapConstantType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurbofanOtherNumberConstantType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurbofanRangeType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurbofanType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurbofanUnionType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurboshaftFloat64RangeType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurboshaftFloat64SetType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurboshaftFloat64Type {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurboshaftType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurboshaftWord32RangeType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurboshaftWord32SetType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurboshaftWord32Type {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurboshaftWord64RangeType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurboshaftWord64SetType {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TurboshaftWord64Type {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Uint8JSTypedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_UncompiledData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_UncompiledDataWithPreparseData {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_466b {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_b477 {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_c912 {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_UninitializedHeapNumber {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_UninitializedHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmCapiFunction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmCapiFunctionData {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmContinuationObject {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmCustomMap {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmCustomMapWrapper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmDispatchTable {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmDispatchTableForImports {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmExceptionPackage {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmExceptionTag {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmExportedFunctionData {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmExternalFunction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmFastApiCallData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmFuncRef {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmFunctionData {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmGlobalObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmImportData {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmInternalFunction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmNull {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmResumeData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmStackObject {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmStringViewIter {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmStruct {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmSuspenderObject {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmSuspendingObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmTableObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmTagObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmTypeInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WasmValueObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WeakArrayList {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WeakCell {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_WeakHomomorphicFixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_AbstractCode {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut AbstractCode {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut AbstractCode
    }
}

impl Tagged_AccessCheckInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut AccessCheckInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut AccessCheckInfo
    }
}

impl Tagged_AccessorInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut AccessorInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut AccessorInfo
    }
}

impl Tagged_AccessorPair {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut AccessorPair {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut AccessorPair
    }
}

impl Tagged_AliasedArgumentsEntry {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut AliasedArgumentsEntry {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut AliasedArgumentsEntry
    }
}

impl Tagged_AllocationSite {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut AllocationSite {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut AllocationSite
    }
}

impl Tagged_ArgumentsMarker {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ArgumentsMarker {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ArgumentsMarker
    }
}

impl Tagged_ArrayBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ArrayBoilerplateDescription {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ArrayBoilerplateDescription
    }
}

impl Tagged_ArrayList {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ArrayList {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ArrayList
    }
}

impl Tagged_AsyncGeneratorRequest {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut AsyncGeneratorRequest {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut AsyncGeneratorRequest
    }
}

impl Tagged_AsyncResumeTask {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut AsyncResumeTask {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut AsyncResumeTask
    }
}

impl Tagged_AtomRegExpData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut AtomRegExpData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut AtomRegExpData
    }
}

impl Tagged_BasicBlockCountersMarker {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut BasicBlockCountersMarker {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut BasicBlockCountersMarker
    }
}

impl Tagged_BigInt {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut BigInt {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut BigInt
    }
}

impl Tagged_BigIntBase {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut BigIntBase {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut BigIntBase
    }
}

impl Tagged_Boolean {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Boolean {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Boolean
    }
}

impl Tagged_BreakPoint {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut BreakPoint {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut BreakPoint
    }
}

impl Tagged_BreakPointInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut BreakPointInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut BreakPointInfo
    }
}

impl Tagged_ByteArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ByteArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ByteArray
    }
}

impl Tagged_BytecodeArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut BytecodeArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut BytecodeArray
    }
}

impl Tagged_BytecodeWrapper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut BytecodeWrapper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut BytecodeWrapper
    }
}

impl Tagged_CallSiteInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CallSiteInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CallSiteInfo
    }
}

impl Tagged_CallableTask {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CallableTask {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CallableTask
    }
}

impl Tagged_CallbackTask {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CallbackTask {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CallbackTask
    }
}

impl Tagged_Cell {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Cell {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Cell
    }
}

impl Tagged_ClassBoilerplate {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ClassBoilerplate {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ClassBoilerplate
    }
}

impl Tagged_ClassPositions {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ClassPositions {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ClassPositions
    }
}

impl Tagged_ClosureFeedbackCellArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ClosureFeedbackCellArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ClosureFeedbackCellArray
    }
}

impl Tagged_Code {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Code {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Code
    }
}

impl Tagged_CodeWrapper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CodeWrapper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CodeWrapper
    }
}

impl Tagged_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CompilationCacheTable {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CompilationCacheTable
    }
}

impl Tagged_ConsString {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ConsString {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ConsString
    }
}

impl Tagged_Context {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Context {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Context
    }
}

impl Tagged_ContextCell {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ContextCell {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ContextCell
    }
}

impl Tagged_CoverageInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CoverageInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CoverageInfo
    }
}

impl Tagged_CppGCManaged_Duration {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_Duration {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_Duration
    }
}

impl Tagged_CppGCManaged_Instant {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_Instant {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_Instant
    }
}

impl Tagged_CppGCManaged_PlainDate {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_PlainDate {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_PlainDate
    }
}

impl Tagged_CppGCManaged_PlainDateTime {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_PlainDateTime {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_PlainDateTime
    }
}

impl Tagged_CppGCManaged_PlainMonthDay {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_PlainMonthDay {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_PlainMonthDay
    }
}

impl Tagged_CppGCManaged_PlainTime {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_PlainTime {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_PlainTime
    }
}

impl Tagged_CppGCManaged_PlainYearMonth {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_PlainYearMonth {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_PlainYearMonth
    }
}

impl Tagged_CppGCManaged_ZonedDateTime {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_ZonedDateTime {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_ZonedDateTime
    }
}

impl Tagged_CppGCManaged_WasmStreaming {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_WasmStreaming {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_WasmStreaming
    }
}

impl Tagged_CppGCManaged_CodeCacheForTesting {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_CodeCacheForTesting {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_CodeCacheForTesting
    }
}

impl Tagged_CppGCManaged_BackingStore {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_BackingStore {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_BackingStore
    }
}

impl Tagged_d84f {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_DisplayNamesInternal {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_DisplayNamesInternal
    }
}

impl Tagged_99ae {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_IcuBreakIteratorWithText {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_IcuBreakIteratorWithText
    }
}

impl Tagged_CppGCManaged_PluralRulesInternal {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_PluralRulesInternal {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_PluralRulesInternal
    }
}

impl Tagged_CppGCManaged_NativeModule {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_NativeModule {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_NativeModule
    }
}

impl Tagged_CppGCManagedBase {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManagedBase {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManagedBase
    }
}

impl Tagged_CppHeapExternalObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppHeapExternalObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppHeapExternalObject
    }
}

impl Tagged_DataHandler {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut DataHandler {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut DataHandler
    }
}

impl Tagged_DebugInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut DebugInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut DebugInfo
    }
}

impl Tagged_DebugScriptScopeInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut DebugScriptScopeInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut DebugScriptScopeInfo
    }
}

impl Tagged_DeoptimizationData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut DeoptimizationData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut DeoptimizationData
    }
}

impl Tagged_DeoptimizationFrameTranslation {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut DeoptimizationFrameTranslation {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut DeoptimizationFrameTranslation
    }
}

impl Tagged_DeoptimizationLiteralArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut DeoptimizationLiteralArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut DeoptimizationLiteralArray
    }
}

impl Tagged_DependentCode {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut DependentCode {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut DependentCode
    }
}

impl Tagged_DescriptorArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut DescriptorArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut DescriptorArray
    }
}

impl Tagged_DictionaryTemplateInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut DictionaryTemplateInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut DictionaryTemplateInfo
    }
}

impl Tagged_DoubleStringCache {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut DoubleStringCache {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut DoubleStringCache
    }
}

impl Tagged_EmbedderDataArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut EmbedderDataArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut EmbedderDataArray
    }
}

impl Tagged_EnumCache {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut EnumCache {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut EnumCache
    }
}

impl Tagged_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut EphemeronHashTable {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut EphemeronHashTable
    }
}

impl Tagged_ErrorStackData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ErrorStackData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ErrorStackData
    }
}

impl Tagged_ExceptionHole {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ExceptionHole {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ExceptionHole
    }
}

impl Tagged_ExposedTrustedObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ExposedTrustedObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ExposedTrustedObject
    }
}

impl Tagged_ExtendedMap {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ExtendedMap {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ExtendedMap
    }
}

impl Tagged_ExternalOneByteString {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ExternalOneByteString {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ExternalOneByteString
    }
}

impl Tagged_ExternalString {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ExternalString {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ExternalString
    }
}

impl Tagged_ExternalTwoByteString {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ExternalTwoByteString {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ExternalTwoByteString
    }
}

impl Tagged_False {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut False {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut False
    }
}

impl Tagged_FeedbackCell {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FeedbackCell {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FeedbackCell
    }
}

impl Tagged_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FeedbackMetadata {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FeedbackMetadata
    }
}

impl Tagged_FeedbackVector {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FeedbackVector {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FeedbackVector
    }
}

impl Tagged_FixedArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FixedArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FixedArray
    }
}

impl Tagged_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FixedArrayBase {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FixedArrayBase
    }
}

impl Tagged_FixedArrayExact {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FixedArrayExact {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FixedArrayExact
    }
}

impl Tagged_FixedDoubleArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FixedDoubleArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FixedDoubleArray
    }
}

impl Tagged_FixedInt32Array {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FixedInt32Array {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FixedInt32Array
    }
}

impl Tagged_FixedUInt32Array {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FixedUInt32Array {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FixedUInt32Array
    }
}

impl Tagged_FixedUInt16Array {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FixedUInt16Array {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FixedUInt16Array
    }
}

impl Tagged_ForInEnumeratorHolder {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ForInEnumeratorHolder {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ForInEnumeratorHolder
    }
}

impl Tagged_Foreign {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Foreign {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Foreign
    }
}

impl Tagged_FreeSpace {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FreeSpace {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FreeSpace
    }
}

impl Tagged_FunctionTemplateInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FunctionTemplateInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FunctionTemplateInfo
    }
}

impl Tagged_FunctionTemplateRareData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut FunctionTemplateRareData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut FunctionTemplateRareData
    }
}

impl Tagged_GcSafeCode {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut GcSafeCode {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut GcSafeCode
    }
}

impl Tagged_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut GlobalDictionary {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut GlobalDictionary
    }
}

impl Tagged_HashSeedWrapper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut HashSeedWrapper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut HashSeedWrapper
    }
}

impl Tagged_HashTableHole {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut HashTableHole {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut HashTableHole
    }
}

impl Tagged_HeapNumber {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut HeapNumber {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut HeapNumber
    }
}

impl Tagged_Hole {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Hole {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Hole
    }
}

impl Tagged_InstructionStream {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut InstructionStream {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut InstructionStream
    }
}

impl Tagged_InterceptorInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut InterceptorInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut InterceptorInfo
    }
}

impl Tagged_InternalizedString {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut InternalizedString {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut InternalizedString
    }
}

impl Tagged_InterpreterData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut InterpreterData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut InterpreterData
    }
}

impl Tagged_IrRegExpData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut IrRegExpData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut IrRegExpData
    }
}

impl Tagged_JSAPIObjectWithEmbedderSlots {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSAPIObjectWithEmbedderSlots {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSAPIObjectWithEmbedderSlots
    }
}

impl Tagged_JSArgumentsObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSArgumentsObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSArgumentsObject
    }
}

impl Tagged_JSArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSArray
    }
}

impl Tagged_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSArrayBuffer {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSArrayBuffer
    }
}

impl Tagged_JSArrayBufferView {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSArrayBufferView {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSArrayBufferView
    }
}

impl Tagged_JSArrayIterator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSArrayIterator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSArrayIterator
    }
}

impl Tagged_JSAsyncDisposableStack {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSAsyncDisposableStack {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSAsyncDisposableStack
    }
}

impl Tagged_JSAsyncFromSyncIterator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSAsyncFromSyncIterator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSAsyncFromSyncIterator
    }
}

impl Tagged_JSAsyncFunctionObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSAsyncFunctionObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSAsyncFunctionObject
    }
}

impl Tagged_JSAsyncGeneratorObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSAsyncGeneratorObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSAsyncGeneratorObject
    }
}

impl Tagged_JSBoundFunction {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSBoundFunction {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSBoundFunction
    }
}

impl Tagged_JSCollator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSCollator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSCollator
    }
}

impl Tagged_JSCollection {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSCollection {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSCollection
    }
}

impl Tagged_JSCollectionIterator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSCollectionIterator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSCollectionIterator
    }
}

impl Tagged_JSCustomElementsObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSCustomElementsObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSCustomElementsObject
    }
}

impl Tagged_JSDataView {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSDataView {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSDataView
    }
}

impl Tagged_JSDataViewOrRabGsabDataView {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSDataViewOrRabGsabDataView {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSDataViewOrRabGsabDataView
    }
}

impl Tagged_JSDate {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSDate {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSDate
    }
}

impl Tagged_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSDateTimeFormat {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSDateTimeFormat
    }
}

impl Tagged_JSDeferredModuleNamespace {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSDeferredModuleNamespace {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSDeferredModuleNamespace
    }
}

impl Tagged_JSDetachedTypedArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSDetachedTypedArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSDetachedTypedArray
    }
}

impl Tagged_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSDisplayNames {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSDisplayNames
    }
}

impl Tagged_JSDisposableStackBase {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSDisposableStackBase {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSDisposableStackBase
    }
}

impl Tagged_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSDurationFormat {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSDurationFormat
    }
}

impl Tagged_JSExternalObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSExternalObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSExternalObject
    }
}

impl Tagged_JSFinalizationRegistry {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSFinalizationRegistry {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSFinalizationRegistry
    }
}

impl Tagged_JSFunction {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSFunction {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSFunction
    }
}

impl Tagged_9a5c {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSFunctionOrBoundFunctionOrWrappedFunction {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSFunctionOrBoundFunctionOrWrappedFunction
    }
}

impl Tagged_JSFunctionWithPrototype {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSFunctionWithPrototype {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSFunctionWithPrototype
    }
}

impl Tagged_JSFunctionWithoutPrototype {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSFunctionWithoutPrototype {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSFunctionWithoutPrototype
    }
}

impl Tagged_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSGeneratorObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSGeneratorObject
    }
}

impl Tagged_JSGlobalObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSGlobalObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSGlobalObject
    }
}

impl Tagged_JSGlobalProxy {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSGlobalProxy {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSGlobalProxy
    }
}

impl Tagged_JSInterceptorMap {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSInterceptorMap {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSInterceptorMap
    }
}

impl Tagged_JSIteratorConcatHelper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorConcatHelper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorConcatHelper
    }
}

impl Tagged_JSIteratorDropHelper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorDropHelper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorDropHelper
    }
}

impl Tagged_JSIteratorFilterHelper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorFilterHelper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorFilterHelper
    }
}

impl Tagged_JSIteratorFlatMapHelper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorFlatMapHelper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorFlatMapHelper
    }
}

impl Tagged_JSIteratorHelper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorHelper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorHelper
    }
}

impl Tagged_JSIteratorHelperSimple {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorHelperSimple {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorHelperSimple
    }
}

impl Tagged_JSIteratorMapHelper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorMapHelper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorMapHelper
    }
}

impl Tagged_JSIteratorResult {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorResult {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorResult
    }
}

impl Tagged_JSIteratorTakeHelper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorTakeHelper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorTakeHelper
    }
}

impl Tagged_JSIteratorZipHelper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorZipHelper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorZipHelper
    }
}

impl Tagged_JSIteratorZipKeyedHelper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSIteratorZipKeyedHelper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSIteratorZipKeyedHelper
    }
}

impl Tagged_JSListFormat {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSListFormat {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSListFormat
    }
}

impl Tagged_JSLocale {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSLocale {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSLocale
    }
}

impl Tagged_JSMap {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSMap {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSMap
    }
}

impl Tagged_JSMapIterator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSMapIterator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSMapIterator
    }
}

impl Tagged_JSMessageObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSMessageObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSMessageObject
    }
}

impl Tagged_JSModuleNamespace {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSModuleNamespace {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSModuleNamespace
    }
}

impl Tagged_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSNumberFormat {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSNumberFormat
    }
}

impl Tagged_JSObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSObject
    }
}

impl Tagged_JSObjectWithEmbedderSlots {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSObjectWithEmbedderSlots {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSObjectWithEmbedderSlots
    }
}

impl Tagged_JSPluralRules {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSPluralRules {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSPluralRules
    }
}

impl Tagged_JSPrimitiveWrapper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSPrimitiveWrapper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSPrimitiveWrapper
    }
}

impl Tagged_JSPromise {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSPromise {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSPromise
    }
}

impl Tagged_JSProxy {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSProxy {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSProxy
    }
}

impl Tagged_JSRabGsabDataView {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSRabGsabDataView {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSRabGsabDataView
    }
}

impl Tagged_JSRawJson {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSRawJson {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSRawJson
    }
}

impl Tagged_JSReceiver {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSReceiver {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSReceiver
    }
}

impl Tagged_JSRegExp {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSRegExp {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSRegExp
    }
}

impl Tagged_JSRegExpResultIndices {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSRegExpResultIndices {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSRegExpResultIndices
    }
}

impl Tagged_JSRegExpStringIterator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSRegExpStringIterator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSRegExpStringIterator
    }
}

impl Tagged_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSRelativeTimeFormat {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSRelativeTimeFormat
    }
}

impl Tagged_JSSegmentDataObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSSegmentDataObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSSegmentDataObject
    }
}

impl Tagged_e0e9 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSSegmentDataObjectWithIsWordLike {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSSegmentDataObjectWithIsWordLike
    }
}

impl Tagged_JSSegmentIterator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSSegmentIterator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSSegmentIterator
    }
}

impl Tagged_JSSegmenter {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSSegmenter {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSSegmenter
    }
}

impl Tagged_JSSegments {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSSegments {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSSegments
    }
}

impl Tagged_JSSet {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSSet {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSSet
    }
}

impl Tagged_JSSetIterator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSSetIterator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSSetIterator
    }
}

impl Tagged_JSShadowRealm {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSShadowRealm {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSShadowRealm
    }
}

impl Tagged_JSSpecialObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSSpecialObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSSpecialObject
    }
}

impl Tagged_JSStringIterator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSStringIterator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSStringIterator
    }
}

impl Tagged_JSSyncDisposableStack {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSSyncDisposableStack {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSSyncDisposableStack
    }
}

impl Tagged_JSTemporalDuration {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSTemporalDuration {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSTemporalDuration
    }
}

impl Tagged_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSTemporalInstant {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSTemporalInstant
    }
}

impl Tagged_JSTemporalPlainDate {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSTemporalPlainDate {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSTemporalPlainDate
    }
}

impl Tagged_JSTemporalPlainDateTime {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSTemporalPlainDateTime {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSTemporalPlainDateTime
    }
}

impl Tagged_JSTemporalPlainMonthDay {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSTemporalPlainMonthDay {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSTemporalPlainMonthDay
    }
}

impl Tagged_JSTemporalPlainTime {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSTemporalPlainTime {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSTemporalPlainTime
    }
}

impl Tagged_JSTemporalPlainYearMonth {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSTemporalPlainYearMonth {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSTemporalPlainYearMonth
    }
}

impl Tagged_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSTemporalZonedDateTime {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSTemporalZonedDateTime
    }
}

impl Tagged_JSTypedArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSTypedArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSTypedArray
    }
}

impl Tagged_JSUint8ArraySetFromResult {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSUint8ArraySetFromResult {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSUint8ArraySetFromResult
    }
}

impl Tagged_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSV8BreakIterator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSV8BreakIterator
    }
}

impl Tagged_JSValidIteratorWrapper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSValidIteratorWrapper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSValidIteratorWrapper
    }
}

impl Tagged_JSWeakCollection {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSWeakCollection {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSWeakCollection
    }
}

impl Tagged_JSWeakMap {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSWeakMap {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSWeakMap
    }
}

impl Tagged_JSWeakRef {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSWeakRef {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSWeakRef
    }
}

impl Tagged_JSWeakSet {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSWeakSet {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSWeakSet
    }
}

impl Tagged_JSWrappedFunction {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut JSWrappedFunction {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut JSWrappedFunction
    }
}

impl Tagged_LoadHandler {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut LoadHandler {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut LoadHandler
    }
}

impl Tagged_Managed_BreakIterator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Managed_BreakIterator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Managed_BreakIterator
    }
}

impl Tagged_Managed_Collator {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Managed_Collator {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Managed_Collator
    }
}

impl Tagged_Managed_DateIntervalFormat {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Managed_DateIntervalFormat {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Managed_DateIntervalFormat
    }
}

impl Tagged_Managed_ListFormatter {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Managed_ListFormatter {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Managed_ListFormatter
    }
}

impl Tagged_Managed_Locale {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Managed_Locale {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Managed_Locale
    }
}

impl Tagged_2f4e {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Managed_RelativeDateTimeFormatter {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Managed_RelativeDateTimeFormatter
    }
}

impl Tagged_Managed_SimpleDateFormat {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Managed_SimpleDateFormat {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Managed_SimpleDateFormat
    }
}

impl Tagged_Managed_LocalizedNumberFormatter {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Managed_LocalizedNumberFormatter {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Managed_LocalizedNumberFormatter
    }
}

impl Tagged_9b98 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Managed_FutexManagedObjectWaitList {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Managed_FutexManagedObjectWaitList
    }
}

impl Tagged_Map {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Map {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Map
    }
}

impl Tagged_MegaDomHandler {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut MegaDomHandler {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut MegaDomHandler
    }
}

impl Tagged_Microtask {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Microtask {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Microtask
    }
}

impl Tagged_InState_Module_6 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_Module_6 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_Module_6
    }
}

impl Tagged_InState_Module_7 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_Module_7 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_Module_7
    }
}

impl Tagged_InState_Module_5 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_Module_5 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_Module_5
    }
}

impl Tagged_InState_Module_0 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_Module_0 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_Module_0
    }
}

impl Tagged_InState_Module_3 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_Module_3 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_Module_3
    }
}

impl Tagged_InState_Module_1_2 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_Module_1_2 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_Module_1_2
    }
}

impl Tagged_InState_Module_1 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_Module_1 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_Module_1
    }
}

impl Tagged_InState_SourceTextModule_6 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_6 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_6
    }
}

impl Tagged_InState_SourceTextModule_7 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_7 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_7
    }
}

impl Tagged_InState_SourceTextModule_4_5 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_4_5 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_4_5
    }
}

impl Tagged_InState_SourceTextModule_4 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_4 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_4
    }
}

impl Tagged_InState_SourceTextModule_5_6 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_5_6 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_5_6
    }
}

impl Tagged_InState_SourceTextModule_5 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_5 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_5
    }
}

impl Tagged_InState_SourceTextModule_3_6 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_3_6 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_3_6
    }
}

impl Tagged_InState_SourceTextModule_3 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_3 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_3
    }
}

impl Tagged_419c {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_2_3_4_5_6_7 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_2_3_4_5_6_7
    }
}

impl Tagged_InState_SourceTextModule_2 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_2 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_2
    }
}

impl Tagged_d7e1 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_1_2_3_5_6_7 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_1_2_3_5_6_7
    }
}

impl Tagged_InState_SourceTextModule_1_2 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_1_2 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_1_2
    }
}

impl Tagged_InState_SourceTextModule_1 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SourceTextModule_1 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SourceTextModule_1
    }
}

impl Tagged_InState_SyntheticModule_6 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SyntheticModule_6 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SyntheticModule_6
    }
}

impl Tagged_InState_SyntheticModule_4 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SyntheticModule_4 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SyntheticModule_4
    }
}

impl Tagged_InState_SyntheticModule_3 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SyntheticModule_3 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SyntheticModule_3
    }
}

impl Tagged_b946 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SyntheticModule_1_2_3_5_6_7 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SyntheticModule_1_2_3_5_6_7
    }
}

impl Tagged_InState_SyntheticModule_1 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module_InState_SyntheticModule_1 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module_InState_SyntheticModule_1
    }
}

impl Tagged_Module {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Module {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Module
    }
}

impl Tagged_ModuleRequest {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ModuleRequest {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ModuleRequest
    }
}

impl Tagged_MutableBigInt {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut MutableBigInt {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut MutableBigInt
    }
}

impl Tagged_Name {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Name {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Name
    }
}

impl Tagged_NameDictionary {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut NameDictionary {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut NameDictionary
    }
}

impl Tagged_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut NameToIndexHashTable {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut NameToIndexHashTable
    }
}

impl Tagged_NativeContext {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut NativeContext {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut NativeContext
    }
}

impl Tagged_NormalizedMapCache {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut NormalizedMapCache {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut NormalizedMapCache
    }
}

impl Tagged_Null {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Null {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Null
    }
}

impl Tagged_NumberDictionary {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut NumberDictionary {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut NumberDictionary
    }
}

impl Tagged_ObjectBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ObjectBoilerplateDescription {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ObjectBoilerplateDescription
    }
}

impl Tagged_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ObjectHashSet {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ObjectHashSet
    }
}

impl Tagged_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ObjectHashTable {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ObjectHashTable
    }
}

impl Tagged_ObjectTemplateInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ObjectTemplateInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ObjectTemplateInfo
    }
}

impl Tagged_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ObjectTwoHashTable {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ObjectTwoHashTable
    }
}

impl Tagged_Oddball {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Oddball {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Oddball
    }
}

impl Tagged_OnHeapBasicBlockProfilerData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut OnHeapBasicBlockProfilerData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut OnHeapBasicBlockProfilerData
    }
}

impl Tagged_OptimizedOut {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut OptimizedOut {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut OptimizedOut
    }
}

impl Tagged_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut OrderedHashMap {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut OrderedHashMap
    }
}

impl Tagged_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut OrderedHashSet {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut OrderedHashSet
    }
}

impl Tagged_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut OrderedNameDictionary {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut OrderedNameDictionary
    }
}

impl Tagged_PodArray_pair_i32_i32 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PodArray_pair_i32_i32 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PodArray_pair_i32_i32
    }
}

impl Tagged_PodArray_State {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PodArray_State {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PodArray_State
    }
}

impl Tagged_PreparseData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PreparseData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PreparseData
    }
}

impl Tagged_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PrimitiveHeapObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PrimitiveHeapObject
    }
}

impl Tagged_PromiseCapability {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PromiseCapability {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PromiseCapability
    }
}

impl Tagged_PromiseFulfillReactionJobTask {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PromiseFulfillReactionJobTask {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PromiseFulfillReactionJobTask
    }
}

impl Tagged_PromiseHole {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PromiseHole {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PromiseHole
    }
}

impl Tagged_PromiseReaction {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PromiseReaction {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PromiseReaction
    }
}

impl Tagged_PromiseReactionJobTask {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PromiseReactionJobTask {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PromiseReactionJobTask
    }
}

impl Tagged_PromiseRejectReactionJobTask {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PromiseRejectReactionJobTask {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PromiseRejectReactionJobTask
    }
}

impl Tagged_PromiseResolveThenableJobTask {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PromiseResolveThenableJobTask {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PromiseResolveThenableJobTask
    }
}

impl Tagged_PropertyArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PropertyArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PropertyArray
    }
}

impl Tagged_PropertyCell {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PropertyCell {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PropertyCell
    }
}

impl Tagged_PropertyCellHole {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PropertyCellHole {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PropertyCellHole
    }
}

impl Tagged_PropertyDescriptorObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PropertyDescriptorObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PropertyDescriptorObject
    }
}

impl Tagged_ProtectedFixedArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ProtectedFixedArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ProtectedFixedArray
    }
}

impl Tagged_ProtectedWeakFixedArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ProtectedWeakFixedArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ProtectedWeakFixedArray
    }
}

impl Tagged_PrototypeInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PrototypeInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PrototypeInfo
    }
}

impl Tagged_PrototypeSharedClosureInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut PrototypeSharedClosureInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut PrototypeSharedClosureInfo
    }
}

impl Tagged_RegExpBoilerplateDescription {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut RegExpBoilerplateDescription {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut RegExpBoilerplateDescription
    }
}

impl Tagged_RegExpData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut RegExpData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut RegExpData
    }
}

impl Tagged_RegExpDataWrapper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut RegExpDataWrapper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut RegExpDataWrapper
    }
}

impl Tagged_RegExpMatchInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut RegExpMatchInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut RegExpMatchInfo
    }
}

impl Tagged_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut RegisteredSymbolTable {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut RegisteredSymbolTable
    }
}

impl Tagged_ScopeInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ScopeInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ScopeInfo
    }
}

impl Tagged_Script {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Script {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Script
    }
}

impl Tagged_ScriptContextTable {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ScriptContextTable {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ScriptContextTable
    }
}

impl Tagged_ScriptOrModule {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ScriptOrModule {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ScriptOrModule
    }
}

impl Tagged_SelfReferenceMarker {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SelfReferenceMarker {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SelfReferenceMarker
    }
}

impl Tagged_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SeqOneByteString {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SeqOneByteString
    }
}

impl Tagged_SeqString {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SeqString {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SeqString
    }
}

impl Tagged_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SeqTwoByteString {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SeqTwoByteString
    }
}

impl Tagged_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SharedFunctionInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SharedFunctionInfo
    }
}

impl Tagged_SharedFunctionInfoWrapper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SharedFunctionInfoWrapper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SharedFunctionInfoWrapper
    }
}

impl Tagged_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SimpleNameDictionary {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SimpleNameDictionary
    }
}

impl Tagged_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SimpleNumberDictionary {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SimpleNumberDictionary
    }
}

impl Tagged_SlicedString {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SlicedString {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SlicedString
    }
}

impl Tagged_SloppyArgumentsElements {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SloppyArgumentsElements {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SloppyArgumentsElements
    }
}

impl Tagged_SmallOrderedHashMap {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SmallOrderedHashMap {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SmallOrderedHashMap
    }
}

impl Tagged_SmallOrderedHashSet {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SmallOrderedHashSet {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SmallOrderedHashSet
    }
}

impl Tagged_d1dd {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SmallOrderedHashTableImpl_SmallOrderedHashMap {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SmallOrderedHashTableImpl_SmallOrderedHashMap
    }
}

impl Tagged_4012 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SmallOrderedHashTableImpl_SmallOrderedHashSet {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SmallOrderedHashTableImpl_SmallOrderedHashSet
    }
}

impl Tagged_69de {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize)
            as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary
    }
}

impl Tagged_SmallOrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SmallOrderedNameDictionary {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SmallOrderedNameDictionary
    }
}

impl Tagged_SmiStringCache {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SmiStringCache {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SmiStringCache
    }
}

impl Tagged_SortState {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SortState {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SortState
    }
}

impl Tagged_SourceTextModule {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SourceTextModule {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SourceTextModule
    }
}

impl Tagged_SourceTextModuleInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SourceTextModuleInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SourceTextModuleInfo
    }
}

impl Tagged_SourceTextModuleInfoEntry {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SourceTextModuleInfoEntry {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SourceTextModuleInfoEntry
    }
}

impl Tagged_StackFrameInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut StackFrameInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut StackFrameInfo
    }
}

impl Tagged_StackTraceInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut StackTraceInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut StackTraceInfo
    }
}

impl Tagged_StaleRegister {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut StaleRegister {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut StaleRegister
    }
}

impl Tagged_StoreHandler {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut StoreHandler {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut StoreHandler
    }
}

impl Tagged_String_ {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut String_ {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut String_
    }
}

impl Tagged_StringSet {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut StringSet {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut StringSet
    }
}

impl Tagged_Struct {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Struct {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Struct
    }
}

impl Tagged_SwissNameDictionary {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SwissNameDictionary {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SwissNameDictionary
    }
}

impl Tagged_Symbol {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Symbol {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Symbol
    }
}

impl Tagged_SyntheticModule {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut SyntheticModule {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut SyntheticModule
    }
}

impl Tagged_TdzHole {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TdzHole {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TdzHole
    }
}

impl Tagged_TemplateInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TemplateInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TemplateInfo
    }
}

impl Tagged_TemplateInfoWithProperties {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TemplateInfoWithProperties {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TemplateInfoWithProperties
    }
}

impl Tagged_TemplateLiteralObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TemplateLiteralObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TemplateLiteralObject
    }
}

impl Tagged_TemplateObjectDescription {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TemplateObjectDescription {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TemplateObjectDescription
    }
}

impl Tagged_TerminationException {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TerminationException {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TerminationException
    }
}

impl Tagged_TheHole {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TheHole {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TheHole
    }
}

impl Tagged_ThinString {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut ThinString {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut ThinString
    }
}

impl Tagged_TransitionArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TransitionArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TransitionArray
    }
}

impl Tagged_True {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut True {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut True
    }
}

impl Tagged_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedByteArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedByteArray
    }
}

impl Tagged_TrustedFixedAddressArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedFixedAddressArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedFixedAddressArray
    }
}

impl Tagged_TrustedFixedArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedFixedArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedFixedArray
    }
}

impl Tagged_TrustedFixedArrayBase {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedFixedArrayBase {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedFixedArrayBase
    }
}

impl Tagged_TrustedForeign {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedForeign {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedForeign
    }
}

impl Tagged_TrustedManaged_BackingStore {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedManaged_BackingStore {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedManaged_BackingStore
    }
}

impl Tagged_7ba8 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedManaged_WasmDispatchTableData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedManaged_WasmDispatchTableData
    }
}

impl Tagged_TrustedManaged_NativeModule {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedManaged_NativeModule {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedManaged_NativeModule
    }
}

impl Tagged_TrustedObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedObject
    }
}

impl Tagged_TrustedPodArray_InliningPosition {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedPodArray_InliningPosition {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedPodArray_InliningPosition
    }
}

impl Tagged_TrustedPodArray_WireBytesRef {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedPodArray_WireBytesRef {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedPodArray_WireBytesRef
    }
}

impl Tagged_TrustedWeakFixedArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedWeakFixedArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedWeakFixedArray
    }
}

impl Tagged_Tuple2 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Tuple2 {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Tuple2
    }
}

impl Tagged_TurbofanBitsetType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurbofanBitsetType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurbofanBitsetType
    }
}

impl Tagged_TurbofanHeapConstantType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurbofanHeapConstantType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurbofanHeapConstantType
    }
}

impl Tagged_TurbofanOtherNumberConstantType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurbofanOtherNumberConstantType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurbofanOtherNumberConstantType
    }
}

impl Tagged_TurbofanRangeType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurbofanRangeType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurbofanRangeType
    }
}

impl Tagged_TurbofanType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurbofanType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurbofanType
    }
}

impl Tagged_TurbofanUnionType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurbofanUnionType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurbofanUnionType
    }
}

impl Tagged_TurboshaftFloat64RangeType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurboshaftFloat64RangeType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurboshaftFloat64RangeType
    }
}

impl Tagged_TurboshaftFloat64SetType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurboshaftFloat64SetType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurboshaftFloat64SetType
    }
}

impl Tagged_TurboshaftFloat64Type {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurboshaftFloat64Type {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurboshaftFloat64Type
    }
}

impl Tagged_TurboshaftType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurboshaftType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurboshaftType
    }
}

impl Tagged_TurboshaftWord32RangeType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurboshaftWord32RangeType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurboshaftWord32RangeType
    }
}

impl Tagged_TurboshaftWord32SetType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurboshaftWord32SetType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurboshaftWord32SetType
    }
}

impl Tagged_TurboshaftWord32Type {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurboshaftWord32Type {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurboshaftWord32Type
    }
}

impl Tagged_TurboshaftWord64RangeType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurboshaftWord64RangeType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurboshaftWord64RangeType
    }
}

impl Tagged_TurboshaftWord64SetType {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurboshaftWord64SetType {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurboshaftWord64SetType
    }
}

impl Tagged_TurboshaftWord64Type {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TurboshaftWord64Type {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TurboshaftWord64Type
    }
}

impl Tagged_Uint8JSTypedArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Uint8JSTypedArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Uint8JSTypedArray
    }
}

impl Tagged_UncompiledData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut UncompiledData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut UncompiledData
    }
}

impl Tagged_UncompiledDataWithPreparseData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut UncompiledDataWithPreparseData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut UncompiledDataWithPreparseData
    }
}

impl Tagged_466b {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut UncompiledDataWithPreparseDataAndJob {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut UncompiledDataWithPreparseDataAndJob
    }
}

impl Tagged_b477 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut UncompiledDataWithoutPreparseData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut UncompiledDataWithoutPreparseData
    }
}

impl Tagged_c912 {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut UncompiledDataWithoutPreparseDataWithJob {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut UncompiledDataWithoutPreparseDataWithJob
    }
}

impl Tagged_Undefined {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Undefined {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Undefined
    }
}

impl Tagged_UninitializedHeapNumber {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut UninitializedHeapNumber {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut UninitializedHeapNumber
    }
}

impl Tagged_UninitializedHole {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut UninitializedHole {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut UninitializedHole
    }
}

impl Tagged_WasmArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmArray
    }
}

impl Tagged_WasmCapiFunction {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmCapiFunction {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmCapiFunction
    }
}

impl Tagged_WasmCapiFunctionData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmCapiFunctionData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmCapiFunctionData
    }
}

impl Tagged_WasmContinuationObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmContinuationObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmContinuationObject
    }
}

impl Tagged_WasmCustomMap {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmCustomMap {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmCustomMap
    }
}

impl Tagged_WasmCustomMapWrapper {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmCustomMapWrapper {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmCustomMapWrapper
    }
}

impl Tagged_WasmDispatchTable {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmDispatchTable {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmDispatchTable
    }
}

impl Tagged_WasmDispatchTableForImports {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmDispatchTableForImports {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmDispatchTableForImports
    }
}

impl Tagged_WasmExceptionPackage {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmExceptionPackage {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmExceptionPackage
    }
}

impl Tagged_WasmExceptionTag {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmExceptionTag {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmExceptionTag
    }
}

impl Tagged_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmExportedFunction {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmExportedFunction
    }
}

impl Tagged_WasmExportedFunctionData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmExportedFunctionData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmExportedFunctionData
    }
}

impl Tagged_WasmExternalFunction {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmExternalFunction {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmExternalFunction
    }
}

impl Tagged_WasmFastApiCallData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmFastApiCallData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmFastApiCallData
    }
}

impl Tagged_WasmFuncRef {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmFuncRef {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmFuncRef
    }
}

impl Tagged_WasmFunctionData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmFunctionData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmFunctionData
    }
}

impl Tagged_WasmGlobalObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmGlobalObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmGlobalObject
    }
}

impl Tagged_WasmImportData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmImportData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmImportData
    }
}

impl Tagged_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmInstanceObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmInstanceObject
    }
}

impl Tagged_WasmInternalFunction {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmInternalFunction {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmInternalFunction
    }
}

impl Tagged_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmMemoryObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmMemoryObject
    }
}

impl Tagged_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmModuleObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmModuleObject
    }
}

impl Tagged_WasmNull {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmNull {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmNull
    }
}

impl Tagged_WasmObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmObject
    }
}

impl Tagged_WasmResumeData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmResumeData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmResumeData
    }
}

impl Tagged_WasmStackObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmStackObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmStackObject
    }
}

impl Tagged_WasmStringViewIter {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmStringViewIter {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmStringViewIter
    }
}

impl Tagged_WasmStruct {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmStruct {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmStruct
    }
}

impl Tagged_WasmSuspenderObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmSuspenderObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmSuspenderObject
    }
}

impl Tagged_WasmSuspendingObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmSuspendingObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmSuspendingObject
    }
}

impl Tagged_WasmTableObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmTableObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmTableObject
    }
}

impl Tagged_WasmTagObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmTagObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmTagObject
    }
}

impl Tagged_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmTrustedInstanceData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmTrustedInstanceData
    }
}

impl Tagged_WasmTypeInfo {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmTypeInfo {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmTypeInfo
    }
}

impl Tagged_WasmValueObject {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WasmValueObject {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WasmValueObject
    }
}

impl Tagged_WeakArrayList {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WeakArrayList {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WeakArrayList
    }
}

impl Tagged_WeakCell {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WeakCell {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WeakCell
    }
}

impl Tagged_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WeakFixedArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WeakFixedArray
    }
}

impl Tagged_WeakHomomorphicFixedArray {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut WeakHomomorphicFixedArray {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut WeakHomomorphicFixedArray
    }
}

// Specialized Tagged<T> for read-only references to T, which are known to be
// subclasses of HeapObject in ReadOnlySpace.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_ArgumentsMarker {
    pub base: Tagged_ArgumentsMarker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_eaed {
    pub base: Tagged_ArrayBoilerplateDescription,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_ArrayList {
    pub base: Tagged_ArrayList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_1340 {
    pub base: Tagged_BasicBlockCountersMarker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_Boolean {
    pub base: Tagged_Boolean,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_ByteArray {
    pub base: Tagged_ByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_Cell {
    pub base: Tagged_Cell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ad52 {
    pub base: Tagged_ClosureFeedbackCellArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_ContextCell {
    pub base: Tagged_ContextCell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_DescriptorArray {
    pub base: Tagged_DescriptorArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_EnumCache {
    pub base: Tagged_EnumCache,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_ExceptionHole {
    pub base: Tagged_ExceptionHole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_False {
    pub base: Tagged_False,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_FeedbackCell {
    pub base: Tagged_FeedbackCell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_FeedbackMetadata {
    pub base: Tagged_FeedbackMetadata,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_FixedArray {
    pub base: Tagged_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_HashSeedWrapper {
    pub base: Tagged_HashSeedWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_HashTableHole {
    pub base: Tagged_HashTableHole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_HeapNumber {
    pub base: Tagged_HeapNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_InterceptorInfo {
    pub base: Tagged_InterceptorInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_InternalizedString {
    pub base: Tagged_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_Map {
    pub base: Tagged_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_NameDictionary {
    pub base: Tagged_NameDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_Null {
    pub base: Tagged_Null,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_NumberDictionary {
    pub base: Tagged_NumberDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ba1b {
    pub base: Tagged_ObjectBoilerplateDescription,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_OptimizedOut {
    pub base: Tagged_OptimizedOut,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_OrderedHashMap {
    pub base: Tagged_OrderedHashMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_OrderedHashSet {
    pub base: Tagged_OrderedHashSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_OrderedNameDictionary {
    pub base: Tagged_OrderedNameDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_PromiseHole {
    pub base: Tagged_PromiseHole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_PropertyArray {
    pub base: Tagged_PropertyArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_PropertyCellHole {
    pub base: Tagged_PropertyCellHole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_RegisteredSymbolTable {
    pub base: Tagged_RegisteredSymbolTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_ScopeInfo {
    pub base: Tagged_ScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_SelfReferenceMarker {
    pub base: Tagged_SelfReferenceMarker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_StaleRegister {
    pub base: Tagged_StaleRegister,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_String_ {
    pub base: Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_SwissNameDictionary {
    pub base: Tagged_SwissNameDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_Symbol {
    pub base: Tagged_Symbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_TdzHole {
    pub base: Tagged_TdzHole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_TerminationException {
    pub base: Tagged_TerminationException,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_TheHole {
    pub base: Tagged_TheHole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_True {
    pub base: Tagged_True,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_Undefined {
    pub base: Tagged_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_UninitializedHole {
    pub base: Tagged_UninitializedHole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_WasmNull {
    pub base: Tagged_WasmNull,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_WeakArrayList {
    pub base: Tagged_WeakArrayList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_WeakFixedArray {
    pub base: Tagged_WeakFixedArray,
}

impl Tagged_ReadOnly_Boolean {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_ReadOnly_False(other: Tagged_ReadOnly_False) -> Self {
        Self { base: Tagged_Boolean::new_ReadOnly_False(other) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_True(other: Tagged_ReadOnly_True) -> Self {
        Self { base: Tagged_Boolean::new_ReadOnly_True(other) }
    }
}

impl Tagged_ReadOnly_ArgumentsMarker {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ArgumentsMarker::new(ptr) } }
}

impl Tagged_eaed {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ArrayBoilerplateDescription::new(ptr) } }
}

impl Tagged_ReadOnly_ArrayList {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ArrayList::new(ptr) } }
}

impl Tagged_1340 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_BasicBlockCountersMarker::new(ptr) } }
}

impl Tagged_ReadOnly_ByteArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ByteArray::new_usize(ptr) } }
}

impl Tagged_ReadOnly_Cell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Cell::new(ptr) } }
}

impl Tagged_ad52 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ClosureFeedbackCellArray::new(ptr) } }
}

impl Tagged_ReadOnly_ContextCell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ContextCell::new(ptr) } }
}

impl Tagged_ReadOnly_DescriptorArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_DescriptorArray::new_usize(ptr) } }
}

impl Tagged_ReadOnly_EnumCache {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_EnumCache::new(ptr) } }
}

impl Tagged_ReadOnly_ExceptionHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ExceptionHole::new(ptr) } }
}

impl Tagged_ReadOnly_False {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_False::new(ptr) } }
}

impl Tagged_ReadOnly_FeedbackCell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_FeedbackCell::new(ptr) } }
}

impl Tagged_ReadOnly_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_FeedbackMetadata::new_usize(ptr) } }
}

impl Tagged_ReadOnly_FixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_FixedArray::new_usize(ptr) } }
}

impl Tagged_ReadOnly_HashSeedWrapper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HashSeedWrapper::new(ptr) } }
}

impl Tagged_ReadOnly_HashTableHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HashTableHole::new(ptr) } }
}

impl Tagged_ReadOnly_HeapNumber {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapNumber::new_usize(ptr) } }
}

impl Tagged_ReadOnly_InterceptorInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_InterceptorInfo::new(ptr) } }
}

impl Tagged_ReadOnly_InternalizedString {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_InternalizedString::new_usize(ptr) } }
}

impl Tagged_ReadOnly_Map {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Map::new_usize(ptr) } }
}

impl Tagged_ReadOnly_NameDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_NameDictionary::new(ptr) } }
}

impl Tagged_ReadOnly_Null {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Null::new(ptr) } }
}

impl Tagged_ReadOnly_NumberDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_NumberDictionary::new(ptr) } }
}

impl Tagged_ba1b {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ObjectBoilerplateDescription::new(ptr) } }
}

impl Tagged_ReadOnly_OptimizedOut {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_OptimizedOut::new_usize(ptr) } }
}

impl Tagged_ReadOnly_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_OrderedHashMap::new(ptr) } }
}

impl Tagged_ReadOnly_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_OrderedHashSet::new(ptr) } }
}

impl Tagged_ReadOnly_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_OrderedNameDictionary::new(ptr) } }
}

impl Tagged_ReadOnly_PromiseHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_PromiseHole::new(ptr) } }
}

impl Tagged_ReadOnly_PropertyArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_PropertyArray::new_usize(ptr) } }
}

impl Tagged_ReadOnly_PropertyCellHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_PropertyCellHole::new(ptr) } }
}

impl Tagged_ReadOnly_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_RegisteredSymbolTable::new(ptr) } }
}

impl Tagged_ReadOnly_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ScopeInfo::new_usize(ptr) } }
}

impl Tagged_ReadOnly_SelfReferenceMarker {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_SelfReferenceMarker::new(ptr) } }
}

impl Tagged_ReadOnly_StaleRegister {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_StaleRegister::new(ptr) } }
}

impl Tagged_ReadOnly_String_ {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_String_::new_usize(ptr) } }
}

impl Tagged_ReadOnly_SwissNameDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_SwissNameDictionary::new(ptr) } }
}

impl Tagged_ReadOnly_Symbol {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Symbol::new_usize(ptr) } }
}

impl Tagged_ReadOnly_TdzHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_TdzHole::new(ptr) } }
}

impl Tagged_ReadOnly_TerminationException {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_TerminationException::new(ptr) } }
}

impl Tagged_ReadOnly_TheHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_TheHole::new_usize(ptr) } }
}

impl Tagged_ReadOnly_True {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_True::new(ptr) } }
}

impl Tagged_ReadOnly_Undefined {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Undefined::new(ptr) } }
}

impl Tagged_ReadOnly_UninitializedHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_UninitializedHole::new(ptr) } }
}

impl Tagged_ReadOnly_WasmNull {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_WasmNull::new_usize(ptr) } }
}

impl Tagged_ReadOnly_WeakArrayList {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_WeakArrayList::new_usize(ptr) } }
}

impl Tagged_ReadOnly_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_WeakFixedArray::new_usize(ptr) } }
}

// Specialized Tagged<T> for cleared weak values. This is only used, in
// practice, for conversions from Tagged<ClearedWeakValue> to a
// Tagged<MaybeWeak<T>>, where subtyping rules mean that this works for
// aribitrary T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ClearedWeakValue {
    pub base: TaggedImpl_0_usize,
}

impl Tagged_ClearedWeakValue {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

// Specialized Tagged<T> for weak references to T, which are known to be
// subclasses of HeapObject (Smis can't be weak).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_Code {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_CodeWrapper {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_JSArrayBufferView {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_JSFunction {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_JSGeneratorObject {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_Map {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_NativeContext {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_Null {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_PropertyCell {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_ScopeInfo {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_SharedFunctionInfo {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_WasmMemoryObject {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_WasmTrustedInstanceData {
    pub base: Tagged_Weak_HeapObject,
}

impl Tagged_Weak_Code {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_CodeWrapper {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_JSArrayBufferView {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_JSFunction {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_Map {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_NativeContext {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_Null {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_PropertyCell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

#[inline]
pub unsafe fn MakeWeak_Code(value: Tagged_Code) -> Tagged_Weak_Code {
    Tagged_Weak_Code::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_CodeWrapper(value: Tagged_CodeWrapper) -> Tagged_Weak_CodeWrapper {
    Tagged_Weak_CodeWrapper::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_HeapObject(value: Tagged_HeapObject) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_JSArrayBufferView(value: Tagged_JSArrayBufferView) -> Tagged_Weak_JSArrayBufferView {
    Tagged_Weak_JSArrayBufferView::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_JSFunction(value: Tagged_JSFunction) -> Tagged_Weak_JSFunction {
    Tagged_Weak_JSFunction::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_JSGeneratorObject(value: Tagged_JSGeneratorObject) -> Tagged_Weak_JSGeneratorObject {
    Tagged_Weak_JSGeneratorObject::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_Map(value: Tagged_Map) -> Tagged_Weak_Map {
    Tagged_Weak_Map::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_NativeContext(value: Tagged_NativeContext) -> Tagged_Weak_NativeContext {
    Tagged_Weak_NativeContext::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_PropertyCell(value: Tagged_PropertyCell) -> Tagged_Weak_PropertyCell {
    Tagged_Weak_PropertyCell::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_ReadOnly_Null(value: Tagged_ReadOnly_Null) -> Tagged_Weak_Null {
    Tagged_Weak_Null::new(value.base.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_ScopeInfo(value: Tagged_ScopeInfo) -> Tagged_Weak_ScopeInfo {
    Tagged_Weak_ScopeInfo::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_SharedFunctionInfo(value: Tagged_SharedFunctionInfo) -> Tagged_Weak_SharedFunctionInfo {
    Tagged_Weak_SharedFunctionInfo::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_HeapObjectReference(value: Tagged_HeapObjectReference) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_WasmMemoryObject(value: Tagged_WasmMemoryObject) -> Tagged_Weak_WasmMemoryObject {
    Tagged_Weak_WasmMemoryObject::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_WasmTrustedInstanceData(
    value: Tagged_WasmTrustedInstanceData,
) -> Tagged_Weak_WasmTrustedInstanceData {
    Tagged_Weak_WasmTrustedInstanceData::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeakOrSmi_Object(value: Tagged_Object) -> Tagged_MaybeObject {
    if value.base.IsSmi() {
        return Tagged_MaybeObject::new_usize(value.base.ptr());
    }
    Tagged_MaybeObject::new_usize(value.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeStrong_HeapObject(value: Tagged_HeapObject) -> Tagged_HeapObject {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_HeapObject::new_usize(value.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize)
}

#[inline]
pub unsafe fn MakeStrong_HeapObjectReference(value: Tagged_HeapObjectReference) -> Tagged_HeapObject {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_HeapObject::new_usize(value.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize)
}

#[inline]
pub unsafe fn MakeStrong_Weak_CodeWrapper(value: Tagged_Weak_CodeWrapper) -> Tagged_CodeWrapper {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_CodeWrapper::new(value.base.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize)
}
