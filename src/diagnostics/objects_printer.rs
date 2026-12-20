// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/objects-printer.cc

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::stdout;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{vector_StackTraceDebugDetails, vector_Tagged_Object, vector_Tagged_SharedFunctionInfo};
use crate::lib::ios::{dec, hex};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    extended_map_kind, kAcquireLoad, kMaxSafeInteger, kMinSafeInteger, kRelaxedLoad, op_shl_ExtendedMapKind,
};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::copies::base::macros::RoundDown_4294967296_usize;
use crate::src::debug::debug_wasm_objects::WasmValueObject;
use crate::src::execution::frames::{
    CommonFrame, JavaScriptFrame, JavaScriptFrame_vtable, StackFrame, StackFrameIterator, StackFrameIteratorBase,
    StackFrame_Type, StackFrame_vtable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_utils::GetIsolateFromHeapObject;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler};
use crate::src::numbers::conversions::{DoubleToInteger, IsMinusZero};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::{AliasedArgumentsEntry, JSArgumentsObject, SloppyArgumentsElements};
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{
    Cast_569, Cast_HeapObject_ptr, Is_ExtendedMap, Is_False, Is_JSObject, Is_Null, Is_String_, Is_True, Is_Undefined,
    TrustedCast_HeapObject_ptr, UncheckedCast_543, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_UncheckedCast_T_244_a746d,
    internal_UncheckedCast_Tagged_Object_244_56155,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper, GcSafeCode};
use crate::src::objects::code_kind::CodeKindToString;
use crate::src::objects::compilation_cache_table::CompilationCacheTable;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext, ScriptContextTable};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, CoverageInfo, DebugInfo, DebugScriptScopeInfo, ErrorStackData, StackFrameInfo,
    StackTraceInfo,
};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    GlobalDictionary, NameDictionary, NumberDictionary, SimpleNameDictionary, SimpleNumberDictionary,
};
use crate::src::objects::elements_kind::ElementsKindToString;
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, FixedArrayExact, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TaggedArrayBase_442b, TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray,
    WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, TrustedByteArray};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{
    EphemeronHashTable, NameToIndexHashTable, ObjectHashSet, ObjectHashTable, ObjectTwoHashTable, RegisteredSymbolTable,
};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{HeapObject, IsAccessorPair, IsMap, IsWasmCustomMap_Tagged_HeapObject};
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{IsAnyWasmObjectMap, IsContextMap, IsJSObjectMap, IsTrustedObject_InstanceType};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::{JSArray, JSArrayIterator, TemplateLiteralObject};
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSDataView, JSDataViewOrRabGsabDataView, JSDetachedTypedArray, JSRabGsabDataView,
    JSTypedArray,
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
    JSGlobalObject, JSGlobalProxy, JSMessageObject, JSObject, JSObjectWithEmbedderSlots, JSPrimitiveWrapper,
    JSReceiver, JSSpecialObject, JSStringIterator, JSValidIteratorWrapper,
};
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::js_regexp::{AtomRegExpData, IrRegExpData, JSRegExp, RegExpData, RegExpDataWrapper};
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
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::{ExtendedMap, IsMetaMap, IsMetaMap_HeapObject_ptr, Map, NormalizedMapCache};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{AsyncResumeTask, CallableTask, CallbackTask, Microtask};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module, ScriptOrModule};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::DoubleStringCache;
use crate::src::objects::objects::{
    Brief, Object, OutsideSandboxOrInReadonlySpace, Print, Print_ostream_ref, kVariableSizeSentinel,
    op_shl_InstanceType,
};
use crate::src::objects::oddball::{Boolean, False, Null, Oddball, True, Undefined};
use crate::src::objects::oddball_predicates::{
    IsArgumentsMarker_HeapObject_ptr, IsBasicBlockCountersMarker_HeapObject_ptr, IsExceptionHole_HeapObject_ptr,
    IsHashTableHole_HeapObject_ptr, IsOptimizedOut_HeapObject_ptr, IsPromiseHole_HeapObject_ptr,
    IsPropertyCellHole_HeapObject_ptr, IsSelfReferenceMarker_HeapObject_ptr, IsStaleRegister_HeapObject_ptr,
    IsTdzHole_HeapObject_ptr, IsTerminationException_HeapObject_ptr, IsTheHole_HeapObject_ptr,
    IsUndefined_Tagged_HeapObject, IsUninitializedHole_HeapObject_ptr, IsWasmNull_Tagged_HeapObject,
};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, OrderedNameDictionary, SmallOrderedHashMap, SmallOrderedHashSet,
    SmallOrderedNameDictionary,
};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::promise::{
    PromiseCapability, PromiseFulfillReactionJobTask, PromiseReaction, PromiseReactionJobTask,
    PromiseRejectReactionJobTask, PromiseResolveThenableJobTask,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::property_details::{
    PropertyDetails, PropertyDetails_PrintMode, kInvalidEnumCacheSentinel, property_location,
};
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
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::{Print_1_usize, ShortPrint, ShortPrint_StringStream_ptr, TaggedImpl};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::{
    DictionaryTemplateInfo, FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo, TemplateInfo,
    TemplateInfoWithProperties,
};
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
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
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::GetReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::strings::string_stream::{HeapStringAllocator, StringAllocator, StringStream};
use crate::src::utils::ostreams::{AsHex, StdoutStream, op_shl};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCodeManager};
use crate::src::wasm::wasm_engine::GetWasmCodeManager;
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCapiFunctionData, WasmContinuationObject, WasmCustomMap, WasmCustomMapWrapper, WasmDispatchTable,
    WasmDispatchTableForImports, WasmExceptionPackage, WasmExceptionTag, WasmExportedFunctionData, WasmFastApiCallData,
    WasmFuncRef, WasmFunctionData, WasmGlobalObject, WasmImportData, WasmInstanceObject, WasmInternalFunction,
    WasmMemoryObject, WasmModuleObject, WasmNull, WasmObject, WasmResumeData, WasmStackObject, WasmStringViewIter,
    WasmStruct, WasmSuspenderObject, WasmSuspendingObject, WasmTableObject, WasmTagObject, WasmTrustedInstanceData,
    WasmTypeInfo,
};
use rt::offset_of;

pub static kUnavailableString: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"unavailable"));

pub unsafe fn PrintDouble(os: *mut ostream, val: f64) {
    if IsMinusZero(val) {
        op_shl_char_traits_i8_i8_ptr(os, c"-0.0".as_ptr());
    } else if val == DoubleToInteger(val) && val >= kMinSafeInteger && val <= kMaxSafeInteger {
        // Print integer HeapNumbers in safe integer range with max precision: as
        // 9007199254740991.0 instead of 9.0072e+15
        let i: isize = rt::f64_to_isize(val);
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_isize(os, i), c".0".as_ptr());
    } else if isnan_f64(val) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::__Cr_op_shl_fn_912af(
                ostream::op_shl_usize(
                    ostream::__Cr_op_shl_fn_912af(
                        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_f64(os, val), c" (0x".as_ptr()),
                        Some(hex),
                    ),
                    double_to_uint64(val),
                ),
                Some(dec),
            ),
            c")".as_ptr(),
        );
    } else {
        ostream::op_shl_f64(os, val);
    }
}

impl HeapObject {
    pub unsafe fn Print(this: *mut Self) { Self::Print_Tagged_Object(Tagged_Object::new_HeapObject_ptr(this)); }

    pub unsafe fn Print_Tagged_Object(obj: Tagged_Object) { Print(obj); }

    pub unsafe fn Print_Tagged_Object_ostream_ref(obj: Tagged_Object, os: *mut ostream) { Print_ostream_ref(obj, os); }

    /// Dispatched behavior.
    pub unsafe fn HeapObjectShortPrint(this: *mut Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl(os, &AsHex::Address(Self::ptr(this))), c" ".as_ptr());
        // ShortPrint of various object types (e.g. JSPrimitiveWrapper, Tuple2, Cell,
        // PropertyCell, ContextCell, etc.) recursively calls ShortPrint on nested
        // tagged fields. With in-sandbox memory corruption, an attacker can construct
        // arbitrarily deep chains or cycles of such objects to exhaust the native
        // stack during diagnostic printing. Limit the recursion depth to prevent
        // stack overflows.
        let kMaxShortPrintRecursionDepth: i32 = 4;
        if *HeapObject_HeapObjectShortPrint_recursion_depth.p() >= kMaxShortPrintRecursionDepth {
            op_shl_char_traits_i8_i8_ptr(os, c"<...>".as_ptr());
            return;
        }
        let _recursion_guard = rt::scoped(ScopedModification::<i32>::new(
            HeapObject_HeapObjectShortPrint_recursion_depth.p(),
            (*HeapObject_HeapObjectShortPrint_recursion_depth.p()).wrapping_add(1),
        ));
        if IsWasmNull_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(this)) {
            op_shl_char_traits_i8_i8_ptr(os, c"WasmNull".as_ptr());
            return;
        }
        if Is_String_(this) {
            let mut allocator = HeapStringAllocator::new();
            let _allocator = rt::guard(&raw mut allocator);
            let mut accumulator =
                StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
            String_::StringShortPrint(
                Cast_HeapObject_ptr::<String_>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                &raw mut accumulator,
            );
            op_shl_char_traits_i8_i8_ptr(os, rt::scoped(StringStream::ToCString(&raw const accumulator)).0.get());
            return;
        }
        if Is_JSObject(this) {
            let mut allocator = HeapStringAllocator::new();
            let _allocator_2 = rt::guard(&raw mut allocator);
            let mut accumulator =
                StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
            JSObject::JSObjectShortPrint(
                Cast_HeapObject_ptr::<JSObject>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                &raw mut accumulator,
            );
            op_shl_char_traits_i8_i8_ptr(os, rt::scoped(StringStream::ToCString(&raw const accumulator)).0.get());
            return;
        }
        let instance_type = Map::instance_type(Self::map(this).op_arrow());
        // Skip invalid trusted objects. Technically it'd be fine to still handle
        // them below since we only print the objects, but such an object will
        // quickly lead to out-of-sandbox segfaults and so fuzzers will complain.
        if IsTrustedObject_InstanceType(instance_type)
            && !OutsideSandboxOrInReadonlySpace(Tagged_HeapObject::new_HeapObject_ptr(this))
        {
            op_shl_char_traits_i8_i8_ptr(os, c"<Invalid TrustedObject (outside trusted space)>\n".as_ptr());
            return;
        }
        match instance_type {
            instance_types::MAP_TYPE => {
                let map = Cast_HeapObject_ptr::<Map>(this, SourceLocation::CurrentIfDebug());
                if IsMetaMap(map) {
                    // This is one of the meta maps, print only relevant fields.
                    op_shl_char_traits_i8_i8_ptr(
                        crate::src::objects::objects::op_shl(
                            op_shl_char_traits_i8_i8_ptr(os, c"<MetaMap (".as_ptr()),
                            &Brief::new::<1>(Map::native_context_or_null(map.op_arrow()).base),
                        ),
                        c")>".as_ptr(),
                    );
                } else {
                    if Map::is_extended_map(map.op_arrow()) {
                        op_shl_char_traits_i8_i8_ptr(os, c"<ExtendedMap".as_ptr());
                    } else {
                        op_shl_char_traits_i8_i8_ptr(os, c"<Map".as_ptr());
                    }
                    if Map::instance_size(map.op_arrow()) != kVariableSizeSentinel {
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                                Map::instance_size(map.op_arrow()),
                            ),
                            c"]".as_ptr(),
                        );
                    }
                    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
                    if IsJSObjectMap(map) {
                        op_shl_char_traits_i8_i8_ptr(os, ElementsKindToString(Map::elements_kind(map.op_arrow())));
                    } else {
                        op_shl_InstanceType(os, Map::instance_type(map.op_arrow()));
                    }
                    op_shl_char_traits_i8_i8_ptr(os, c")>".as_ptr());
                }
            }
            instance_types::AWAIT_CONTEXT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<AwaitContext generator= ".as_ptr());
                let mut allocator = HeapStringAllocator::new();
                let _allocator_3 = rt::guard(&raw mut allocator);
                let mut accumulator =
                    StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
                ShortPrint_StringStream_ptr::<1>(
                    Context::extension(
                        Cast_HeapObject_ptr::<Context>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                    )
                    .base,
                    &raw mut accumulator,
                );
                op_shl_char_traits_i8_i8_ptr(os, rt::scoped(StringStream::ToCString(&raw const accumulator)).0.get());
                op_shl_char_traits_i8(os, b'>' as i8);
            }
            instance_types::BLOCK_CONTEXT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<BlockContext[".as_ptr()),
                        Context::length(
                            Cast_HeapObject_ptr::<Context>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::CATCH_CONTEXT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<CatchContext[".as_ptr()),
                        Context::length(
                            Cast_HeapObject_ptr::<Context>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<DebugEvaluateContext[".as_ptr()),
                        Context::length(
                            Cast_HeapObject_ptr::<Context>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::EVAL_CONTEXT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<EvalContext[".as_ptr()),
                        Context::length(
                            Cast_HeapObject_ptr::<Context>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::FUNCTION_CONTEXT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<FunctionContext[".as_ptr()),
                        Context::length(
                            Cast_HeapObject_ptr::<Context>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::MODULE_CONTEXT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<ModuleContext[".as_ptr()),
                        Context::length(
                            Cast_HeapObject_ptr::<Context>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::NATIVE_CONTEXT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<NativeContext[".as_ptr()),
                        Context::length(
                            Cast_HeapObject_ptr::<Context>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::SCRIPT_CONTEXT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<ScriptContext[".as_ptr()),
                        Context::length(
                            Cast_HeapObject_ptr::<Context>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::WITH_CONTEXT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<WithContext[".as_ptr()),
                        Context::length(
                            Cast_HeapObject_ptr::<Context>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<ScriptContextTable[".as_ptr()),
                        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                            &mut TaggedArrayBase_442b::internal_capacity_const_4ef1a(
                                Cast_HeapObject_ptr::<ScriptContextTable>(this, SourceLocation::CurrentIfDebug())
                                    .op_arrow() as *const TaggedArrayBase_442b,
                            ),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::HASH_TABLE_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<HashTable[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<FixedArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::ORDERED_HASH_MAP_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<OrderedHashMap[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<FixedArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::ORDERED_HASH_SET_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<OrderedHashSet[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<FixedArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::ORDERED_NAME_DICTIONARY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<OrderedNameDictionary[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<FixedArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::NAME_DICTIONARY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<NameDictionary[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<FixedArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::SWISS_NAME_DICTIONARY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<SwissNameDictionary[".as_ptr()),
                        SwissNameDictionary::Capacity(
                            Cast_HeapObject_ptr::<SwissNameDictionary>(this, SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::GLOBAL_DICTIONARY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<GlobalDictionary[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<FixedArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::NUMBER_DICTIONARY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<NumberDictionary[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<FixedArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<SimpleNumberDictionary[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<FixedArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::FIXED_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<FixedArray[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<FixedArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<ObjectBoilerplateDescription[".as_ptr()),
                        &<TaggedArrayBase<ObjectBoilerplateDescription, Object>>::internal_capacity_const_fcddd(
                            Cast_HeapObject_ptr::<ObjectBoilerplateDescription>(this, SourceLocation::CurrentIfDebug())
                                .op_arrow()
                                as *const TaggedArrayBase<ObjectBoilerplateDescription, Object>,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::FIXED_DOUBLE_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<FixedDoubleArray[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<FixedDoubleArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::BYTE_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<ByteArray[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<ByteArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::BYTECODE_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<BytecodeArray[".as_ptr()),
                        BytecodeArray::length(TrustedCast_HeapObject_ptr::<BytecodeArray>(this).op_arrow()),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::DESCRIPTOR_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i16(
                        op_shl_char_traits_i8_i8_ptr(os, c"<DescriptorArray[".as_ptr()),
                        DescriptorArray::number_of_descriptors(
                            Cast_HeapObject_ptr::<DescriptorArray>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::WEAK_FIXED_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<WeakFixedArray[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<WeakFixedArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::TRUSTED_FIXED_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<TrustedFixedArray[".as_ptr()),
                        &TrustedFixedArrayBase::length(
                            TrustedCast_HeapObject_ptr::<TrustedFixedArray>(this).op_arrow()
                                as *const TrustedFixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<TrustedWeakFixedArray[".as_ptr()),
                        &TrustedFixedArrayBase::length(
                            TrustedCast_HeapObject_ptr::<TrustedWeakFixedArray>(this).op_arrow()
                                as *const TrustedFixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::PROTECTED_FIXED_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<ProtectedFixedArray[".as_ptr()),
                        &TrustedFixedArrayBase::length(
                            TrustedCast_HeapObject_ptr::<ProtectedFixedArray>(this).op_arrow()
                                as *const TrustedFixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<ProtectedWeakFixedArray[".as_ptr()),
                        &TrustedFixedArrayBase::length(
                            TrustedCast_HeapObject_ptr::<ProtectedWeakFixedArray>(this).op_arrow()
                                as *const TrustedFixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::TRANSITION_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<TransitionArray[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<TransitionArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::PROPERTY_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<PropertyArray[".as_ptr()),
                        &PropertyArray::length(
                            Cast_HeapObject_ptr::<PropertyArray>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::CONTEXT_CELL_TYPE => {
                let cell = Cast_HeapObject_ptr::<ContextCell>(this, SourceLocation::CurrentIfDebug());
                crate::src::objects::contexts::op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c"<ContextCell[".as_ptr()),
                    ContextCell::state(cell.op_arrow()),
                );
                match ContextCell::state(cell.op_arrow()) {
                    ContextCell::kConst | ContextCell::kSmi => {
                        crate::src::objects::objects::op_shl(
                            op_shl_char_traits_i8_i8_ptr(os, c"=".as_ptr()),
                            &Brief::new::<1>(ContextCell::tagged_value(cell.op_arrow()).base.base),
                        );
                    }
                    ContextCell::kInt32 => {
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(os, c"=".as_ptr()),
                            ContextCell::int32_value(cell.op_arrow()),
                        );
                    }
                    ContextCell::kFloat64 => {
                        ostream::op_shl_f64(
                            op_shl_char_traits_i8_i8_ptr(os, c"=".as_ptr()),
                            ContextCell::float64_value(cell.op_arrow()),
                        );
                    }
                    ContextCell::kDetached => {}
                    _ => {}
                }
                op_shl_char_traits_i8_i8_ptr(os, c"]>".as_ptr());
            }
            instance_types::FEEDBACK_CELL_TYPE => {
                let roots = GetReadOnlyRoots();
                op_shl_char_traits_i8_i8_ptr(os, c"<FeedbackCell[".as_ptr());
                if Self::map(this).base.base.op_eq::<1>(roots.no_closures_cell_map().base.base.base) {
                    op_shl_char_traits_i8_i8_ptr(os, c"no feedback".as_ptr());
                } else if Self::map(this).base.base.op_eq::<1>(roots.one_closure_cell_map().base.base.base) {
                    op_shl_char_traits_i8_i8_ptr(os, c"one closure".as_ptr());
                } else if Self::map(this).base.base.op_eq::<1>(roots.many_closures_cell_map().base.base.base) {
                    op_shl_char_traits_i8_i8_ptr(os, c"many closures".as_ptr());
                } else {
                    op_shl_char_traits_i8_i8_ptr(os, c"!!!INVALID MAP!!!".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr(os, c"]>".as_ptr());
            }
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<ClosureFeedbackCellArray[".as_ptr()),
                        &FixedArrayBase::length(
                            Cast_HeapObject_ptr::<ClosureFeedbackCellArray>(this, SourceLocation::CurrentIfDebug())
                                .op_arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::FEEDBACK_VECTOR_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::strong_alias::op_shl::<HeapObjectSizeTag>(
                        op_shl_char_traits_i8_i8_ptr(os, c"<FeedbackVector[".as_ptr()),
                        &FeedbackVector::length(
                            Cast_HeapObject_ptr::<FeedbackVector>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::FREE_SPACE_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<FreeSpace[".as_ptr()),
                        FreeSpace::size(
                            Cast_HeapObject_ptr::<FreeSpace>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                            kRelaxedLoad,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::PREPARSE_DATA_TYPE => {
                let data = Cast_HeapObject_ptr::<PreparseData>(this, SourceLocation::CurrentIfDebug());
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(os, c"<PreparseData[data=".as_ptr()),
                                PreparseData::data_length(data.op_arrow()),
                            ),
                            c" children=".as_ptr(),
                        ),
                        PreparseData::children_length(data.op_arrow()),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
                let data = TrustedCast_HeapObject_ptr::<UncompiledDataWithoutPreparseData>(this);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(os, c"<UncompiledDataWithoutPreparseData (".as_ptr()),
                                UncompiledData::start_position(data.op_arrow() as *const UncompiledData),
                            ),
                            c", ".as_ptr(),
                        ),
                        UncompiledData::end_position(data.op_arrow() as *const UncompiledData),
                    ),
                    c")]>".as_ptr(),
                );
            }
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
                let data = TrustedCast_HeapObject_ptr::<UncompiledDataWithPreparseData>(this);
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::objects::objects::op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        op_shl_char_traits_i8_i8_ptr(os, c"<UncompiledDataWithPreparseData (".as_ptr()),
                                        UncompiledData::start_position(data.op_arrow() as *const UncompiledData),
                                    ),
                                    c", ".as_ptr(),
                                ),
                                UncompiledData::end_position(data.op_arrow() as *const UncompiledData),
                            ),
                            c") preparsed=".as_ptr(),
                        ),
                        &Brief::new::<1>(UncompiledDataWithPreparseData::preparse_data(data.op_arrow()).base.base),
                    ),
                    c">".as_ptr(),
                );
            }
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<UninitializedHeapNumber>".as_ptr());
            }
            instance_types::SHARED_FUNCTION_INFO_TYPE => {
                let shared = Cast_HeapObject_ptr::<SharedFunctionInfo>(this, SourceLocation::CurrentIfDebug());
                let mut debug_name = SharedFunctionInfo::DebugNameCStr(shared.op_arrow());
                let _debug_name = rt::guard(&raw mut debug_name);
                if *debug_name.__Cr_op_index_usize_const_49957(0) != 0 {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os, c"<SharedFunctionInfo ".as_ptr()),
                            debug_name.get(),
                        ),
                        c">".as_ptr(),
                    );
                } else {
                    op_shl_char_traits_i8_i8_ptr(os, c"<SharedFunctionInfo>".as_ptr());
                }
            }
            instance_types::JS_MESSAGE_OBJECT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<JSMessageObject>".as_ptr());
            }
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<PromiseFulfillReactionJobTask".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<PromiseFulfillReactionJobTask>(this, SourceLocation::CurrentIfDebug())
                        .op_arrow() as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<PromiseRejectReactionJobTask".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<PromiseRejectReactionJobTask>(this, SourceLocation::CurrentIfDebug())
                        .op_arrow() as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::ASYNC_RESUME_TASK_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<AsyncResumeTask".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<AsyncResumeTask>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::CALLABLE_TASK_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<CallableTask".as_ptr());
                CallableTask::BriefPrintDetails(
                    Cast_HeapObject_ptr::<CallableTask>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::CALLBACK_TASK_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<CallbackTask".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<CallbackTask>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<PromiseResolveThenableJobTask".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<PromiseResolveThenableJobTask>(this, SourceLocation::CurrentIfDebug())
                        .op_arrow() as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::ACCESS_CHECK_INFO_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<AccessCheckInfo".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<AccessCheckInfo>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::ACCESSOR_PAIR_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<AccessorPair".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<AccessorPair>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<AliasedArgumentsEntry".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<AliasedArgumentsEntry>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<ArrayBoilerplateDescription".as_ptr());
                ArrayBoilerplateDescription::BriefPrintDetails(
                    Cast_HeapObject_ptr::<ArrayBoilerplateDescription>(this, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<AsyncGeneratorRequest".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<AsyncGeneratorRequest>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::BREAK_POINT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<BreakPoint".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<BreakPoint>(this, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::BREAK_POINT_INFO_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<BreakPointInfo".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<BreakPointInfo>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::BYTECODE_WRAPPER_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<BytecodeWrapper".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<BytecodeWrapper>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::CALL_SITE_INFO_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<CallSiteInfo".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<CallSiteInfo>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::CLASS_BOILERPLATE_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<ClassBoilerplate".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<ClassBoilerplate>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::CLASS_POSITIONS_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<ClassPositions".as_ptr());
                ClassPositions::BriefPrintDetails(
                    Cast_HeapObject_ptr::<ClassPositions>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::CODE_WRAPPER_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<CodeWrapper".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<CodeWrapper>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<DebugScriptScopeInfo".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<DebugScriptScopeInfo>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::ENUM_CACHE_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<EnumCache".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<EnumCache>(this, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::ERROR_STACK_DATA_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<ErrorStackData".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<ErrorStackData>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<ForInEnumeratorHolder".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<ForInEnumeratorHolder>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<FunctionTemplateRareData".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<FunctionTemplateRareData>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::MODULE_REQUEST_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<ModuleRequest".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<ModuleRequest>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::PROMISE_CAPABILITY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<PromiseCapability".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<PromiseCapability>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::PROMISE_REACTION_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<PromiseReaction".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<PromiseReaction>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<PropertyDescriptorObject".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<PropertyDescriptorObject>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::PROTOTYPE_INFO_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<PrototypeInfo".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<PrototypeInfo>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<PrototypeSharedClosureInfo".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<PrototypeSharedClosureInfo>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<RegExpBoilerplateDescription".as_ptr());
                RegExpBoilerplateDescription::BriefPrintDetails(
                    Cast_HeapObject_ptr::<RegExpBoilerplateDescription>(this, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::REG_EXP_DATA_WRAPPER_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<RegExpDataWrapper".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<RegExpDataWrapper>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::SCRIPT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<Script".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<Script>(this, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::SCRIPT_OR_MODULE_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<ScriptOrModule".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<ScriptOrModule>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<SourceTextModuleInfoEntry".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<SourceTextModuleInfoEntry>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::STACK_FRAME_INFO_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<StackFrameInfo".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<StackFrameInfo>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::STACK_TRACE_INFO_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<StackTraceInfo".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<StackTraceInfo>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<TemplateObjectDescription".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<TemplateObjectDescription>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::TUPLE2_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<Tuple2".as_ptr());
                Tuple2::BriefPrintDetails(
                    Cast_HeapObject_ptr::<Tuple2>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::WASM_EXCEPTION_TAG_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<WasmExceptionTag".as_ptr());
                Struct::BriefPrintDetails(
                    Cast_HeapObject_ptr::<WasmExceptionTag>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *mut Struct,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::ALLOCATION_SITE_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<AllocationSite>".as_ptr());
            }
            instance_types::SCOPE_INFO_TYPE => {
                let scope = Cast_HeapObject_ptr::<ScopeInfo>(this, SourceLocation::CurrentIfDebug());
                op_shl_char_traits_i8_i8_ptr(os, c"<ScopeInfo".as_ptr());
                if !ScopeInfo::IsEmpty(scope.op_arrow()) {
                    crate::src::objects::scope_info::op_shl(
                        op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()),
                        ScopeInfo::scope_type(scope.op_arrow()),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::CODE_TYPE => {
                let code = TrustedCast_HeapObject_ptr::<Code>(this);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"<Code ".as_ptr()),
                    CodeKindToString(Code::kind(code.op_arrow())),
                );
                if Code::is_builtin(code.op_arrow()) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()),
                        Builtins::name(Code::builtin_id(code.op_arrow())),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::HOLE_TYPE => 'switch: {
                if IsTheHole_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<the_hole_value>".as_ptr());
                    break 'switch;
                }
                if IsPropertyCellHole_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<property_cell_hole_value>".as_ptr());
                    break 'switch;
                }
                if IsHashTableHole_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<hash_table_hole_value>".as_ptr());
                    break 'switch;
                }
                if IsPromiseHole_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<promise_hole_value>".as_ptr());
                    break 'switch;
                }
                if IsTdzHole_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<tdz_hole_value>".as_ptr());
                    break 'switch;
                }
                if IsExceptionHole_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<exception>".as_ptr());
                    break 'switch;
                }
                if IsTerminationException_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<termination_exception>".as_ptr());
                    break 'switch;
                }
                if IsUninitializedHole_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<uninitialized_value>".as_ptr());
                    break 'switch;
                }
                if IsArgumentsMarker_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<arguments_marker>".as_ptr());
                    break 'switch;
                }
                if IsOptimizedOut_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<optimized_out>".as_ptr());
                    break 'switch;
                }
                if IsStaleRegister_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<stale_register>".as_ptr());
                    break 'switch;
                }
                if IsSelfReferenceMarker_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<self_reference_marker>".as_ptr());
                    break 'switch;
                }
                if IsBasicBlockCountersMarker_HeapObject_ptr(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<basic_block_counters_marker>".as_ptr());
                    break 'switch;
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            instance_types::INSTRUCTION_STREAM_TYPE => {
                let istream = TrustedCast_HeapObject_ptr::<InstructionStream>(this);
                let code = InstructionStream::code(istream.op_arrow(), kAcquireLoad);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"<InstructionStream ".as_ptr()),
                    CodeKindToString(Code::kind(code.op_arrow())),
                );
                if Code::is_builtin(code.op_arrow()) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()),
                        Builtins::name(Code::builtin_id(code.op_arrow())),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::ODDBALL_TYPE => {
                if Is_Undefined(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<undefined>".as_ptr());
                } else if Is_Null(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<null>".as_ptr());
                } else if Is_True(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<true>".as_ptr());
                } else if Is_False(this) {
                    op_shl_char_traits_i8_i8_ptr(os, c"<false>".as_ptr());
                } else {
                    op_shl_char_traits_i8_i8_ptr(os, c"<Odd Oddball: ".as_ptr());
                    op_shl_char_traits_i8_i8_ptr(
                        os,
                        rt::scoped(String_::ToCString(
                            Oddball::to_string(
                                Cast_HeapObject_ptr::<Oddball>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                            )
                            .op_arrow(),
                            std::ptr::null_mut::<usize>(),
                        ))
                        .0
                        .get(),
                    );
                    op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
                }
            }
            instance_types::SYMBOL_TYPE => {
                let symbol = Cast_HeapObject_ptr::<Symbol>(this, SourceLocation::CurrentIfDebug());
                Symbol::SymbolShortPrint(symbol.op_arrow(), os);
            }
            instance_types::HEAP_NUMBER_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<HeapNumber ".as_ptr());
                HeapNumber::HeapNumberShortPrint(
                    Cast_HeapObject_ptr::<HeapNumber>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::BIGINT_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<BigInt ".as_ptr());
                BigIntBase::BigIntBaseShortPrint(
                    Cast_HeapObject_ptr::<BigInt>(this, SourceLocation::CurrentIfDebug()).op_arrow() as *mut BigIntBase,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::JS_PROXY_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<JSProxy>".as_ptr());
            }
            instance_types::FOREIGN_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<Foreign>".as_ptr());
            }
            instance_types::CELL_TYPE => {
                op_shl_char_traits_i8_i8_ptr(os, c"<Cell value= ".as_ptr());
                let mut allocator = HeapStringAllocator::new();
                let _allocator_4 = rt::guard(&raw mut allocator);
                let mut accumulator =
                    StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
                ShortPrint_StringStream_ptr::<0>(
                    Cell::maybe_value(Cast_HeapObject_ptr::<Cell>(this, SourceLocation::CurrentIfDebug()).op_arrow())
                        .base,
                    &raw mut accumulator,
                );
                op_shl_char_traits_i8_i8_ptr(os, rt::scoped(StringStream::ToCString(&raw const accumulator)).0.get());
                op_shl_char_traits_i8(os, b'>' as i8);
            }
            instance_types::PROPERTY_CELL_TYPE => {
                let cell = Cast_HeapObject_ptr::<PropertyCell>(this, SourceLocation::CurrentIfDebug());
                op_shl_char_traits_i8_i8_ptr(os, c"<PropertyCell name=".as_ptr());
                ShortPrint::<1>(PropertyCell::name(cell.op_arrow()).base.base, os);
                op_shl_char_traits_i8_i8_ptr(os, c" value=".as_ptr());
                let mut allocator = HeapStringAllocator::new();
                let _allocator_5 = rt::guard(&raw mut allocator);
                let mut accumulator =
                    StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
                crate::src::objects::objects::ShortPrint_StringStream_ptr(
                    PropertyCell::value_AcquireLoadTag(cell.op_arrow(), kAcquireLoad),
                    &raw mut accumulator,
                );
                op_shl_char_traits_i8_i8_ptr(os, rt::scoped(StringStream::ToCString(&raw const accumulator)).0.get());
                op_shl_char_traits_i8(os, b'>' as i8);
            }
            instance_types::ACCESSOR_INFO_TYPE => {
                let info = Cast_HeapObject_ptr::<AccessorInfo>(this, SourceLocation::CurrentIfDebug());
                op_shl_char_traits_i8_i8_ptr(os, c"<AccessorInfo ".as_ptr());
                crate::src::objects::objects::op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c"name= ".as_ptr()),
                    &Brief::new::<1>(AccessorInfo::name(info.op_arrow()).base.base),
                );
                crate::src::objects::objects::op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c", data= ".as_ptr()),
                    &Brief::new::<1>(AccessorInfo::data(info.op_arrow()).base),
                );
                op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
            }
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE => {
                let info = Cast_HeapObject_ptr::<FunctionTemplateInfo>(this, SourceLocation::CurrentIfDebug());
                op_shl_char_traits_i8_i8_ptr(os, c"<FunctionTemplateInfo ".as_ptr());
                let mut isolate = std::ptr::null_mut::<Isolate>();
                if GetIsolateFromHeapObject(Tagged_HeapObject::new_HeapObject_ptr(this), &raw mut isolate) {
                    ostream::op_shl_void_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, c"callback= ".as_ptr()),
                        FunctionTemplateInfo::callback(info.op_arrow(), IsolateForSandbox::new_Isolate(isolate))
                            as *mut rt::c_void,
                    );
                } else {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, c"callback= ".as_ptr()),
                        kUnavailableString.p() as *const i8,
                    );
                }
                crate::src::objects::objects::op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c", data= ".as_ptr()),
                    &Brief::new::<1>(FunctionTemplateInfo::callback_data(info.op_arrow(), kAcquireLoad).base),
                );
                op_shl_char_traits_i8_i8_ptr(os, c", has_side_effects= ".as_ptr());
                if FunctionTemplateInfo::has_side_effects(info.op_arrow()) {
                    op_shl_char_traits_i8_i8_ptr(os, c"true>".as_ptr());
                } else {
                    op_shl_char_traits_i8_i8_ptr(os, c"false>".as_ptr());
                }
            }
            instance_types::WASM_CUSTOM_MAP_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<WasmCustomMap [canonical type ".as_ptr()),
                        WasmTypeInfo::type_index(
                            Map::wasm_type_info(
                                Cast_HeapObject_ptr::<WasmCustomMap>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                                    as *const Map,
                            )
                            .op_arrow(),
                        )
                        .base
                        .index,
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::WASM_DISPATCH_TABLE_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<WasmDispatchTable[".as_ptr()),
                        WasmDispatchTable::length(TrustedCast_HeapObject_ptr::<WasmDispatchTable>(this).op_arrow()),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"<WasmDispatchTableForImports[".as_ptr()),
                        WasmDispatchTableForImports::length(
                            TrustedCast_HeapObject_ptr::<WasmDispatchTableForImports>(this).op_arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            _ => {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstanceType(
                        op_shl_char_traits_i8_i8_ptr(os, c"<Other heap object (".as_ptr()),
                        Map::instance_type(Self::map(this).op_arrow()),
                    ),
                    c")>".as_ptr(),
                );
            }
        }
    }
}

/// ShortPrint of various object types (e.g. JSPrimitiveWrapper, Tuple2, Cell,
/// PropertyCell, ContextCell, etc.) recursively calls ShortPrint on nested
/// tagged fields. With in-sandbox memory corruption, an attacker can construct
/// arbitrarily deep chains or cycles of such objects to exhaust the native
/// stack during diagnostic printing. Limit the recursion depth to prevent
/// stack overflows.
rt::thread_local! { pub static HeapObject_HeapObjectShortPrint_recursion_depth: i32; }

impl HeapNumber {
    pub unsafe fn HeapNumberShortPrint(this: *mut Self, os: *mut ostream) { PrintDouble(os, Self::value(this)); }
}

impl Name {
    /// TODO(cbruni): remove once the new maptracer is in place.
    pub unsafe fn NameShortPrint(this: *mut Self) {
        if Is_String_(&raw const (*this).base.base) {
            PrintF(
                c"%s".as_ptr(),
                rt::va!(
                    rt::scoped(String_::ToCString(
                        Cast_569::<Self, String_>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        std::ptr::null_mut::<usize>()
                    ))
                    .0
                    .get()
                ),
            );
        } else {
            let s = Cast_569::<Self, Symbol>(this, SourceLocation::CurrentIfDebug());
            if IsUndefined_Tagged_HeapObject(Symbol::description(s.op_arrow()).base) {
                PrintF(c"#<%s>".as_ptr(), rt::va!(Symbol::PrivateSymbolToName(s.op_arrow())));
            } else {
                PrintF(
                    c"<%s>".as_ptr(),
                    rt::va!(
                        rt::scoped(
                            String_::ToCString(
                                internal_Cast_T_SourceLocation_520_31341::<
                                    internal_Union_e13b5<String_, Undefined>,
                                    String_,
                                >(
                                    Symbol::description(s.op_arrow()), SourceLocation::CurrentIfDebug()
                                )
                                .op_arrow(),
                                std::ptr::null_mut::<usize>()
                            )
                        )
                        .0
                        .get()
                    ),
                );
            }
        }
    }

    /// TODO(cbruni): remove once the new maptracer is in place.
    pub unsafe fn NameShortPrint_span_i8(this: *mut Self, str_: __Cr_span_af3c9<i8>) -> i32 {
        if Is_String_(&raw const (*this).base.base) {
            SNPrintF(
                str_,
                c"%s".as_ptr(),
                rt::va!(
                    rt::scoped(String_::ToCString(
                        Cast_569::<Self, String_>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        std::ptr::null_mut::<usize>()
                    ))
                    .0
                    .get()
                ),
            )
        } else {
            let s = Cast_569::<Self, Symbol>(this, SourceLocation::CurrentIfDebug());
            if IsUndefined_Tagged_HeapObject(Symbol::description(s.op_arrow()).base) {
                SNPrintF(str_, c"#<%s>".as_ptr(), rt::va!(Symbol::PrivateSymbolToName(s.op_arrow())))
            } else {
                SNPrintF(
                    str_,
                    c"<%s>".as_ptr(),
                    rt::va!(
                        rt::scoped(
                            String_::ToCString(
                                internal_Cast_T_SourceLocation_520_31341::<
                                    internal_Union_e13b5<String_, Undefined>,
                                    String_,
                                >(
                                    Symbol::description(s.op_arrow()), SourceLocation::CurrentIfDebug()
                                )
                                .op_arrow(),
                                std::ptr::null_mut::<usize>()
                            )
                        )
                        .0
                        .get()
                    ),
                )
            }
        }
    }
}

impl Symbol {
    pub unsafe fn SymbolShortPrint(this: *mut Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"<Symbol:".as_ptr());
        if !IsUndefined_Tagged_HeapObject(Self::description(this).base) {
            op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr());
            let description_as_string = internal_Cast_T_SourceLocation_520_31341::<
                internal_Union_e13b5<String_, Undefined>,
                String_,
            >(Self::description(this), SourceLocation::CurrentIfDebug());
            String_::PrintUC16(
                description_as_string.op_arrow(),
                os,
                0,
                String_::length(description_as_string.op_arrow()) as i32,
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c" (".as_ptr()),
                    Self::PrivateSymbolToName(this),
                ),
                c")".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
    }
}

impl Map {
    pub unsafe fn PrintMapDetails(this: *mut Self, os: *mut ostream) {
        Self::MapPrint(this, os);
        DescriptorArray::PrintDescriptors(Self::instance_descriptors(this).op_arrow(), os);
    }

    /// Dispatched behavior.
    pub unsafe fn MapPrint(this: *mut Self, os: *mut ostream) {
        let is_meta_map = IsMetaMap_HeapObject_ptr(this as *const HeapObject);
        let is_extended_map = Is_ExtendedMap(this as *const HeapObject);
        let is_wasm_map = IsAnyWasmObjectMap(<internal_Tagged_c3d49<Self>>::new_T(this));
        let is_custom_map =
            IsWasmCustomMap_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject));
        ostream::op_shl_void_ptr(
            op_shl_char_traits_i8_i8_ptr(
                os,
                if is_meta_map {
                    c"MetaMap=".as_ptr()
                } else if is_extended_map {
                    c"ExtendedMap=".as_ptr()
                } else if is_custom_map {
                    c"WasmCustomMap=".as_ptr()
                } else {
                    c"Map=".as_ptr()
                },
            ),
            HeapObject::ptr(this as *const HeapObject) as *mut rt::c_void,
        );
        op_shl_InstanceType(op_shl_char_traits_i8_i8_ptr(os, c"\n - type: ".as_ptr()), Self::instance_type(this));
        if is_meta_map {
            // This is one of the meta maps, print only relevant fields.
            crate::src::objects::objects::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - native_context: ".as_ptr()),
                &Brief::new::<1>(Self::native_context_or_null(this).base),
            );
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - meta map size: ".as_ptr()),
                Self::AllocatedSize(this),
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            return;
        }
        op_shl_char_traits_i8_i8_ptr(os, c"\n - instance size: ".as_ptr());
        if Self::instance_size(this) == kVariableSizeSentinel {
            op_shl_char_traits_i8_i8_ptr(os, c"variable".as_ptr());
        } else {
            ostream::op_shl_i32(os, Self::instance_size(this));
        }
        if IsJSObjectMap(<internal_Tagged_c3d49<Self>>::new_T(this)) {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - inobject properties: ".as_ptr()),
                Self::GetInObjectProperties(this),
            );
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - unused property fields: ".as_ptr()),
                Self::UnusedPropertyFields(this),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"\n - elements kind: ".as_ptr()),
            ElementsKindToString(Self::elements_kind(this)),
        );
        op_shl_char_traits_i8_i8_ptr(os, c"\n - enum length: ".as_ptr());
        if Self::EnumLength(this) == kInvalidEnumCacheSentinel {
            op_shl_char_traits_i8_i8_ptr(os, c"invalid".as_ptr());
        } else {
            ostream::op_shl_i32(os, Self::EnumLength(this));
        }
        if Self::is_deprecated(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - deprecated_map".as_ptr());
        }
        if Self::is_stable(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - stable_map".as_ptr());
        }
        if Self::is_migration_target(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - migration_target".as_ptr());
        }
        if Self::is_dictionary_map(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - dictionary_map".as_ptr());
        }
        if Self::has_named_interceptor(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - named_interceptor".as_ptr());
        }
        if Self::has_indexed_interceptor(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - indexed_interceptor".as_ptr());
        }
        if Self::may_have_interesting_properties(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - may_have_interesting_properties".as_ptr());
        }
        if Self::is_undetectable(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - undetectable".as_ptr());
        }
        if Self::is_callable(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - callable".as_ptr());
        }
        if Self::is_constructor(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - constructor".as_ptr());
        }
        if Self::is_access_check_needed(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - access_check_needed".as_ptr());
        }
        if !Self::is_extensible(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - non-extensible".as_ptr());
        }
        if IsContextMap(<internal_Tagged_c3d49<Self>>::new_T(this)) {
            crate::src::objects::objects::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - native context: ".as_ptr()),
                &Brief::new::<1>(Self::native_context(this).base.base),
            );
        } else if Self::is_prototype_map(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"\n - prototype_map".as_ptr());
            crate::src::objects::objects::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - prototype info: ".as_ptr()),
                &Brief::new::<1>(Self::prototype_info(this).base.base),
            );
        } else if is_wasm_map {
            crate::src::objects::objects::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - wasm_type_info: ".as_ptr()),
                &Brief::new::<1>(Self::wasm_type_info(this).base.base),
            );
            let proto_info = Self::prototype_info(this).base;
            if !HeapObject::IsSmi_Object(proto_info) {
                crate::src::objects::objects::op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c"\n - prototype info: ".as_ptr()),
                    &Brief::new::<1>(proto_info.base),
                );
            }
        } else {
            crate::src::objects::objects::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - back pointer: ".as_ptr()),
                &Brief::new::<1>(Self::GetBackPointer(this).base),
            );
        }
        crate::src::objects::objects::op_shl(
            op_shl_char_traits_i8_i8_ptr(os, c"\n - prototype_validity_cell: ".as_ptr()),
            &Brief::new::<1>(Self::prototype_validity_cell(this, kRelaxedLoad).base.base),
        );
        if !is_wasm_map {
            crate::src::objects::objects::op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(os, c"\n - instance descriptors ".as_ptr()),
                                if Self::owns_descriptors(this) { c"(own) ".as_ptr() } else { rt::EMPTY.as_ptr() },
                            ),
                            c"#".as_ptr(),
                        ),
                        Self::NumberOfOwnDescriptors(this),
                    ),
                    c": ".as_ptr(),
                ),
                &Brief::new::<1>(Self::instance_descriptors(this).base.base),
            );
        }
        // Read-only maps can't have transitions, which is fortunate because we need
        // the isolate to iterate over the transitions.
        if !HeapLayout::InReadOnlySpace(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject)) {
            let isolate: *mut Isolate = if HeapLayout::InWritableSharedSpace(Tagged_HeapObject::new_HeapObject_ptr(
                this as *const HeapObject,
            )) {
                Isolate::shared_space_isolate(Isolate::Current())
            } else {
                Isolate::Current()
            };
            let mut transitions = TransitionsAccessor::new(isolate, <internal_Tagged_c3d49<Self>>::new_T(this), false);
            let nof_transitions = TransitionsAccessor::NumberOfTransitions(&raw mut transitions);
            if nof_transitions > 0
                || TransitionsAccessor::HasPrototypeTransitions(&raw mut transitions)
                || TransitionsAccessor::HasSideStepTransitions(&raw mut transitions)
            {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"\n - transitions #".as_ptr()),
                        nof_transitions,
                    ),
                    c": ".as_ptr(),
                );
                let mut heap_object = Tagged_HeapObject::new();
                let mut smi = Tagged_Smi::new();
                if Self::raw_transitions(this).base.ToSmi_Tagged_Smi_ptr(&raw mut smi) {
                    crate::src::objects::objects::op_shl(os, &Brief::new::<1>(smi.base));
                } else if Self::raw_transitions(this)
                    .base
                    .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                        &raw mut heap_object,
                    )
                {
                    crate::src::objects::objects::op_shl(os, &Brief::new::<1>(heap_object.base));
                }
            }
        }
        crate::src::objects::objects::op_shl(
            op_shl_char_traits_i8_i8_ptr(os, c"\n - prototype: ".as_ptr()),
            &Brief::new::<1>(Self::prototype(this).base.base),
        );
        if !IsContextMap(<internal_Tagged_c3d49<Self>>::new_T(this)) {
            crate::src::objects::objects::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - constructor: ".as_ptr()),
                &Brief::new::<1>(Self::GetConstructor(this).base),
            );
        }
        crate::src::objects::objects::op_shl(
            op_shl_char_traits_i8_i8_ptr(os, c"\n - dependent code: ".as_ptr()),
            &Brief::new::<1>(Self::dependent_code(this).base.base),
        );
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(os, c"\n - construction counter: ".as_ptr()),
            Self::construction_counter(this),
        );
        if is_extended_map {
            let map_ex = UncheckedCast_543::<Self, ExtendedMap>(this);
            op_shl_char_traits_i8_i8_ptr(os, c"\n -------".as_ptr());
            op_shl_ExtendedMapKind(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - extended map kind: ".as_ptr()),
                ExtendedMap::map_kind(map_ex.op_arrow()),
            );
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"\n - extended map size: ".as_ptr()),
                ExtendedMap::map_size(map_ex.op_arrow()),
            );
            match ExtendedMap::map_kind(map_ex.op_arrow()) {
                extended_map_kind::kJSInterceptorMap => {
                    let js_interceptor_map =
                        internal_UncheckedCast_T_244_a746d::<ExtendedMap, JSInterceptorMap>(map_ex);
                    if JSInterceptorMap::supports_fast_iterable_to_list(js_interceptor_map.op_arrow()) {
                        op_shl_char_traits_i8_i8_ptr(os, c"\n - supports_fast_iterable_to_list".as_ptr());
                    }
                    crate::src::objects::objects::op_shl(
                        op_shl_char_traits_i8_i8_ptr(os, c"\n - named_interceptor: ".as_ptr()),
                        &Brief::new::<1>(JSInterceptorMap::named_interceptor(js_interceptor_map.op_arrow()).base.base),
                    );
                    crate::src::objects::objects::op_shl(
                        op_shl_char_traits_i8_i8_ptr(os, c"\n - indexed_interceptor: ".as_ptr()),
                        &Brief::new::<1>(
                            JSInterceptorMap::indexed_interceptor(js_interceptor_map.op_arrow()).base.base,
                        ),
                    );
                    crate::src::objects::objects::op_shl(
                        op_shl_char_traits_i8_i8_ptr(os, c"\n - fast_case_validity_cell: ".as_ptr()),
                        &Brief::new::<1>(
                            JSInterceptorMap::fast_case_validity_cell(js_interceptor_map.op_arrow()).base.base,
                        ),
                    );
                }
                _ => {}
            }
        }
        op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
    }
}

impl DescriptorArray {
    /// Print all the descriptors.
    pub unsafe fn PrintDescriptors(this: *mut Self, os: *mut ostream) {
        let mut range_1 = InternalIndex_Range::new(Self::number_of_descriptors(this) as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let key = Self::GetKey(this, i);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\n  [".as_ptr()), i.as_int()),
                c"]: ".as_ptr(),
            );
            ShortPrint::<1>(key.base.base, os);
            op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr());
            Self::PrintDescriptorDetails(this, os, i, PropertyDetails::kPrintFull);
            InternalIndex::op_inc(&raw mut begin_1);
        }
        op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
    }

    pub unsafe fn PrintDescriptorDetails(
        this: *mut Self,
        os: *mut ostream,
        descriptor: InternalIndex,
        mode: PropertyDetails_PrintMode,
    ) {
        let mut details = Self::GetDetails(this, descriptor);
        PropertyDetails::PrintAsFastTo(&raw mut details, os, mode);
        op_shl_char_traits_i8_i8_ptr(os, c" @ ".as_ptr());
        match details.location() {
            property_location::kField => {
                let field_type = Self::GetFieldType(this, descriptor);
                FieldType::PrintTo(field_type, os);
            }
            property_location::kDescriptor => {
                let value = Self::GetStrongValue(this, descriptor);
                crate::src::objects::objects::op_shl(os, &Brief::new::<1>(value.base));
                if IsAccessorPair(value) {
                    let pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                        value,
                        SourceLocation::CurrentIfDebug(),
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        crate::src::objects::objects::op_shl(
                            op_shl_char_traits_i8_i8_ptr(
                                crate::src::objects::objects::op_shl(
                                    op_shl_char_traits_i8_i8_ptr(os, c"(get: ".as_ptr()),
                                    &Brief::new::<1>(AccessorPair::getter(pair.op_arrow()).base),
                                ),
                                c", set: ".as_ptr(),
                            ),
                            &Brief::new::<1>(AccessorPair::setter(pair.op_arrow()).base),
                        ),
                        c")".as_ptr(),
                    );
                }
            }
            _ => {}
        }
    }
}

#[inline]
pub unsafe fn GetObjectFromRaw(object: *mut rt::c_void) -> Tagged_Object {
    let mut object_ptr = object as usize;
    if RoundDown_4294967296_usize(object_ptr) == kNullAddress {
        // Try to decompress pointer.
        let isolate = Isolate::TryGetCurrent();
        if !isolate.is_null() {
            object_ptr =
                V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(object_ptr as u32);
        } else {
            object_ptr =
                V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(object_ptr as u32);
        }
    }
    Tagged_Object::new_usize(object_ptr)
}

///
/// The following functions are used by our gdb macros.
///
pub unsafe fn _v8_internal_Get_Object(object: *mut rt::c_void) -> Tagged_Object { GetObjectFromRaw(object) }

pub unsafe fn _As_AbstractCode_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut AbstractCode {
    _As_AbstractCode((*obj).base.ptr())
}

pub unsafe fn _As_AbstractCode(ptr: usize) -> *mut *mut AbstractCode {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<AbstractCode>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_AbstractCode_result_guard.begin() {
        *_As_AbstractCode_result.p() = tagged.op_arrow();
        _As_AbstractCode_result_guard.end();
    }
    *_As_AbstractCode_result.p() = tagged.op_arrow();
    _As_AbstractCode_result.p()
}

pub unsafe fn _As_AccessorInfo_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut AccessorInfo {
    _As_AccessorInfo((*obj).base.ptr())
}

pub unsafe fn _As_AccessorInfo(ptr: usize) -> *mut *mut AccessorInfo {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<AccessorInfo>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_AccessorInfo_result_guard.begin() {
        *_As_AccessorInfo_result.p() = tagged.op_arrow();
        _As_AccessorInfo_result_guard.end();
    }
    *_As_AccessorInfo_result.p() = tagged.op_arrow();
    _As_AccessorInfo_result.p()
}

pub unsafe fn _As_AllocationSite_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut AllocationSite {
    _As_AllocationSite((*obj).base.ptr())
}

pub unsafe fn _As_AllocationSite(ptr: usize) -> *mut *mut AllocationSite {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<AllocationSite>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_AllocationSite_result_guard.begin() {
        *_As_AllocationSite_result.p() = tagged.op_arrow();
        _As_AllocationSite_result_guard.end();
    }
    *_As_AllocationSite_result.p() = tagged.op_arrow();
    _As_AllocationSite_result.p()
}

pub unsafe fn _As_ArrayList_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut ArrayList {
    _As_ArrayList((*obj).base.ptr())
}

pub unsafe fn _As_ArrayList(ptr: usize) -> *mut *mut ArrayList {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ArrayList>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ArrayList_result_guard.begin() {
        *_As_ArrayList_result.p() = tagged.op_arrow();
        _As_ArrayList_result_guard.end();
    }
    *_As_ArrayList_result.p() = tagged.op_arrow();
    _As_ArrayList_result.p()
}

pub unsafe fn _As_BigInt_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut BigInt {
    _As_BigInt((*obj).base.ptr())
}

pub unsafe fn _As_BigInt(ptr: usize) -> *mut *mut BigInt {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<BigInt>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_BigInt_result_guard.begin() {
        *_As_BigInt_result.p() = tagged.op_arrow();
        _As_BigInt_result_guard.end();
    }
    *_As_BigInt_result.p() = tagged.op_arrow();
    _As_BigInt_result.p()
}

pub unsafe fn _As_BigIntBase_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut BigIntBase {
    _As_BigIntBase((*obj).base.ptr())
}

pub unsafe fn _As_BigIntBase(ptr: usize) -> *mut *mut BigIntBase {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<BigIntBase>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_BigIntBase_result_guard.begin() {
        *_As_BigIntBase_result.p() = tagged.op_arrow();
        _As_BigIntBase_result_guard.end();
    }
    *_As_BigIntBase_result.p() = tagged.op_arrow();
    _As_BigIntBase_result.p()
}

pub unsafe fn _As_Boolean_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Boolean {
    _As_Boolean((*obj).base.ptr())
}

pub unsafe fn _As_Boolean(ptr: usize) -> *mut *mut Boolean {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Boolean>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Boolean_result_guard.begin() {
        *_As_Boolean_result.p() = tagged.op_arrow();
        _As_Boolean_result_guard.end();
    }
    *_As_Boolean_result.p() = tagged.op_arrow();
    _As_Boolean_result.p()
}

pub unsafe fn _As_ByteArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut ByteArray {
    _As_ByteArray((*obj).base.ptr())
}

pub unsafe fn _As_ByteArray(ptr: usize) -> *mut *mut ByteArray {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ByteArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ByteArray_result_guard.begin() {
        *_As_ByteArray_result.p() = tagged.op_arrow();
        _As_ByteArray_result_guard.end();
    }
    *_As_ByteArray_result.p() = tagged.op_arrow();
    _As_ByteArray_result.p()
}

pub unsafe fn _As_Cell_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Cell {
    _As_Cell((*obj).base.ptr())
}

pub unsafe fn _As_Cell(ptr: usize) -> *mut *mut Cell {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Cell>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Cell_result_guard.begin() {
        *_As_Cell_result.p() = tagged.op_arrow();
        _As_Cell_result_guard.end();
    }
    *_As_Cell_result.p() = tagged.op_arrow();
    _As_Cell_result.p()
}

pub unsafe fn _As_ClosureFeedbackCellArray_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut ClosureFeedbackCellArray {
    _As_ClosureFeedbackCellArray((*obj).base.ptr())
}

pub unsafe fn _As_ClosureFeedbackCellArray(ptr: usize) -> *mut *mut ClosureFeedbackCellArray {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ClosureFeedbackCellArray>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_ClosureFeedbackCellArray_result_guard.begin() {
        *_As_ClosureFeedbackCellArray_result.p() = tagged.op_arrow();
        _As_ClosureFeedbackCellArray_result_guard.end();
    }
    *_As_ClosureFeedbackCellArray_result.p() = tagged.op_arrow();
    _As_ClosureFeedbackCellArray_result.p()
}

pub unsafe fn _As_CompilationCacheTable_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut CompilationCacheTable {
    _As_CompilationCacheTable((*obj).base.ptr())
}

pub unsafe fn _As_CompilationCacheTable(ptr: usize) -> *mut *mut CompilationCacheTable {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<CompilationCacheTable>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_CompilationCacheTable_result_guard.begin() {
        *_As_CompilationCacheTable_result.p() = tagged.op_arrow();
        _As_CompilationCacheTable_result_guard.end();
    }
    *_As_CompilationCacheTable_result.p() = tagged.op_arrow();
    _As_CompilationCacheTable_result.p()
}

pub unsafe fn _As_ConsString_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut ConsString {
    _As_ConsString((*obj).base.ptr())
}

pub unsafe fn _As_ConsString(ptr: usize) -> *mut *mut ConsString {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ConsString>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ConsString_result_guard.begin() {
        *_As_ConsString_result.p() = tagged.op_arrow();
        _As_ConsString_result_guard.end();
    }
    *_As_ConsString_result.p() = tagged.op_arrow();
    _As_ConsString_result.p()
}

pub unsafe fn _As_Context_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Context {
    _As_Context((*obj).base.ptr())
}

pub unsafe fn _As_Context(ptr: usize) -> *mut *mut Context {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Context>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Context_result_guard.begin() {
        *_As_Context_result.p() = tagged.op_arrow();
        _As_Context_result_guard.end();
    }
    *_As_Context_result.p() = tagged.op_arrow();
    _As_Context_result.p()
}

pub unsafe fn _As_ContextCell_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut ContextCell {
    _As_ContextCell((*obj).base.ptr())
}

pub unsafe fn _As_ContextCell(ptr: usize) -> *mut *mut ContextCell {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<ContextCell>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ContextCell_result_guard.begin() {
        *_As_ContextCell_result.p() = tagged.op_arrow();
        _As_ContextCell_result_guard.end();
    }
    *_As_ContextCell_result.p() = tagged.op_arrow();
    _As_ContextCell_result.p()
}

pub unsafe fn _As_CoverageInfo_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut CoverageInfo {
    _As_CoverageInfo((*obj).base.ptr())
}

pub unsafe fn _As_CoverageInfo(ptr: usize) -> *mut *mut CoverageInfo {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<CoverageInfo>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_CoverageInfo_result_guard.begin() {
        *_As_CoverageInfo_result.p() = tagged.op_arrow();
        _As_CoverageInfo_result_guard.end();
    }
    *_As_CoverageInfo_result.p() = tagged.op_arrow();
    _As_CoverageInfo_result.p()
}

pub unsafe fn _As_CppGCManagedBase_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut CppGCManagedBase {
    _As_CppGCManagedBase((*obj).base.ptr())
}

pub unsafe fn _As_CppGCManagedBase(ptr: usize) -> *mut *mut CppGCManagedBase {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<CppGCManagedBase>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_CppGCManagedBase_result_guard.begin() {
        *_As_CppGCManagedBase_result.p() = tagged.op_arrow();
        _As_CppGCManagedBase_result_guard.end();
    }
    *_As_CppGCManagedBase_result.p() = tagged.op_arrow();
    _As_CppGCManagedBase_result.p()
}

pub unsafe fn _As_CppHeapExternalObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut CppHeapExternalObject {
    _As_CppHeapExternalObject((*obj).base.ptr())
}

pub unsafe fn _As_CppHeapExternalObject(ptr: usize) -> *mut *mut CppHeapExternalObject {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<CppHeapExternalObject>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_CppHeapExternalObject_result_guard.begin() {
        *_As_CppHeapExternalObject_result.p() = tagged.op_arrow();
        _As_CppHeapExternalObject_result_guard.end();
    }
    *_As_CppHeapExternalObject_result.p() = tagged.op_arrow();
    _As_CppHeapExternalObject_result.p()
}

pub unsafe fn _As_DataHandler_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut DataHandler {
    _As_DataHandler((*obj).base.ptr())
}

pub unsafe fn _As_DataHandler(ptr: usize) -> *mut *mut DataHandler {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<DataHandler>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_DataHandler_result_guard.begin() {
        *_As_DataHandler_result.p() = tagged.op_arrow();
        _As_DataHandler_result_guard.end();
    }
    *_As_DataHandler_result.p() = tagged.op_arrow();
    _As_DataHandler_result.p()
}

pub unsafe fn _As_DeoptimizationData_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut DeoptimizationData {
    _As_DeoptimizationData((*obj).base.ptr())
}

pub unsafe fn _As_DeoptimizationData(ptr: usize) -> *mut *mut DeoptimizationData {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<DeoptimizationData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_DeoptimizationData_result_guard.begin() {
        *_As_DeoptimizationData_result.p() = tagged.op_arrow();
        _As_DeoptimizationData_result_guard.end();
    }
    *_As_DeoptimizationData_result.p() = tagged.op_arrow();
    _As_DeoptimizationData_result.p()
}

pub unsafe fn _As_DependentCode_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut DependentCode {
    _As_DependentCode((*obj).base.ptr())
}

pub unsafe fn _As_DependentCode(ptr: usize) -> *mut *mut DependentCode {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<DependentCode>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_DependentCode_result_guard.begin() {
        *_As_DependentCode_result.p() = tagged.op_arrow();
        _As_DependentCode_result_guard.end();
    }
    *_As_DependentCode_result.p() = tagged.op_arrow();
    _As_DependentCode_result.p()
}

pub unsafe fn _As_DescriptorArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut DescriptorArray {
    _As_DescriptorArray((*obj).base.ptr())
}

pub unsafe fn _As_DescriptorArray(ptr: usize) -> *mut *mut DescriptorArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<DescriptorArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_DescriptorArray_result_guard.begin() {
        *_As_DescriptorArray_result.p() = tagged.op_arrow();
        _As_DescriptorArray_result_guard.end();
    }
    *_As_DescriptorArray_result.p() = tagged.op_arrow();
    _As_DescriptorArray_result.p()
}

pub unsafe fn _As_DictionaryTemplateInfo_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut DictionaryTemplateInfo {
    _As_DictionaryTemplateInfo((*obj).base.ptr())
}

pub unsafe fn _As_DictionaryTemplateInfo(ptr: usize) -> *mut *mut DictionaryTemplateInfo {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<DictionaryTemplateInfo>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_DictionaryTemplateInfo_result_guard.begin() {
        *_As_DictionaryTemplateInfo_result.p() = tagged.op_arrow();
        _As_DictionaryTemplateInfo_result_guard.end();
    }
    *_As_DictionaryTemplateInfo_result.p() = tagged.op_arrow();
    _As_DictionaryTemplateInfo_result.p()
}

pub unsafe fn _As_DoubleStringCache_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut DoubleStringCache {
    _As_DoubleStringCache((*obj).base.ptr())
}

pub unsafe fn _As_DoubleStringCache(ptr: usize) -> *mut *mut DoubleStringCache {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<DoubleStringCache>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_DoubleStringCache_result_guard.begin() {
        *_As_DoubleStringCache_result.p() = tagged.op_arrow();
        _As_DoubleStringCache_result_guard.end();
    }
    *_As_DoubleStringCache_result.p() = tagged.op_arrow();
    _As_DoubleStringCache_result.p()
}

pub unsafe fn _As_EmbedderDataArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut EmbedderDataArray {
    _As_EmbedderDataArray((*obj).base.ptr())
}

pub unsafe fn _As_EmbedderDataArray(ptr: usize) -> *mut *mut EmbedderDataArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<EmbedderDataArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_EmbedderDataArray_result_guard.begin() {
        *_As_EmbedderDataArray_result.p() = tagged.op_arrow();
        _As_EmbedderDataArray_result_guard.end();
    }
    *_As_EmbedderDataArray_result.p() = tagged.op_arrow();
    _As_EmbedderDataArray_result.p()
}

pub unsafe fn _As_EphemeronHashTable_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut EphemeronHashTable {
    _As_EphemeronHashTable((*obj).base.ptr())
}

pub unsafe fn _As_EphemeronHashTable(ptr: usize) -> *mut *mut EphemeronHashTable {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<EphemeronHashTable>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_EphemeronHashTable_result_guard.begin() {
        *_As_EphemeronHashTable_result.p() = tagged.op_arrow();
        _As_EphemeronHashTable_result_guard.end();
    }
    *_As_EphemeronHashTable_result.p() = tagged.op_arrow();
    _As_EphemeronHashTable_result.p()
}

pub unsafe fn _As_ExternalOneByteString_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut ExternalOneByteString {
    _As_ExternalOneByteString((*obj).base.ptr())
}

pub unsafe fn _As_ExternalOneByteString(ptr: usize) -> *mut *mut ExternalOneByteString {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ExternalOneByteString>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_ExternalOneByteString_result_guard.begin() {
        *_As_ExternalOneByteString_result.p() = tagged.op_arrow();
        _As_ExternalOneByteString_result_guard.end();
    }
    *_As_ExternalOneByteString_result.p() = tagged.op_arrow();
    _As_ExternalOneByteString_result.p()
}

pub unsafe fn _As_ExternalString_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut ExternalString {
    _As_ExternalString((*obj).base.ptr())
}

pub unsafe fn _As_ExternalString(ptr: usize) -> *mut *mut ExternalString {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<ExternalString>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ExternalString_result_guard.begin() {
        *_As_ExternalString_result.p() = tagged.op_arrow();
        _As_ExternalString_result_guard.end();
    }
    *_As_ExternalString_result.p() = tagged.op_arrow();
    _As_ExternalString_result.p()
}

pub unsafe fn _As_ExternalTwoByteString_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut ExternalTwoByteString {
    _As_ExternalTwoByteString((*obj).base.ptr())
}

pub unsafe fn _As_ExternalTwoByteString(ptr: usize) -> *mut *mut ExternalTwoByteString {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ExternalTwoByteString>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_ExternalTwoByteString_result_guard.begin() {
        *_As_ExternalTwoByteString_result.p() = tagged.op_arrow();
        _As_ExternalTwoByteString_result_guard.end();
    }
    *_As_ExternalTwoByteString_result.p() = tagged.op_arrow();
    _As_ExternalTwoByteString_result.p()
}

pub unsafe fn _As_FeedbackCell_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut FeedbackCell {
    _As_FeedbackCell((*obj).base.ptr())
}

pub unsafe fn _As_FeedbackCell(ptr: usize) -> *mut *mut FeedbackCell {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<FeedbackCell>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_FeedbackCell_result_guard.begin() {
        *_As_FeedbackCell_result.p() = tagged.op_arrow();
        _As_FeedbackCell_result_guard.end();
    }
    *_As_FeedbackCell_result.p() = tagged.op_arrow();
    _As_FeedbackCell_result.p()
}

pub unsafe fn _As_FeedbackMetadata_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut FeedbackMetadata {
    _As_FeedbackMetadata((*obj).base.ptr())
}

pub unsafe fn _As_FeedbackMetadata(ptr: usize) -> *mut *mut FeedbackMetadata {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<FeedbackMetadata>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_FeedbackMetadata_result_guard.begin() {
        *_As_FeedbackMetadata_result.p() = tagged.op_arrow();
        _As_FeedbackMetadata_result_guard.end();
    }
    *_As_FeedbackMetadata_result.p() = tagged.op_arrow();
    _As_FeedbackMetadata_result.p()
}

pub unsafe fn _As_FeedbackVector_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut FeedbackVector {
    _As_FeedbackVector((*obj).base.ptr())
}

pub unsafe fn _As_FeedbackVector(ptr: usize) -> *mut *mut FeedbackVector {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<FeedbackVector>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_FeedbackVector_result_guard.begin() {
        *_As_FeedbackVector_result.p() = tagged.op_arrow();
        _As_FeedbackVector_result_guard.end();
    }
    *_As_FeedbackVector_result.p() = tagged.op_arrow();
    _As_FeedbackVector_result.p()
}

pub unsafe fn _As_FixedArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut FixedArray {
    _As_FixedArray((*obj).base.ptr())
}

pub unsafe fn _As_FixedArray(ptr: usize) -> *mut *mut FixedArray {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<FixedArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_FixedArray_result_guard.begin() {
        *_As_FixedArray_result.p() = tagged.op_arrow();
        _As_FixedArray_result_guard.end();
    }
    *_As_FixedArray_result.p() = tagged.op_arrow();
    _As_FixedArray_result.p()
}

pub unsafe fn _As_FixedArrayBase_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut FixedArrayBase {
    _As_FixedArrayBase((*obj).base.ptr())
}

pub unsafe fn _As_FixedArrayBase(ptr: usize) -> *mut *mut FixedArrayBase {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<FixedArrayBase>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_FixedArrayBase_result_guard.begin() {
        *_As_FixedArrayBase_result.p() = tagged.op_arrow();
        _As_FixedArrayBase_result_guard.end();
    }
    *_As_FixedArrayBase_result.p() = tagged.op_arrow();
    _As_FixedArrayBase_result.p()
}

pub unsafe fn _As_FixedArrayExact_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut FixedArrayExact {
    _As_FixedArrayExact((*obj).base.ptr())
}

pub unsafe fn _As_FixedArrayExact(ptr: usize) -> *mut *mut FixedArrayExact {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<FixedArrayExact>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_FixedArrayExact_result_guard.begin() {
        *_As_FixedArrayExact_result.p() = tagged.op_arrow();
        _As_FixedArrayExact_result_guard.end();
    }
    *_As_FixedArrayExact_result.p() = tagged.op_arrow();
    _As_FixedArrayExact_result.p()
}

pub unsafe fn _As_FixedDoubleArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut FixedDoubleArray {
    _As_FixedDoubleArray((*obj).base.ptr())
}

pub unsafe fn _As_FixedDoubleArray(ptr: usize) -> *mut *mut FixedDoubleArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<FixedDoubleArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_FixedDoubleArray_result_guard.begin() {
        *_As_FixedDoubleArray_result.p() = tagged.op_arrow();
        _As_FixedDoubleArray_result_guard.end();
    }
    *_As_FixedDoubleArray_result.p() = tagged.op_arrow();
    _As_FixedDoubleArray_result.p()
}

pub unsafe fn _As_Foreign_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Foreign {
    _As_Foreign((*obj).base.ptr())
}

pub unsafe fn _As_Foreign(ptr: usize) -> *mut *mut Foreign {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Foreign>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Foreign_result_guard.begin() {
        *_As_Foreign_result.p() = tagged.op_arrow();
        _As_Foreign_result_guard.end();
    }
    *_As_Foreign_result.p() = tagged.op_arrow();
    _As_Foreign_result.p()
}

pub unsafe fn _As_FreeSpace_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut FreeSpace {
    _As_FreeSpace((*obj).base.ptr())
}

pub unsafe fn _As_FreeSpace(ptr: usize) -> *mut *mut FreeSpace {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<FreeSpace>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_FreeSpace_result_guard.begin() {
        *_As_FreeSpace_result.p() = tagged.op_arrow();
        _As_FreeSpace_result_guard.end();
    }
    *_As_FreeSpace_result.p() = tagged.op_arrow();
    _As_FreeSpace_result.p()
}

pub unsafe fn _As_FunctionTemplateInfo_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut FunctionTemplateInfo {
    _As_FunctionTemplateInfo((*obj).base.ptr())
}

pub unsafe fn _As_FunctionTemplateInfo(ptr: usize) -> *mut *mut FunctionTemplateInfo {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<FunctionTemplateInfo>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_FunctionTemplateInfo_result_guard.begin() {
        *_As_FunctionTemplateInfo_result.p() = tagged.op_arrow();
        _As_FunctionTemplateInfo_result_guard.end();
    }
    *_As_FunctionTemplateInfo_result.p() = tagged.op_arrow();
    _As_FunctionTemplateInfo_result.p()
}

pub unsafe fn _As_GcSafeCode_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut GcSafeCode {
    _As_GcSafeCode((*obj).base.ptr())
}

pub unsafe fn _As_GcSafeCode(ptr: usize) -> *mut *mut GcSafeCode {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<GcSafeCode>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_GcSafeCode_result_guard.begin() {
        *_As_GcSafeCode_result.p() = tagged.op_arrow();
        _As_GcSafeCode_result_guard.end();
    }
    *_As_GcSafeCode_result.p() = tagged.op_arrow();
    _As_GcSafeCode_result.p()
}

pub unsafe fn _As_GlobalDictionary_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut GlobalDictionary {
    _As_GlobalDictionary((*obj).base.ptr())
}

pub unsafe fn _As_GlobalDictionary(ptr: usize) -> *mut *mut GlobalDictionary {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<GlobalDictionary>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_GlobalDictionary_result_guard.begin() {
        *_As_GlobalDictionary_result.p() = tagged.op_arrow();
        _As_GlobalDictionary_result_guard.end();
    }
    *_As_GlobalDictionary_result.p() = tagged.op_arrow();
    _As_GlobalDictionary_result.p()
}

pub unsafe fn _As_HashSeedWrapper_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut HashSeedWrapper {
    _As_HashSeedWrapper((*obj).base.ptr())
}

pub unsafe fn _As_HashSeedWrapper(ptr: usize) -> *mut *mut HashSeedWrapper {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<HashSeedWrapper>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_HashSeedWrapper_result_guard.begin() {
        *_As_HashSeedWrapper_result.p() = tagged.op_arrow();
        _As_HashSeedWrapper_result_guard.end();
    }
    *_As_HashSeedWrapper_result.p() = tagged.op_arrow();
    _As_HashSeedWrapper_result.p()
}

pub unsafe fn _As_HeapNumber_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut HeapNumber {
    _As_HeapNumber((*obj).base.ptr())
}

pub unsafe fn _As_HeapNumber(ptr: usize) -> *mut *mut HeapNumber {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<HeapNumber>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_HeapNumber_result_guard.begin() {
        *_As_HeapNumber_result.p() = tagged.op_arrow();
        _As_HeapNumber_result_guard.end();
    }
    *_As_HeapNumber_result.p() = tagged.op_arrow();
    _As_HeapNumber_result.p()
}

pub unsafe fn _As_Hole_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Hole {
    _As_Hole((*obj).base.ptr())
}

pub unsafe fn _As_Hole(ptr: usize) -> *mut *mut Hole {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Hole>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Hole_result_guard.begin() {
        *_As_Hole_result.p() = tagged.op_arrow();
        _As_Hole_result_guard.end();
    }
    *_As_Hole_result.p() = tagged.op_arrow();
    _As_Hole_result.p()
}

pub unsafe fn _As_InterceptorInfo_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut InterceptorInfo {
    _As_InterceptorInfo((*obj).base.ptr())
}

pub unsafe fn _As_InterceptorInfo(ptr: usize) -> *mut *mut InterceptorInfo {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<InterceptorInfo>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_InterceptorInfo_result_guard.begin() {
        *_As_InterceptorInfo_result.p() = tagged.op_arrow();
        _As_InterceptorInfo_result_guard.end();
    }
    *_As_InterceptorInfo_result.p() = tagged.op_arrow();
    _As_InterceptorInfo_result.p()
}

pub unsafe fn _As_InternalizedString_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut InternalizedString {
    _As_InternalizedString((*obj).base.ptr())
}

pub unsafe fn _As_InternalizedString(ptr: usize) -> *mut *mut InternalizedString {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<InternalizedString>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_InternalizedString_result_guard.begin() {
        *_As_InternalizedString_result.p() = tagged.op_arrow();
        _As_InternalizedString_result_guard.end();
    }
    *_As_InternalizedString_result.p() = tagged.op_arrow();
    _As_InternalizedString_result.p()
}

pub unsafe fn _As_JSAPIObjectWithEmbedderSlots_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSAPIObjectWithEmbedderSlots {
    _As_JSAPIObjectWithEmbedderSlots((*obj).base.ptr())
}

pub unsafe fn _As_JSAPIObjectWithEmbedderSlots(ptr: usize) -> *mut *mut JSAPIObjectWithEmbedderSlots {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSAPIObjectWithEmbedderSlots>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSAPIObjectWithEmbedderSlots_result_guard.begin() {
        *_As_JSAPIObjectWithEmbedderSlots_result.p() = tagged.op_arrow();
        _As_JSAPIObjectWithEmbedderSlots_result_guard.end();
    }
    *_As_JSAPIObjectWithEmbedderSlots_result.p() = tagged.op_arrow();
    _As_JSAPIObjectWithEmbedderSlots_result.p()
}

pub unsafe fn _As_JSArgumentsObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSArgumentsObject {
    _As_JSArgumentsObject((*obj).base.ptr())
}

pub unsafe fn _As_JSArgumentsObject(ptr: usize) -> *mut *mut JSArgumentsObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSArgumentsObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSArgumentsObject_result_guard.begin() {
        *_As_JSArgumentsObject_result.p() = tagged.op_arrow();
        _As_JSArgumentsObject_result_guard.end();
    }
    *_As_JSArgumentsObject_result.p() = tagged.op_arrow();
    _As_JSArgumentsObject_result.p()
}

pub unsafe fn _As_JSArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSArray {
    _As_JSArray((*obj).base.ptr())
}

pub unsafe fn _As_JSArray(ptr: usize) -> *mut *mut JSArray {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSArray_result_guard.begin() {
        *_As_JSArray_result.p() = tagged.op_arrow();
        _As_JSArray_result_guard.end();
    }
    *_As_JSArray_result.p() = tagged.op_arrow();
    _As_JSArray_result.p()
}

pub unsafe fn _As_JSArrayBuffer_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSArrayBuffer {
    _As_JSArrayBuffer((*obj).base.ptr())
}

pub unsafe fn _As_JSArrayBuffer(ptr: usize) -> *mut *mut JSArrayBuffer {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSArrayBuffer>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSArrayBuffer_result_guard.begin() {
        *_As_JSArrayBuffer_result.p() = tagged.op_arrow();
        _As_JSArrayBuffer_result_guard.end();
    }
    *_As_JSArrayBuffer_result.p() = tagged.op_arrow();
    _As_JSArrayBuffer_result.p()
}

pub unsafe fn _As_JSArrayBufferView_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSArrayBufferView {
    _As_JSArrayBufferView((*obj).base.ptr())
}

pub unsafe fn _As_JSArrayBufferView(ptr: usize) -> *mut *mut JSArrayBufferView {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSArrayBufferView>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSArrayBufferView_result_guard.begin() {
        *_As_JSArrayBufferView_result.p() = tagged.op_arrow();
        _As_JSArrayBufferView_result_guard.end();
    }
    *_As_JSArrayBufferView_result.p() = tagged.op_arrow();
    _As_JSArrayBufferView_result.p()
}

pub unsafe fn _As_JSArrayIterator_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSArrayIterator {
    _As_JSArrayIterator((*obj).base.ptr())
}

pub unsafe fn _As_JSArrayIterator(ptr: usize) -> *mut *mut JSArrayIterator {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSArrayIterator>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSArrayIterator_result_guard.begin() {
        *_As_JSArrayIterator_result.p() = tagged.op_arrow();
        _As_JSArrayIterator_result_guard.end();
    }
    *_As_JSArrayIterator_result.p() = tagged.op_arrow();
    _As_JSArrayIterator_result.p()
}

pub unsafe fn _As_JSAsyncDisposableStack_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSAsyncDisposableStack {
    _As_JSAsyncDisposableStack((*obj).base.ptr())
}

pub unsafe fn _As_JSAsyncDisposableStack(ptr: usize) -> *mut *mut JSAsyncDisposableStack {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSAsyncDisposableStack>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSAsyncDisposableStack_result_guard.begin() {
        *_As_JSAsyncDisposableStack_result.p() = tagged.op_arrow();
        _As_JSAsyncDisposableStack_result_guard.end();
    }
    *_As_JSAsyncDisposableStack_result.p() = tagged.op_arrow();
    _As_JSAsyncDisposableStack_result.p()
}

pub unsafe fn _As_JSAsyncFromSyncIterator_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSAsyncFromSyncIterator {
    _As_JSAsyncFromSyncIterator((*obj).base.ptr())
}

pub unsafe fn _As_JSAsyncFromSyncIterator(ptr: usize) -> *mut *mut JSAsyncFromSyncIterator {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSAsyncFromSyncIterator>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSAsyncFromSyncIterator_result_guard.begin() {
        *_As_JSAsyncFromSyncIterator_result.p() = tagged.op_arrow();
        _As_JSAsyncFromSyncIterator_result_guard.end();
    }
    *_As_JSAsyncFromSyncIterator_result.p() = tagged.op_arrow();
    _As_JSAsyncFromSyncIterator_result.p()
}

pub unsafe fn _As_JSAsyncFunctionObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSAsyncFunctionObject {
    _As_JSAsyncFunctionObject((*obj).base.ptr())
}

pub unsafe fn _As_JSAsyncFunctionObject(ptr: usize) -> *mut *mut JSAsyncFunctionObject {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSAsyncFunctionObject>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSAsyncFunctionObject_result_guard.begin() {
        *_As_JSAsyncFunctionObject_result.p() = tagged.op_arrow();
        _As_JSAsyncFunctionObject_result_guard.end();
    }
    *_As_JSAsyncFunctionObject_result.p() = tagged.op_arrow();
    _As_JSAsyncFunctionObject_result.p()
}

pub unsafe fn _As_JSAsyncGeneratorObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSAsyncGeneratorObject {
    _As_JSAsyncGeneratorObject((*obj).base.ptr())
}

pub unsafe fn _As_JSAsyncGeneratorObject(ptr: usize) -> *mut *mut JSAsyncGeneratorObject {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSAsyncGeneratorObject>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSAsyncGeneratorObject_result_guard.begin() {
        *_As_JSAsyncGeneratorObject_result.p() = tagged.op_arrow();
        _As_JSAsyncGeneratorObject_result_guard.end();
    }
    *_As_JSAsyncGeneratorObject_result.p() = tagged.op_arrow();
    _As_JSAsyncGeneratorObject_result.p()
}

pub unsafe fn _As_JSBoundFunction_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSBoundFunction {
    _As_JSBoundFunction((*obj).base.ptr())
}

pub unsafe fn _As_JSBoundFunction(ptr: usize) -> *mut *mut JSBoundFunction {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSBoundFunction>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSBoundFunction_result_guard.begin() {
        *_As_JSBoundFunction_result.p() = tagged.op_arrow();
        _As_JSBoundFunction_result_guard.end();
    }
    *_As_JSBoundFunction_result.p() = tagged.op_arrow();
    _As_JSBoundFunction_result.p()
}

pub unsafe fn _As_JSCollator_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSCollator {
    _As_JSCollator((*obj).base.ptr())
}

pub unsafe fn _As_JSCollator(ptr: usize) -> *mut *mut JSCollator {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSCollator>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSCollator_result_guard.begin() {
        *_As_JSCollator_result.p() = tagged.op_arrow();
        _As_JSCollator_result_guard.end();
    }
    *_As_JSCollator_result.p() = tagged.op_arrow();
    _As_JSCollator_result.p()
}

pub unsafe fn _As_JSCollection_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSCollection {
    _As_JSCollection((*obj).base.ptr())
}

pub unsafe fn _As_JSCollection(ptr: usize) -> *mut *mut JSCollection {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSCollection>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSCollection_result_guard.begin() {
        *_As_JSCollection_result.p() = tagged.op_arrow();
        _As_JSCollection_result_guard.end();
    }
    *_As_JSCollection_result.p() = tagged.op_arrow();
    _As_JSCollection_result.p()
}

pub unsafe fn _As_JSCollectionIterator_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSCollectionIterator {
    _As_JSCollectionIterator((*obj).base.ptr())
}

pub unsafe fn _As_JSCollectionIterator(ptr: usize) -> *mut *mut JSCollectionIterator {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSCollectionIterator>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSCollectionIterator_result_guard.begin() {
        *_As_JSCollectionIterator_result.p() = tagged.op_arrow();
        _As_JSCollectionIterator_result_guard.end();
    }
    *_As_JSCollectionIterator_result.p() = tagged.op_arrow();
    _As_JSCollectionIterator_result.p()
}

pub unsafe fn _As_JSCustomElementsObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSCustomElementsObject {
    _As_JSCustomElementsObject((*obj).base.ptr())
}

pub unsafe fn _As_JSCustomElementsObject(ptr: usize) -> *mut *mut JSCustomElementsObject {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSCustomElementsObject>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSCustomElementsObject_result_guard.begin() {
        *_As_JSCustomElementsObject_result.p() = tagged.op_arrow();
        _As_JSCustomElementsObject_result_guard.end();
    }
    *_As_JSCustomElementsObject_result.p() = tagged.op_arrow();
    _As_JSCustomElementsObject_result.p()
}

pub unsafe fn _As_JSDataView_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSDataView {
    _As_JSDataView((*obj).base.ptr())
}

pub unsafe fn _As_JSDataView(ptr: usize) -> *mut *mut JSDataView {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSDataView>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSDataView_result_guard.begin() {
        *_As_JSDataView_result.p() = tagged.op_arrow();
        _As_JSDataView_result_guard.end();
    }
    *_As_JSDataView_result.p() = tagged.op_arrow();
    _As_JSDataView_result.p()
}

pub unsafe fn _As_JSDataViewOrRabGsabDataView_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSDataViewOrRabGsabDataView {
    _As_JSDataViewOrRabGsabDataView((*obj).base.ptr())
}

pub unsafe fn _As_JSDataViewOrRabGsabDataView(ptr: usize) -> *mut *mut JSDataViewOrRabGsabDataView {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSDataViewOrRabGsabDataView>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSDataViewOrRabGsabDataView_result_guard.begin() {
        *_As_JSDataViewOrRabGsabDataView_result.p() = tagged.op_arrow();
        _As_JSDataViewOrRabGsabDataView_result_guard.end();
    }
    *_As_JSDataViewOrRabGsabDataView_result.p() = tagged.op_arrow();
    _As_JSDataViewOrRabGsabDataView_result.p()
}

pub unsafe fn _As_JSDate_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSDate {
    _As_JSDate((*obj).base.ptr())
}

pub unsafe fn _As_JSDate(ptr: usize) -> *mut *mut JSDate {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSDate>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSDate_result_guard.begin() {
        *_As_JSDate_result.p() = tagged.op_arrow();
        _As_JSDate_result_guard.end();
    }
    *_As_JSDate_result.p() = tagged.op_arrow();
    _As_JSDate_result.p()
}

pub unsafe fn _As_JSDateTimeFormat_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSDateTimeFormat {
    _As_JSDateTimeFormat((*obj).base.ptr())
}

pub unsafe fn _As_JSDateTimeFormat(ptr: usize) -> *mut *mut JSDateTimeFormat {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSDateTimeFormat>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSDateTimeFormat_result_guard.begin() {
        *_As_JSDateTimeFormat_result.p() = tagged.op_arrow();
        _As_JSDateTimeFormat_result_guard.end();
    }
    *_As_JSDateTimeFormat_result.p() = tagged.op_arrow();
    _As_JSDateTimeFormat_result.p()
}

pub unsafe fn _As_JSDeferredModuleNamespace_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSDeferredModuleNamespace {
    _As_JSDeferredModuleNamespace((*obj).base.ptr())
}

pub unsafe fn _As_JSDeferredModuleNamespace(ptr: usize) -> *mut *mut JSDeferredModuleNamespace {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSDeferredModuleNamespace>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSDeferredModuleNamespace_result_guard.begin() {
        *_As_JSDeferredModuleNamespace_result.p() = tagged.op_arrow();
        _As_JSDeferredModuleNamespace_result_guard.end();
    }
    *_As_JSDeferredModuleNamespace_result.p() = tagged.op_arrow();
    _As_JSDeferredModuleNamespace_result.p()
}

pub unsafe fn _As_JSDetachedTypedArray_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSDetachedTypedArray {
    _As_JSDetachedTypedArray((*obj).base.ptr())
}

pub unsafe fn _As_JSDetachedTypedArray(ptr: usize) -> *mut *mut JSDetachedTypedArray {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSDetachedTypedArray>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSDetachedTypedArray_result_guard.begin() {
        *_As_JSDetachedTypedArray_result.p() = tagged.op_arrow();
        _As_JSDetachedTypedArray_result_guard.end();
    }
    *_As_JSDetachedTypedArray_result.p() = tagged.op_arrow();
    _As_JSDetachedTypedArray_result.p()
}

pub unsafe fn _As_JSDisplayNames_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSDisplayNames {
    _As_JSDisplayNames((*obj).base.ptr())
}

pub unsafe fn _As_JSDisplayNames(ptr: usize) -> *mut *mut JSDisplayNames {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSDisplayNames>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSDisplayNames_result_guard.begin() {
        *_As_JSDisplayNames_result.p() = tagged.op_arrow();
        _As_JSDisplayNames_result_guard.end();
    }
    *_As_JSDisplayNames_result.p() = tagged.op_arrow();
    _As_JSDisplayNames_result.p()
}

pub unsafe fn _As_JSDisposableStackBase_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSDisposableStackBase {
    _As_JSDisposableStackBase((*obj).base.ptr())
}

pub unsafe fn _As_JSDisposableStackBase(ptr: usize) -> *mut *mut JSDisposableStackBase {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSDisposableStackBase>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSDisposableStackBase_result_guard.begin() {
        *_As_JSDisposableStackBase_result.p() = tagged.op_arrow();
        _As_JSDisposableStackBase_result_guard.end();
    }
    *_As_JSDisposableStackBase_result.p() = tagged.op_arrow();
    _As_JSDisposableStackBase_result.p()
}

pub unsafe fn _As_JSDurationFormat_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSDurationFormat {
    _As_JSDurationFormat((*obj).base.ptr())
}

pub unsafe fn _As_JSDurationFormat(ptr: usize) -> *mut *mut JSDurationFormat {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSDurationFormat>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSDurationFormat_result_guard.begin() {
        *_As_JSDurationFormat_result.p() = tagged.op_arrow();
        _As_JSDurationFormat_result_guard.end();
    }
    *_As_JSDurationFormat_result.p() = tagged.op_arrow();
    _As_JSDurationFormat_result.p()
}

pub unsafe fn _As_JSExternalObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSExternalObject {
    _As_JSExternalObject((*obj).base.ptr())
}

pub unsafe fn _As_JSExternalObject(ptr: usize) -> *mut *mut JSExternalObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSExternalObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSExternalObject_result_guard.begin() {
        *_As_JSExternalObject_result.p() = tagged.op_arrow();
        _As_JSExternalObject_result_guard.end();
    }
    *_As_JSExternalObject_result.p() = tagged.op_arrow();
    _As_JSExternalObject_result.p()
}

pub unsafe fn _As_JSFinalizationRegistry_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSFinalizationRegistry {
    _As_JSFinalizationRegistry((*obj).base.ptr())
}

pub unsafe fn _As_JSFinalizationRegistry(ptr: usize) -> *mut *mut JSFinalizationRegistry {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSFinalizationRegistry>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSFinalizationRegistry_result_guard.begin() {
        *_As_JSFinalizationRegistry_result.p() = tagged.op_arrow();
        _As_JSFinalizationRegistry_result_guard.end();
    }
    *_As_JSFinalizationRegistry_result.p() = tagged.op_arrow();
    _As_JSFinalizationRegistry_result.p()
}

pub unsafe fn _As_JSFunction_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSFunction {
    _As_JSFunction((*obj).base.ptr())
}

pub unsafe fn _As_JSFunction(ptr: usize) -> *mut *mut JSFunction {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSFunction>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSFunction_result_guard.begin() {
        *_As_JSFunction_result.p() = tagged.op_arrow();
        _As_JSFunction_result_guard.end();
    }
    *_As_JSFunction_result.p() = tagged.op_arrow();
    _As_JSFunction_result.p()
}

pub unsafe fn _As_JSFunctionOrBoundFunctionOrWrappedFunction_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSFunctionOrBoundFunctionOrWrappedFunction {
    _As_JSFunctionOrBoundFunctionOrWrappedFunction((*obj).base.ptr())
}

pub unsafe fn _As_JSFunctionOrBoundFunctionOrWrappedFunction(
    ptr: usize,
) -> *mut *mut JSFunctionOrBoundFunctionOrWrappedFunction {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSFunctionOrBoundFunctionOrWrappedFunction>(
        GetObjectFromRaw(ptr as *mut rt::c_void),
    );
    if _As_JSFunctionOrBoundFunctionOrWrappedFunction_result_guard.begin() {
        *_As_JSFunctionOrBoundFunctionOrWrappedFunction_result.p() = tagged.op_arrow();
        _As_JSFunctionOrBoundFunctionOrWrappedFunction_result_guard.end();
    }
    *_As_JSFunctionOrBoundFunctionOrWrappedFunction_result.p() = tagged.op_arrow();
    _As_JSFunctionOrBoundFunctionOrWrappedFunction_result.p()
}

pub unsafe fn _As_JSFunctionWithPrototype_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSFunctionWithPrototype {
    _As_JSFunctionWithPrototype((*obj).base.ptr())
}

pub unsafe fn _As_JSFunctionWithPrototype(ptr: usize) -> *mut *mut JSFunctionWithPrototype {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSFunctionWithPrototype>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSFunctionWithPrototype_result_guard.begin() {
        *_As_JSFunctionWithPrototype_result.p() = tagged.op_arrow();
        _As_JSFunctionWithPrototype_result_guard.end();
    }
    *_As_JSFunctionWithPrototype_result.p() = tagged.op_arrow();
    _As_JSFunctionWithPrototype_result.p()
}

pub unsafe fn _As_JSFunctionWithoutPrototype_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSFunctionWithoutPrototype {
    _As_JSFunctionWithoutPrototype((*obj).base.ptr())
}

pub unsafe fn _As_JSFunctionWithoutPrototype(ptr: usize) -> *mut *mut JSFunctionWithoutPrototype {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSFunctionWithoutPrototype>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSFunctionWithoutPrototype_result_guard.begin() {
        *_As_JSFunctionWithoutPrototype_result.p() = tagged.op_arrow();
        _As_JSFunctionWithoutPrototype_result_guard.end();
    }
    *_As_JSFunctionWithoutPrototype_result.p() = tagged.op_arrow();
    _As_JSFunctionWithoutPrototype_result.p()
}

pub unsafe fn _As_JSGeneratorObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSGeneratorObject {
    _As_JSGeneratorObject((*obj).base.ptr())
}

pub unsafe fn _As_JSGeneratorObject(ptr: usize) -> *mut *mut JSGeneratorObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSGeneratorObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSGeneratorObject_result_guard.begin() {
        *_As_JSGeneratorObject_result.p() = tagged.op_arrow();
        _As_JSGeneratorObject_result_guard.end();
    }
    *_As_JSGeneratorObject_result.p() = tagged.op_arrow();
    _As_JSGeneratorObject_result.p()
}

pub unsafe fn _As_JSGlobalObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSGlobalObject {
    _As_JSGlobalObject((*obj).base.ptr())
}

pub unsafe fn _As_JSGlobalObject(ptr: usize) -> *mut *mut JSGlobalObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSGlobalObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSGlobalObject_result_guard.begin() {
        *_As_JSGlobalObject_result.p() = tagged.op_arrow();
        _As_JSGlobalObject_result_guard.end();
    }
    *_As_JSGlobalObject_result.p() = tagged.op_arrow();
    _As_JSGlobalObject_result.p()
}

pub unsafe fn _As_JSGlobalProxy_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSGlobalProxy {
    _As_JSGlobalProxy((*obj).base.ptr())
}

pub unsafe fn _As_JSGlobalProxy(ptr: usize) -> *mut *mut JSGlobalProxy {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSGlobalProxy>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSGlobalProxy_result_guard.begin() {
        *_As_JSGlobalProxy_result.p() = tagged.op_arrow();
        _As_JSGlobalProxy_result_guard.end();
    }
    *_As_JSGlobalProxy_result.p() = tagged.op_arrow();
    _As_JSGlobalProxy_result.p()
}

pub unsafe fn _As_JSIteratorConcatHelper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSIteratorConcatHelper {
    _As_JSIteratorConcatHelper((*obj).base.ptr())
}

pub unsafe fn _As_JSIteratorConcatHelper(ptr: usize) -> *mut *mut JSIteratorConcatHelper {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSIteratorConcatHelper>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSIteratorConcatHelper_result_guard.begin() {
        *_As_JSIteratorConcatHelper_result.p() = tagged.op_arrow();
        _As_JSIteratorConcatHelper_result_guard.end();
    }
    *_As_JSIteratorConcatHelper_result.p() = tagged.op_arrow();
    _As_JSIteratorConcatHelper_result.p()
}

pub unsafe fn _As_JSIteratorDropHelper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSIteratorDropHelper {
    _As_JSIteratorDropHelper((*obj).base.ptr())
}

pub unsafe fn _As_JSIteratorDropHelper(ptr: usize) -> *mut *mut JSIteratorDropHelper {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSIteratorDropHelper>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSIteratorDropHelper_result_guard.begin() {
        *_As_JSIteratorDropHelper_result.p() = tagged.op_arrow();
        _As_JSIteratorDropHelper_result_guard.end();
    }
    *_As_JSIteratorDropHelper_result.p() = tagged.op_arrow();
    _As_JSIteratorDropHelper_result.p()
}

pub unsafe fn _As_JSIteratorFilterHelper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSIteratorFilterHelper {
    _As_JSIteratorFilterHelper((*obj).base.ptr())
}

pub unsafe fn _As_JSIteratorFilterHelper(ptr: usize) -> *mut *mut JSIteratorFilterHelper {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSIteratorFilterHelper>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSIteratorFilterHelper_result_guard.begin() {
        *_As_JSIteratorFilterHelper_result.p() = tagged.op_arrow();
        _As_JSIteratorFilterHelper_result_guard.end();
    }
    *_As_JSIteratorFilterHelper_result.p() = tagged.op_arrow();
    _As_JSIteratorFilterHelper_result.p()
}

pub unsafe fn _As_JSIteratorFlatMapHelper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSIteratorFlatMapHelper {
    _As_JSIteratorFlatMapHelper((*obj).base.ptr())
}

pub unsafe fn _As_JSIteratorFlatMapHelper(ptr: usize) -> *mut *mut JSIteratorFlatMapHelper {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSIteratorFlatMapHelper>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSIteratorFlatMapHelper_result_guard.begin() {
        *_As_JSIteratorFlatMapHelper_result.p() = tagged.op_arrow();
        _As_JSIteratorFlatMapHelper_result_guard.end();
    }
    *_As_JSIteratorFlatMapHelper_result.p() = tagged.op_arrow();
    _As_JSIteratorFlatMapHelper_result.p()
}

pub unsafe fn _As_JSIteratorHelper_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSIteratorHelper {
    _As_JSIteratorHelper((*obj).base.ptr())
}

pub unsafe fn _As_JSIteratorHelper(ptr: usize) -> *mut *mut JSIteratorHelper {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSIteratorHelper>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSIteratorHelper_result_guard.begin() {
        *_As_JSIteratorHelper_result.p() = tagged.op_arrow();
        _As_JSIteratorHelper_result_guard.end();
    }
    *_As_JSIteratorHelper_result.p() = tagged.op_arrow();
    _As_JSIteratorHelper_result.p()
}

pub unsafe fn _As_JSIteratorHelperSimple_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSIteratorHelperSimple {
    _As_JSIteratorHelperSimple((*obj).base.ptr())
}

pub unsafe fn _As_JSIteratorHelperSimple(ptr: usize) -> *mut *mut JSIteratorHelperSimple {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSIteratorHelperSimple>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSIteratorHelperSimple_result_guard.begin() {
        *_As_JSIteratorHelperSimple_result.p() = tagged.op_arrow();
        _As_JSIteratorHelperSimple_result_guard.end();
    }
    *_As_JSIteratorHelperSimple_result.p() = tagged.op_arrow();
    _As_JSIteratorHelperSimple_result.p()
}

pub unsafe fn _As_JSIteratorMapHelper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSIteratorMapHelper {
    _As_JSIteratorMapHelper((*obj).base.ptr())
}

pub unsafe fn _As_JSIteratorMapHelper(ptr: usize) -> *mut *mut JSIteratorMapHelper {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSIteratorMapHelper>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSIteratorMapHelper_result_guard.begin() {
        *_As_JSIteratorMapHelper_result.p() = tagged.op_arrow();
        _As_JSIteratorMapHelper_result_guard.end();
    }
    *_As_JSIteratorMapHelper_result.p() = tagged.op_arrow();
    _As_JSIteratorMapHelper_result.p()
}

pub unsafe fn _As_JSIteratorTakeHelper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSIteratorTakeHelper {
    _As_JSIteratorTakeHelper((*obj).base.ptr())
}

pub unsafe fn _As_JSIteratorTakeHelper(ptr: usize) -> *mut *mut JSIteratorTakeHelper {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSIteratorTakeHelper>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSIteratorTakeHelper_result_guard.begin() {
        *_As_JSIteratorTakeHelper_result.p() = tagged.op_arrow();
        _As_JSIteratorTakeHelper_result_guard.end();
    }
    *_As_JSIteratorTakeHelper_result.p() = tagged.op_arrow();
    _As_JSIteratorTakeHelper_result.p()
}

pub unsafe fn _As_JSIteratorZipHelper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSIteratorZipHelper {
    _As_JSIteratorZipHelper((*obj).base.ptr())
}

pub unsafe fn _As_JSIteratorZipHelper(ptr: usize) -> *mut *mut JSIteratorZipHelper {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSIteratorZipHelper>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSIteratorZipHelper_result_guard.begin() {
        *_As_JSIteratorZipHelper_result.p() = tagged.op_arrow();
        _As_JSIteratorZipHelper_result_guard.end();
    }
    *_As_JSIteratorZipHelper_result.p() = tagged.op_arrow();
    _As_JSIteratorZipHelper_result.p()
}

pub unsafe fn _As_JSIteratorZipKeyedHelper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSIteratorZipKeyedHelper {
    _As_JSIteratorZipKeyedHelper((*obj).base.ptr())
}

pub unsafe fn _As_JSIteratorZipKeyedHelper(ptr: usize) -> *mut *mut JSIteratorZipKeyedHelper {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSIteratorZipKeyedHelper>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSIteratorZipKeyedHelper_result_guard.begin() {
        *_As_JSIteratorZipKeyedHelper_result.p() = tagged.op_arrow();
        _As_JSIteratorZipKeyedHelper_result_guard.end();
    }
    *_As_JSIteratorZipKeyedHelper_result.p() = tagged.op_arrow();
    _As_JSIteratorZipKeyedHelper_result.p()
}

pub unsafe fn _As_JSListFormat_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSListFormat {
    _As_JSListFormat((*obj).base.ptr())
}

pub unsafe fn _As_JSListFormat(ptr: usize) -> *mut *mut JSListFormat {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSListFormat>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSListFormat_result_guard.begin() {
        *_As_JSListFormat_result.p() = tagged.op_arrow();
        _As_JSListFormat_result_guard.end();
    }
    *_As_JSListFormat_result.p() = tagged.op_arrow();
    _As_JSListFormat_result.p()
}

pub unsafe fn _As_JSLocale_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSLocale {
    _As_JSLocale((*obj).base.ptr())
}

pub unsafe fn _As_JSLocale(ptr: usize) -> *mut *mut JSLocale {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSLocale>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSLocale_result_guard.begin() {
        *_As_JSLocale_result.p() = tagged.op_arrow();
        _As_JSLocale_result_guard.end();
    }
    *_As_JSLocale_result.p() = tagged.op_arrow();
    _As_JSLocale_result.p()
}

pub unsafe fn _As_JSMap_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSMap {
    _As_JSMap((*obj).base.ptr())
}

pub unsafe fn _As_JSMap(ptr: usize) -> *mut *mut JSMap {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSMap>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSMap_result_guard.begin() {
        *_As_JSMap_result.p() = tagged.op_arrow();
        _As_JSMap_result_guard.end();
    }
    *_As_JSMap_result.p() = tagged.op_arrow();
    _As_JSMap_result.p()
}

pub unsafe fn _As_JSMapIterator_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSMapIterator {
    _As_JSMapIterator((*obj).base.ptr())
}

pub unsafe fn _As_JSMapIterator(ptr: usize) -> *mut *mut JSMapIterator {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSMapIterator>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSMapIterator_result_guard.begin() {
        *_As_JSMapIterator_result.p() = tagged.op_arrow();
        _As_JSMapIterator_result_guard.end();
    }
    *_As_JSMapIterator_result.p() = tagged.op_arrow();
    _As_JSMapIterator_result.p()
}

pub unsafe fn _As_JSMessageObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSMessageObject {
    _As_JSMessageObject((*obj).base.ptr())
}

pub unsafe fn _As_JSMessageObject(ptr: usize) -> *mut *mut JSMessageObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSMessageObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSMessageObject_result_guard.begin() {
        *_As_JSMessageObject_result.p() = tagged.op_arrow();
        _As_JSMessageObject_result_guard.end();
    }
    *_As_JSMessageObject_result.p() = tagged.op_arrow();
    _As_JSMessageObject_result.p()
}

pub unsafe fn _As_JSModuleNamespace_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSModuleNamespace {
    _As_JSModuleNamespace((*obj).base.ptr())
}

pub unsafe fn _As_JSModuleNamespace(ptr: usize) -> *mut *mut JSModuleNamespace {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSModuleNamespace>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSModuleNamespace_result_guard.begin() {
        *_As_JSModuleNamespace_result.p() = tagged.op_arrow();
        _As_JSModuleNamespace_result_guard.end();
    }
    *_As_JSModuleNamespace_result.p() = tagged.op_arrow();
    _As_JSModuleNamespace_result.p()
}

pub unsafe fn _As_JSNumberFormat_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSNumberFormat {
    _As_JSNumberFormat((*obj).base.ptr())
}

pub unsafe fn _As_JSNumberFormat(ptr: usize) -> *mut *mut JSNumberFormat {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSNumberFormat>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSNumberFormat_result_guard.begin() {
        *_As_JSNumberFormat_result.p() = tagged.op_arrow();
        _As_JSNumberFormat_result_guard.end();
    }
    *_As_JSNumberFormat_result.p() = tagged.op_arrow();
    _As_JSNumberFormat_result.p()
}

pub unsafe fn _As_JSObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSObject {
    _As_JSObject((*obj).base.ptr())
}

pub unsafe fn _As_JSObject(ptr: usize) -> *mut *mut JSObject {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSObject_result_guard.begin() {
        *_As_JSObject_result.p() = tagged.op_arrow();
        _As_JSObject_result_guard.end();
    }
    *_As_JSObject_result.p() = tagged.op_arrow();
    _As_JSObject_result.p()
}

pub unsafe fn _As_JSObjectWithEmbedderSlots_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSObjectWithEmbedderSlots {
    _As_JSObjectWithEmbedderSlots((*obj).base.ptr())
}

pub unsafe fn _As_JSObjectWithEmbedderSlots(ptr: usize) -> *mut *mut JSObjectWithEmbedderSlots {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSObjectWithEmbedderSlots>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSObjectWithEmbedderSlots_result_guard.begin() {
        *_As_JSObjectWithEmbedderSlots_result.p() = tagged.op_arrow();
        _As_JSObjectWithEmbedderSlots_result_guard.end();
    }
    *_As_JSObjectWithEmbedderSlots_result.p() = tagged.op_arrow();
    _As_JSObjectWithEmbedderSlots_result.p()
}

pub unsafe fn _As_JSPluralRules_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSPluralRules {
    _As_JSPluralRules((*obj).base.ptr())
}

pub unsafe fn _As_JSPluralRules(ptr: usize) -> *mut *mut JSPluralRules {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSPluralRules>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSPluralRules_result_guard.begin() {
        *_As_JSPluralRules_result.p() = tagged.op_arrow();
        _As_JSPluralRules_result_guard.end();
    }
    *_As_JSPluralRules_result.p() = tagged.op_arrow();
    _As_JSPluralRules_result.p()
}

pub unsafe fn _As_JSPrimitiveWrapper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSPrimitiveWrapper {
    _As_JSPrimitiveWrapper((*obj).base.ptr())
}

pub unsafe fn _As_JSPrimitiveWrapper(ptr: usize) -> *mut *mut JSPrimitiveWrapper {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSPrimitiveWrapper>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSPrimitiveWrapper_result_guard.begin() {
        *_As_JSPrimitiveWrapper_result.p() = tagged.op_arrow();
        _As_JSPrimitiveWrapper_result_guard.end();
    }
    *_As_JSPrimitiveWrapper_result.p() = tagged.op_arrow();
    _As_JSPrimitiveWrapper_result.p()
}

pub unsafe fn _As_JSPromise_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSPromise {
    _As_JSPromise((*obj).base.ptr())
}

pub unsafe fn _As_JSPromise(ptr: usize) -> *mut *mut JSPromise {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSPromise>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSPromise_result_guard.begin() {
        *_As_JSPromise_result.p() = tagged.op_arrow();
        _As_JSPromise_result_guard.end();
    }
    *_As_JSPromise_result.p() = tagged.op_arrow();
    _As_JSPromise_result.p()
}

pub unsafe fn _As_JSProxy_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSProxy {
    _As_JSProxy((*obj).base.ptr())
}

pub unsafe fn _As_JSProxy(ptr: usize) -> *mut *mut JSProxy {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSProxy>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSProxy_result_guard.begin() {
        *_As_JSProxy_result.p() = tagged.op_arrow();
        _As_JSProxy_result_guard.end();
    }
    *_As_JSProxy_result.p() = tagged.op_arrow();
    _As_JSProxy_result.p()
}

pub unsafe fn _As_JSRabGsabDataView_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSRabGsabDataView {
    _As_JSRabGsabDataView((*obj).base.ptr())
}

pub unsafe fn _As_JSRabGsabDataView(ptr: usize) -> *mut *mut JSRabGsabDataView {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSRabGsabDataView>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSRabGsabDataView_result_guard.begin() {
        *_As_JSRabGsabDataView_result.p() = tagged.op_arrow();
        _As_JSRabGsabDataView_result_guard.end();
    }
    *_As_JSRabGsabDataView_result.p() = tagged.op_arrow();
    _As_JSRabGsabDataView_result.p()
}

pub unsafe fn _As_JSRawJson_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSRawJson {
    _As_JSRawJson((*obj).base.ptr())
}

pub unsafe fn _As_JSRawJson(ptr: usize) -> *mut *mut JSRawJson {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSRawJson>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSRawJson_result_guard.begin() {
        *_As_JSRawJson_result.p() = tagged.op_arrow();
        _As_JSRawJson_result_guard.end();
    }
    *_As_JSRawJson_result.p() = tagged.op_arrow();
    _As_JSRawJson_result.p()
}

pub unsafe fn _As_JSReceiver_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSReceiver {
    _As_JSReceiver((*obj).base.ptr())
}

pub unsafe fn _As_JSReceiver(ptr: usize) -> *mut *mut JSReceiver {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSReceiver>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSReceiver_result_guard.begin() {
        *_As_JSReceiver_result.p() = tagged.op_arrow();
        _As_JSReceiver_result_guard.end();
    }
    *_As_JSReceiver_result.p() = tagged.op_arrow();
    _As_JSReceiver_result.p()
}

pub unsafe fn _As_JSRegExp_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSRegExp {
    _As_JSRegExp((*obj).base.ptr())
}

pub unsafe fn _As_JSRegExp(ptr: usize) -> *mut *mut JSRegExp {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSRegExp>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSRegExp_result_guard.begin() {
        *_As_JSRegExp_result.p() = tagged.op_arrow();
        _As_JSRegExp_result_guard.end();
    }
    *_As_JSRegExp_result.p() = tagged.op_arrow();
    _As_JSRegExp_result.p()
}

pub unsafe fn _As_JSRegExpStringIterator_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSRegExpStringIterator {
    _As_JSRegExpStringIterator((*obj).base.ptr())
}

pub unsafe fn _As_JSRegExpStringIterator(ptr: usize) -> *mut *mut JSRegExpStringIterator {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSRegExpStringIterator>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSRegExpStringIterator_result_guard.begin() {
        *_As_JSRegExpStringIterator_result.p() = tagged.op_arrow();
        _As_JSRegExpStringIterator_result_guard.end();
    }
    *_As_JSRegExpStringIterator_result.p() = tagged.op_arrow();
    _As_JSRegExpStringIterator_result.p()
}

pub unsafe fn _As_JSRelativeTimeFormat_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSRelativeTimeFormat {
    _As_JSRelativeTimeFormat((*obj).base.ptr())
}

pub unsafe fn _As_JSRelativeTimeFormat(ptr: usize) -> *mut *mut JSRelativeTimeFormat {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSRelativeTimeFormat>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSRelativeTimeFormat_result_guard.begin() {
        *_As_JSRelativeTimeFormat_result.p() = tagged.op_arrow();
        _As_JSRelativeTimeFormat_result_guard.end();
    }
    *_As_JSRelativeTimeFormat_result.p() = tagged.op_arrow();
    _As_JSRelativeTimeFormat_result.p()
}

pub unsafe fn _As_JSSegmentDataObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSSegmentDataObject {
    _As_JSSegmentDataObject((*obj).base.ptr())
}

pub unsafe fn _As_JSSegmentDataObject(ptr: usize) -> *mut *mut JSSegmentDataObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSSegmentDataObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSSegmentDataObject_result_guard.begin() {
        *_As_JSSegmentDataObject_result.p() = tagged.op_arrow();
        _As_JSSegmentDataObject_result_guard.end();
    }
    *_As_JSSegmentDataObject_result.p() = tagged.op_arrow();
    _As_JSSegmentDataObject_result.p()
}

pub unsafe fn _As_JSSegmentDataObjectWithIsWordLike_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSSegmentDataObjectWithIsWordLike {
    _As_JSSegmentDataObjectWithIsWordLike((*obj).base.ptr())
}

pub unsafe fn _As_JSSegmentDataObjectWithIsWordLike(ptr: usize) -> *mut *mut JSSegmentDataObjectWithIsWordLike {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSSegmentDataObjectWithIsWordLike>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSSegmentDataObjectWithIsWordLike_result_guard.begin() {
        *_As_JSSegmentDataObjectWithIsWordLike_result.p() = tagged.op_arrow();
        _As_JSSegmentDataObjectWithIsWordLike_result_guard.end();
    }
    *_As_JSSegmentDataObjectWithIsWordLike_result.p() = tagged.op_arrow();
    _As_JSSegmentDataObjectWithIsWordLike_result.p()
}

pub unsafe fn _As_JSSegmentIterator_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSSegmentIterator {
    _As_JSSegmentIterator((*obj).base.ptr())
}

pub unsafe fn _As_JSSegmentIterator(ptr: usize) -> *mut *mut JSSegmentIterator {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSSegmentIterator>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSSegmentIterator_result_guard.begin() {
        *_As_JSSegmentIterator_result.p() = tagged.op_arrow();
        _As_JSSegmentIterator_result_guard.end();
    }
    *_As_JSSegmentIterator_result.p() = tagged.op_arrow();
    _As_JSSegmentIterator_result.p()
}

pub unsafe fn _As_JSSegmenter_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSSegmenter {
    _As_JSSegmenter((*obj).base.ptr())
}

pub unsafe fn _As_JSSegmenter(ptr: usize) -> *mut *mut JSSegmenter {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSSegmenter>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSSegmenter_result_guard.begin() {
        *_As_JSSegmenter_result.p() = tagged.op_arrow();
        _As_JSSegmenter_result_guard.end();
    }
    *_As_JSSegmenter_result.p() = tagged.op_arrow();
    _As_JSSegmenter_result.p()
}

pub unsafe fn _As_JSSegments_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSSegments {
    _As_JSSegments((*obj).base.ptr())
}

pub unsafe fn _As_JSSegments(ptr: usize) -> *mut *mut JSSegments {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSSegments>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSSegments_result_guard.begin() {
        *_As_JSSegments_result.p() = tagged.op_arrow();
        _As_JSSegments_result_guard.end();
    }
    *_As_JSSegments_result.p() = tagged.op_arrow();
    _As_JSSegments_result.p()
}

pub unsafe fn _As_JSSet_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSSet {
    _As_JSSet((*obj).base.ptr())
}

pub unsafe fn _As_JSSet(ptr: usize) -> *mut *mut JSSet {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSSet>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSSet_result_guard.begin() {
        *_As_JSSet_result.p() = tagged.op_arrow();
        _As_JSSet_result_guard.end();
    }
    *_As_JSSet_result.p() = tagged.op_arrow();
    _As_JSSet_result.p()
}

pub unsafe fn _As_JSSetIterator_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSSetIterator {
    _As_JSSetIterator((*obj).base.ptr())
}

pub unsafe fn _As_JSSetIterator(ptr: usize) -> *mut *mut JSSetIterator {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSSetIterator>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSSetIterator_result_guard.begin() {
        *_As_JSSetIterator_result.p() = tagged.op_arrow();
        _As_JSSetIterator_result_guard.end();
    }
    *_As_JSSetIterator_result.p() = tagged.op_arrow();
    _As_JSSetIterator_result.p()
}

pub unsafe fn _As_JSShadowRealm_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSShadowRealm {
    _As_JSShadowRealm((*obj).base.ptr())
}

pub unsafe fn _As_JSShadowRealm(ptr: usize) -> *mut *mut JSShadowRealm {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSShadowRealm>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSShadowRealm_result_guard.begin() {
        *_As_JSShadowRealm_result.p() = tagged.op_arrow();
        _As_JSShadowRealm_result_guard.end();
    }
    *_As_JSShadowRealm_result.p() = tagged.op_arrow();
    _As_JSShadowRealm_result.p()
}

pub unsafe fn _As_JSSpecialObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSSpecialObject {
    _As_JSSpecialObject((*obj).base.ptr())
}

pub unsafe fn _As_JSSpecialObject(ptr: usize) -> *mut *mut JSSpecialObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSSpecialObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSSpecialObject_result_guard.begin() {
        *_As_JSSpecialObject_result.p() = tagged.op_arrow();
        _As_JSSpecialObject_result_guard.end();
    }
    *_As_JSSpecialObject_result.p() = tagged.op_arrow();
    _As_JSSpecialObject_result.p()
}

pub unsafe fn _As_JSStringIterator_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSStringIterator {
    _As_JSStringIterator((*obj).base.ptr())
}

pub unsafe fn _As_JSStringIterator(ptr: usize) -> *mut *mut JSStringIterator {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSStringIterator>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSStringIterator_result_guard.begin() {
        *_As_JSStringIterator_result.p() = tagged.op_arrow();
        _As_JSStringIterator_result_guard.end();
    }
    *_As_JSStringIterator_result.p() = tagged.op_arrow();
    _As_JSStringIterator_result.p()
}

pub unsafe fn _As_JSSyncDisposableStack_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSSyncDisposableStack {
    _As_JSSyncDisposableStack((*obj).base.ptr())
}

pub unsafe fn _As_JSSyncDisposableStack(ptr: usize) -> *mut *mut JSSyncDisposableStack {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSSyncDisposableStack>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSSyncDisposableStack_result_guard.begin() {
        *_As_JSSyncDisposableStack_result.p() = tagged.op_arrow();
        _As_JSSyncDisposableStack_result_guard.end();
    }
    *_As_JSSyncDisposableStack_result.p() = tagged.op_arrow();
    _As_JSSyncDisposableStack_result.p()
}

pub unsafe fn _As_JSTemporalDuration_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSTemporalDuration {
    _As_JSTemporalDuration((*obj).base.ptr())
}

pub unsafe fn _As_JSTemporalDuration(ptr: usize) -> *mut *mut JSTemporalDuration {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSTemporalDuration>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSTemporalDuration_result_guard.begin() {
        *_As_JSTemporalDuration_result.p() = tagged.op_arrow();
        _As_JSTemporalDuration_result_guard.end();
    }
    *_As_JSTemporalDuration_result.p() = tagged.op_arrow();
    _As_JSTemporalDuration_result.p()
}

pub unsafe fn _As_JSTemporalInstant_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSTemporalInstant {
    _As_JSTemporalInstant((*obj).base.ptr())
}

pub unsafe fn _As_JSTemporalInstant(ptr: usize) -> *mut *mut JSTemporalInstant {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSTemporalInstant>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSTemporalInstant_result_guard.begin() {
        *_As_JSTemporalInstant_result.p() = tagged.op_arrow();
        _As_JSTemporalInstant_result_guard.end();
    }
    *_As_JSTemporalInstant_result.p() = tagged.op_arrow();
    _As_JSTemporalInstant_result.p()
}

pub unsafe fn _As_JSTemporalPlainDate_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSTemporalPlainDate {
    _As_JSTemporalPlainDate((*obj).base.ptr())
}

pub unsafe fn _As_JSTemporalPlainDate(ptr: usize) -> *mut *mut JSTemporalPlainDate {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSTemporalPlainDate>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSTemporalPlainDate_result_guard.begin() {
        *_As_JSTemporalPlainDate_result.p() = tagged.op_arrow();
        _As_JSTemporalPlainDate_result_guard.end();
    }
    *_As_JSTemporalPlainDate_result.p() = tagged.op_arrow();
    _As_JSTemporalPlainDate_result.p()
}

pub unsafe fn _As_JSTemporalPlainDateTime_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSTemporalPlainDateTime {
    _As_JSTemporalPlainDateTime((*obj).base.ptr())
}

pub unsafe fn _As_JSTemporalPlainDateTime(ptr: usize) -> *mut *mut JSTemporalPlainDateTime {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSTemporalPlainDateTime>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSTemporalPlainDateTime_result_guard.begin() {
        *_As_JSTemporalPlainDateTime_result.p() = tagged.op_arrow();
        _As_JSTemporalPlainDateTime_result_guard.end();
    }
    *_As_JSTemporalPlainDateTime_result.p() = tagged.op_arrow();
    _As_JSTemporalPlainDateTime_result.p()
}

pub unsafe fn _As_JSTemporalPlainMonthDay_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSTemporalPlainMonthDay {
    _As_JSTemporalPlainMonthDay((*obj).base.ptr())
}

pub unsafe fn _As_JSTemporalPlainMonthDay(ptr: usize) -> *mut *mut JSTemporalPlainMonthDay {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSTemporalPlainMonthDay>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSTemporalPlainMonthDay_result_guard.begin() {
        *_As_JSTemporalPlainMonthDay_result.p() = tagged.op_arrow();
        _As_JSTemporalPlainMonthDay_result_guard.end();
    }
    *_As_JSTemporalPlainMonthDay_result.p() = tagged.op_arrow();
    _As_JSTemporalPlainMonthDay_result.p()
}

pub unsafe fn _As_JSTemporalPlainTime_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSTemporalPlainTime {
    _As_JSTemporalPlainTime((*obj).base.ptr())
}

pub unsafe fn _As_JSTemporalPlainTime(ptr: usize) -> *mut *mut JSTemporalPlainTime {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSTemporalPlainTime>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSTemporalPlainTime_result_guard.begin() {
        *_As_JSTemporalPlainTime_result.p() = tagged.op_arrow();
        _As_JSTemporalPlainTime_result_guard.end();
    }
    *_As_JSTemporalPlainTime_result.p() = tagged.op_arrow();
    _As_JSTemporalPlainTime_result.p()
}

pub unsafe fn _As_JSTemporalPlainYearMonth_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSTemporalPlainYearMonth {
    _As_JSTemporalPlainYearMonth((*obj).base.ptr())
}

pub unsafe fn _As_JSTemporalPlainYearMonth(ptr: usize) -> *mut *mut JSTemporalPlainYearMonth {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSTemporalPlainYearMonth>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSTemporalPlainYearMonth_result_guard.begin() {
        *_As_JSTemporalPlainYearMonth_result.p() = tagged.op_arrow();
        _As_JSTemporalPlainYearMonth_result_guard.end();
    }
    *_As_JSTemporalPlainYearMonth_result.p() = tagged.op_arrow();
    _As_JSTemporalPlainYearMonth_result.p()
}

pub unsafe fn _As_JSTemporalZonedDateTime_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSTemporalZonedDateTime {
    _As_JSTemporalZonedDateTime((*obj).base.ptr())
}

pub unsafe fn _As_JSTemporalZonedDateTime(ptr: usize) -> *mut *mut JSTemporalZonedDateTime {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSTemporalZonedDateTime>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSTemporalZonedDateTime_result_guard.begin() {
        *_As_JSTemporalZonedDateTime_result.p() = tagged.op_arrow();
        _As_JSTemporalZonedDateTime_result_guard.end();
    }
    *_As_JSTemporalZonedDateTime_result.p() = tagged.op_arrow();
    _As_JSTemporalZonedDateTime_result.p()
}

pub unsafe fn _As_JSTypedArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSTypedArray {
    _As_JSTypedArray((*obj).base.ptr())
}

pub unsafe fn _As_JSTypedArray(ptr: usize) -> *mut *mut JSTypedArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSTypedArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSTypedArray_result_guard.begin() {
        *_As_JSTypedArray_result.p() = tagged.op_arrow();
        _As_JSTypedArray_result_guard.end();
    }
    *_As_JSTypedArray_result.p() = tagged.op_arrow();
    _As_JSTypedArray_result.p()
}

pub unsafe fn _As_JSV8BreakIterator_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSV8BreakIterator {
    _As_JSV8BreakIterator((*obj).base.ptr())
}

pub unsafe fn _As_JSV8BreakIterator(ptr: usize) -> *mut *mut JSV8BreakIterator {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSV8BreakIterator>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSV8BreakIterator_result_guard.begin() {
        *_As_JSV8BreakIterator_result.p() = tagged.op_arrow();
        _As_JSV8BreakIterator_result_guard.end();
    }
    *_As_JSV8BreakIterator_result.p() = tagged.op_arrow();
    _As_JSV8BreakIterator_result.p()
}

pub unsafe fn _As_JSValidIteratorWrapper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut JSValidIteratorWrapper {
    _As_JSValidIteratorWrapper((*obj).base.ptr())
}

pub unsafe fn _As_JSValidIteratorWrapper(ptr: usize) -> *mut *mut JSValidIteratorWrapper {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSValidIteratorWrapper>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_JSValidIteratorWrapper_result_guard.begin() {
        *_As_JSValidIteratorWrapper_result.p() = tagged.op_arrow();
        _As_JSValidIteratorWrapper_result_guard.end();
    }
    *_As_JSValidIteratorWrapper_result.p() = tagged.op_arrow();
    _As_JSValidIteratorWrapper_result.p()
}

pub unsafe fn _As_JSWeakCollection_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSWeakCollection {
    _As_JSWeakCollection((*obj).base.ptr())
}

pub unsafe fn _As_JSWeakCollection(ptr: usize) -> *mut *mut JSWeakCollection {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSWeakCollection>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSWeakCollection_result_guard.begin() {
        *_As_JSWeakCollection_result.p() = tagged.op_arrow();
        _As_JSWeakCollection_result_guard.end();
    }
    *_As_JSWeakCollection_result.p() = tagged.op_arrow();
    _As_JSWeakCollection_result.p()
}

pub unsafe fn _As_JSWeakMap_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSWeakMap {
    _As_JSWeakMap((*obj).base.ptr())
}

pub unsafe fn _As_JSWeakMap(ptr: usize) -> *mut *mut JSWeakMap {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSWeakMap>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSWeakMap_result_guard.begin() {
        *_As_JSWeakMap_result.p() = tagged.op_arrow();
        _As_JSWeakMap_result_guard.end();
    }
    *_As_JSWeakMap_result.p() = tagged.op_arrow();
    _As_JSWeakMap_result.p()
}

pub unsafe fn _As_JSWeakRef_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSWeakRef {
    _As_JSWeakRef((*obj).base.ptr())
}

pub unsafe fn _As_JSWeakRef(ptr: usize) -> *mut *mut JSWeakRef {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSWeakRef>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSWeakRef_result_guard.begin() {
        *_As_JSWeakRef_result.p() = tagged.op_arrow();
        _As_JSWeakRef_result_guard.end();
    }
    *_As_JSWeakRef_result.p() = tagged.op_arrow();
    _As_JSWeakRef_result.p()
}

pub unsafe fn _As_JSWeakSet_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSWeakSet {
    _As_JSWeakSet((*obj).base.ptr())
}

pub unsafe fn _As_JSWeakSet(ptr: usize) -> *mut *mut JSWeakSet {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<JSWeakSet>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSWeakSet_result_guard.begin() {
        *_As_JSWeakSet_result.p() = tagged.op_arrow();
        _As_JSWeakSet_result_guard.end();
    }
    *_As_JSWeakSet_result.p() = tagged.op_arrow();
    _As_JSWeakSet_result.p()
}

pub unsafe fn _As_JSWrappedFunction_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut JSWrappedFunction {
    _As_JSWrappedFunction((*obj).base.ptr())
}

pub unsafe fn _As_JSWrappedFunction(ptr: usize) -> *mut *mut JSWrappedFunction {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<JSWrappedFunction>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_JSWrappedFunction_result_guard.begin() {
        *_As_JSWrappedFunction_result.p() = tagged.op_arrow();
        _As_JSWrappedFunction_result_guard.end();
    }
    *_As_JSWrappedFunction_result.p() = tagged.op_arrow();
    _As_JSWrappedFunction_result.p()
}

pub unsafe fn _As_LoadHandler_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut LoadHandler {
    _As_LoadHandler((*obj).base.ptr())
}

pub unsafe fn _As_LoadHandler(ptr: usize) -> *mut *mut LoadHandler {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<LoadHandler>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_LoadHandler_result_guard.begin() {
        *_As_LoadHandler_result.p() = tagged.op_arrow();
        _As_LoadHandler_result_guard.end();
    }
    *_As_LoadHandler_result.p() = tagged.op_arrow();
    _As_LoadHandler_result.p()
}

pub unsafe fn _As_Map_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Map { _As_Map((*obj).base.ptr()) }

pub unsafe fn _As_Map(ptr: usize) -> *mut *mut Map {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Map>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Map_result_guard.begin() {
        *_As_Map_result.p() = tagged.op_arrow();
        _As_Map_result_guard.end();
    }
    *_As_Map_result.p() = tagged.op_arrow();
    _As_Map_result.p()
}

pub unsafe fn _As_MegaDomHandler_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut MegaDomHandler {
    _As_MegaDomHandler((*obj).base.ptr())
}

pub unsafe fn _As_MegaDomHandler(ptr: usize) -> *mut *mut MegaDomHandler {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<MegaDomHandler>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_MegaDomHandler_result_guard.begin() {
        *_As_MegaDomHandler_result.p() = tagged.op_arrow();
        _As_MegaDomHandler_result_guard.end();
    }
    *_As_MegaDomHandler_result.p() = tagged.op_arrow();
    _As_MegaDomHandler_result.p()
}

pub unsafe fn _As_Microtask_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Microtask {
    _As_Microtask((*obj).base.ptr())
}

pub unsafe fn _As_Microtask(ptr: usize) -> *mut *mut Microtask {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Microtask>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Microtask_result_guard.begin() {
        *_As_Microtask_result.p() = tagged.op_arrow();
        _As_Microtask_result_guard.end();
    }
    *_As_Microtask_result.p() = tagged.op_arrow();
    _As_Microtask_result.p()
}

pub unsafe fn _As_Module_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Module {
    _As_Module((*obj).base.ptr())
}

pub unsafe fn _As_Module(ptr: usize) -> *mut *mut Module {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Module>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Module_result_guard.begin() {
        *_As_Module_result.p() = tagged.op_arrow();
        _As_Module_result_guard.end();
    }
    *_As_Module_result.p() = tagged.op_arrow();
    _As_Module_result.p()
}

pub unsafe fn _As_Name_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Name {
    _As_Name((*obj).base.ptr())
}

pub unsafe fn _As_Name(ptr: usize) -> *mut *mut Name {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Name>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Name_result_guard.begin() {
        *_As_Name_result.p() = tagged.op_arrow();
        _As_Name_result_guard.end();
    }
    *_As_Name_result.p() = tagged.op_arrow();
    _As_Name_result.p()
}

pub unsafe fn _As_NameDictionary_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut NameDictionary {
    _As_NameDictionary((*obj).base.ptr())
}

pub unsafe fn _As_NameDictionary(ptr: usize) -> *mut *mut NameDictionary {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<NameDictionary>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_NameDictionary_result_guard.begin() {
        *_As_NameDictionary_result.p() = tagged.op_arrow();
        _As_NameDictionary_result_guard.end();
    }
    *_As_NameDictionary_result.p() = tagged.op_arrow();
    _As_NameDictionary_result.p()
}

pub unsafe fn _As_NameToIndexHashTable_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut NameToIndexHashTable {
    _As_NameToIndexHashTable((*obj).base.ptr())
}

pub unsafe fn _As_NameToIndexHashTable(ptr: usize) -> *mut *mut NameToIndexHashTable {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<NameToIndexHashTable>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_NameToIndexHashTable_result_guard.begin() {
        *_As_NameToIndexHashTable_result.p() = tagged.op_arrow();
        _As_NameToIndexHashTable_result_guard.end();
    }
    *_As_NameToIndexHashTable_result.p() = tagged.op_arrow();
    _As_NameToIndexHashTable_result.p()
}

pub unsafe fn _As_NativeContext_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut NativeContext {
    _As_NativeContext((*obj).base.ptr())
}

pub unsafe fn _As_NativeContext(ptr: usize) -> *mut *mut NativeContext {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<NativeContext>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_NativeContext_result_guard.begin() {
        *_As_NativeContext_result.p() = tagged.op_arrow();
        _As_NativeContext_result_guard.end();
    }
    *_As_NativeContext_result.p() = tagged.op_arrow();
    _As_NativeContext_result.p()
}

pub unsafe fn _As_NormalizedMapCache_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut NormalizedMapCache {
    _As_NormalizedMapCache((*obj).base.ptr())
}

pub unsafe fn _As_NormalizedMapCache(ptr: usize) -> *mut *mut NormalizedMapCache {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<NormalizedMapCache>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_NormalizedMapCache_result_guard.begin() {
        *_As_NormalizedMapCache_result.p() = tagged.op_arrow();
        _As_NormalizedMapCache_result_guard.end();
    }
    *_As_NormalizedMapCache_result.p() = tagged.op_arrow();
    _As_NormalizedMapCache_result.p()
}

pub unsafe fn _As_NumberDictionary_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut NumberDictionary {
    _As_NumberDictionary((*obj).base.ptr())
}

pub unsafe fn _As_NumberDictionary(ptr: usize) -> *mut *mut NumberDictionary {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<NumberDictionary>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_NumberDictionary_result_guard.begin() {
        *_As_NumberDictionary_result.p() = tagged.op_arrow();
        _As_NumberDictionary_result_guard.end();
    }
    *_As_NumberDictionary_result.p() = tagged.op_arrow();
    _As_NumberDictionary_result.p()
}

pub unsafe fn _As_ObjectBoilerplateDescription_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut ObjectBoilerplateDescription {
    _As_ObjectBoilerplateDescription((*obj).base.ptr())
}

pub unsafe fn _As_ObjectBoilerplateDescription(ptr: usize) -> *mut *mut ObjectBoilerplateDescription {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ObjectBoilerplateDescription>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_ObjectBoilerplateDescription_result_guard.begin() {
        *_As_ObjectBoilerplateDescription_result.p() = tagged.op_arrow();
        _As_ObjectBoilerplateDescription_result_guard.end();
    }
    *_As_ObjectBoilerplateDescription_result.p() = tagged.op_arrow();
    _As_ObjectBoilerplateDescription_result.p()
}

pub unsafe fn _As_ObjectHashSet_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut ObjectHashSet {
    _As_ObjectHashSet((*obj).base.ptr())
}

pub unsafe fn _As_ObjectHashSet(ptr: usize) -> *mut *mut ObjectHashSet {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<ObjectHashSet>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ObjectHashSet_result_guard.begin() {
        *_As_ObjectHashSet_result.p() = tagged.op_arrow();
        _As_ObjectHashSet_result_guard.end();
    }
    *_As_ObjectHashSet_result.p() = tagged.op_arrow();
    _As_ObjectHashSet_result.p()
}

pub unsafe fn _As_ObjectHashTable_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut ObjectHashTable {
    _As_ObjectHashTable((*obj).base.ptr())
}

pub unsafe fn _As_ObjectHashTable(ptr: usize) -> *mut *mut ObjectHashTable {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<ObjectHashTable>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ObjectHashTable_result_guard.begin() {
        *_As_ObjectHashTable_result.p() = tagged.op_arrow();
        _As_ObjectHashTable_result_guard.end();
    }
    *_As_ObjectHashTable_result.p() = tagged.op_arrow();
    _As_ObjectHashTable_result.p()
}

pub unsafe fn _As_ObjectTemplateInfo_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut ObjectTemplateInfo {
    _As_ObjectTemplateInfo((*obj).base.ptr())
}

pub unsafe fn _As_ObjectTemplateInfo(ptr: usize) -> *mut *mut ObjectTemplateInfo {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<ObjectTemplateInfo>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ObjectTemplateInfo_result_guard.begin() {
        *_As_ObjectTemplateInfo_result.p() = tagged.op_arrow();
        _As_ObjectTemplateInfo_result_guard.end();
    }
    *_As_ObjectTemplateInfo_result.p() = tagged.op_arrow();
    _As_ObjectTemplateInfo_result.p()
}

pub unsafe fn _As_ObjectTwoHashTable_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut ObjectTwoHashTable {
    _As_ObjectTwoHashTable((*obj).base.ptr())
}

pub unsafe fn _As_ObjectTwoHashTable(ptr: usize) -> *mut *mut ObjectTwoHashTable {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<ObjectTwoHashTable>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ObjectTwoHashTable_result_guard.begin() {
        *_As_ObjectTwoHashTable_result.p() = tagged.op_arrow();
        _As_ObjectTwoHashTable_result_guard.end();
    }
    *_As_ObjectTwoHashTable_result.p() = tagged.op_arrow();
    _As_ObjectTwoHashTable_result.p()
}

pub unsafe fn _As_Oddball_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Oddball {
    _As_Oddball((*obj).base.ptr())
}

pub unsafe fn _As_Oddball(ptr: usize) -> *mut *mut Oddball {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Oddball>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Oddball_result_guard.begin() {
        *_As_Oddball_result.p() = tagged.op_arrow();
        _As_Oddball_result_guard.end();
    }
    *_As_Oddball_result.p() = tagged.op_arrow();
    _As_Oddball_result.p()
}

pub unsafe fn _As_OnHeapBasicBlockProfilerData_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut OnHeapBasicBlockProfilerData {
    _As_OnHeapBasicBlockProfilerData((*obj).base.ptr())
}

pub unsafe fn _As_OnHeapBasicBlockProfilerData(ptr: usize) -> *mut *mut OnHeapBasicBlockProfilerData {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<OnHeapBasicBlockProfilerData>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_OnHeapBasicBlockProfilerData_result_guard.begin() {
        *_As_OnHeapBasicBlockProfilerData_result.p() = tagged.op_arrow();
        _As_OnHeapBasicBlockProfilerData_result_guard.end();
    }
    *_As_OnHeapBasicBlockProfilerData_result.p() = tagged.op_arrow();
    _As_OnHeapBasicBlockProfilerData_result.p()
}

pub unsafe fn _As_OrderedHashMap_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut OrderedHashMap {
    _As_OrderedHashMap((*obj).base.ptr())
}

pub unsafe fn _As_OrderedHashMap(ptr: usize) -> *mut *mut OrderedHashMap {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<OrderedHashMap>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_OrderedHashMap_result_guard.begin() {
        *_As_OrderedHashMap_result.p() = tagged.op_arrow();
        _As_OrderedHashMap_result_guard.end();
    }
    *_As_OrderedHashMap_result.p() = tagged.op_arrow();
    _As_OrderedHashMap_result.p()
}

pub unsafe fn _As_OrderedHashSet_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut OrderedHashSet {
    _As_OrderedHashSet((*obj).base.ptr())
}

pub unsafe fn _As_OrderedHashSet(ptr: usize) -> *mut *mut OrderedHashSet {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<OrderedHashSet>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_OrderedHashSet_result_guard.begin() {
        *_As_OrderedHashSet_result.p() = tagged.op_arrow();
        _As_OrderedHashSet_result_guard.end();
    }
    *_As_OrderedHashSet_result.p() = tagged.op_arrow();
    _As_OrderedHashSet_result.p()
}

pub unsafe fn _As_OrderedNameDictionary_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut OrderedNameDictionary {
    _As_OrderedNameDictionary((*obj).base.ptr())
}

pub unsafe fn _As_OrderedNameDictionary(ptr: usize) -> *mut *mut OrderedNameDictionary {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<OrderedNameDictionary>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_OrderedNameDictionary_result_guard.begin() {
        *_As_OrderedNameDictionary_result.p() = tagged.op_arrow();
        _As_OrderedNameDictionary_result_guard.end();
    }
    *_As_OrderedNameDictionary_result.p() = tagged.op_arrow();
    _As_OrderedNameDictionary_result.p()
}

pub unsafe fn _As_PreparseData_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut PreparseData {
    _As_PreparseData((*obj).base.ptr())
}

pub unsafe fn _As_PreparseData(ptr: usize) -> *mut *mut PreparseData {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<PreparseData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_PreparseData_result_guard.begin() {
        *_As_PreparseData_result.p() = tagged.op_arrow();
        _As_PreparseData_result_guard.end();
    }
    *_As_PreparseData_result.p() = tagged.op_arrow();
    _As_PreparseData_result.p()
}

pub unsafe fn _As_PrimitiveHeapObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut PrimitiveHeapObject {
    _As_PrimitiveHeapObject((*obj).base.ptr())
}

pub unsafe fn _As_PrimitiveHeapObject(ptr: usize) -> *mut *mut PrimitiveHeapObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<PrimitiveHeapObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_PrimitiveHeapObject_result_guard.begin() {
        *_As_PrimitiveHeapObject_result.p() = tagged.op_arrow();
        _As_PrimitiveHeapObject_result_guard.end();
    }
    *_As_PrimitiveHeapObject_result.p() = tagged.op_arrow();
    _As_PrimitiveHeapObject_result.p()
}

pub unsafe fn _As_PromiseReactionJobTask_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut PromiseReactionJobTask {
    _As_PromiseReactionJobTask((*obj).base.ptr())
}

pub unsafe fn _As_PromiseReactionJobTask(ptr: usize) -> *mut *mut PromiseReactionJobTask {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<PromiseReactionJobTask>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_PromiseReactionJobTask_result_guard.begin() {
        *_As_PromiseReactionJobTask_result.p() = tagged.op_arrow();
        _As_PromiseReactionJobTask_result_guard.end();
    }
    *_As_PromiseReactionJobTask_result.p() = tagged.op_arrow();
    _As_PromiseReactionJobTask_result.p()
}

pub unsafe fn _As_PropertyArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut PropertyArray {
    _As_PropertyArray((*obj).base.ptr())
}

pub unsafe fn _As_PropertyArray(ptr: usize) -> *mut *mut PropertyArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_PropertyArray_result_guard.begin() {
        *_As_PropertyArray_result.p() = tagged.op_arrow();
        _As_PropertyArray_result_guard.end();
    }
    *_As_PropertyArray_result.p() = tagged.op_arrow();
    _As_PropertyArray_result.p()
}

pub unsafe fn _As_PropertyCell_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut PropertyCell {
    _As_PropertyCell((*obj).base.ptr())
}

pub unsafe fn _As_PropertyCell(ptr: usize) -> *mut *mut PropertyCell {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<PropertyCell>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_PropertyCell_result_guard.begin() {
        *_As_PropertyCell_result.p() = tagged.op_arrow();
        _As_PropertyCell_result_guard.end();
    }
    *_As_PropertyCell_result.p() = tagged.op_arrow();
    _As_PropertyCell_result.p()
}

pub unsafe fn _As_RegExpMatchInfo_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut RegExpMatchInfo {
    _As_RegExpMatchInfo((*obj).base.ptr())
}

pub unsafe fn _As_RegExpMatchInfo(ptr: usize) -> *mut *mut RegExpMatchInfo {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<RegExpMatchInfo>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_RegExpMatchInfo_result_guard.begin() {
        *_As_RegExpMatchInfo_result.p() = tagged.op_arrow();
        _As_RegExpMatchInfo_result_guard.end();
    }
    *_As_RegExpMatchInfo_result.p() = tagged.op_arrow();
    _As_RegExpMatchInfo_result.p()
}

pub unsafe fn _As_RegisteredSymbolTable_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut RegisteredSymbolTable {
    _As_RegisteredSymbolTable((*obj).base.ptr())
}

pub unsafe fn _As_RegisteredSymbolTable(ptr: usize) -> *mut *mut RegisteredSymbolTable {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<RegisteredSymbolTable>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_RegisteredSymbolTable_result_guard.begin() {
        *_As_RegisteredSymbolTable_result.p() = tagged.op_arrow();
        _As_RegisteredSymbolTable_result_guard.end();
    }
    *_As_RegisteredSymbolTable_result.p() = tagged.op_arrow();
    _As_RegisteredSymbolTable_result.p()
}

pub unsafe fn _As_ScopeInfo_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut ScopeInfo {
    _As_ScopeInfo((*obj).base.ptr())
}

pub unsafe fn _As_ScopeInfo(ptr: usize) -> *mut *mut ScopeInfo {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ScopeInfo>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ScopeInfo_result_guard.begin() {
        *_As_ScopeInfo_result.p() = tagged.op_arrow();
        _As_ScopeInfo_result_guard.end();
    }
    *_As_ScopeInfo_result.p() = tagged.op_arrow();
    _As_ScopeInfo_result.p()
}

pub unsafe fn _As_ScriptContextTable_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut ScriptContextTable {
    _As_ScriptContextTable((*obj).base.ptr())
}

pub unsafe fn _As_ScriptContextTable(ptr: usize) -> *mut *mut ScriptContextTable {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<ScriptContextTable>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ScriptContextTable_result_guard.begin() {
        *_As_ScriptContextTable_result.p() = tagged.op_arrow();
        _As_ScriptContextTable_result_guard.end();
    }
    *_As_ScriptContextTable_result.p() = tagged.op_arrow();
    _As_ScriptContextTable_result.p()
}

pub unsafe fn _As_SeqOneByteString_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut SeqOneByteString {
    _As_SeqOneByteString((*obj).base.ptr())
}

pub unsafe fn _As_SeqOneByteString(ptr: usize) -> *mut *mut SeqOneByteString {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<SeqOneByteString>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SeqOneByteString_result_guard.begin() {
        *_As_SeqOneByteString_result.p() = tagged.op_arrow();
        _As_SeqOneByteString_result_guard.end();
    }
    *_As_SeqOneByteString_result.p() = tagged.op_arrow();
    _As_SeqOneByteString_result.p()
}

pub unsafe fn _As_SeqString_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut SeqString {
    _As_SeqString((*obj).base.ptr())
}

pub unsafe fn _As_SeqString(ptr: usize) -> *mut *mut SeqString {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<SeqString>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SeqString_result_guard.begin() {
        *_As_SeqString_result.p() = tagged.op_arrow();
        _As_SeqString_result_guard.end();
    }
    *_As_SeqString_result.p() = tagged.op_arrow();
    _As_SeqString_result.p()
}

pub unsafe fn _As_SeqTwoByteString_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut SeqTwoByteString {
    _As_SeqTwoByteString((*obj).base.ptr())
}

pub unsafe fn _As_SeqTwoByteString(ptr: usize) -> *mut *mut SeqTwoByteString {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<SeqTwoByteString>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SeqTwoByteString_result_guard.begin() {
        *_As_SeqTwoByteString_result.p() = tagged.op_arrow();
        _As_SeqTwoByteString_result_guard.end();
    }
    *_As_SeqTwoByteString_result.p() = tagged.op_arrow();
    _As_SeqTwoByteString_result.p()
}

pub unsafe fn _As_SharedFunctionInfo_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut SharedFunctionInfo {
    _As_SharedFunctionInfo((*obj).base.ptr())
}

pub unsafe fn _As_SharedFunctionInfo(ptr: usize) -> *mut *mut SharedFunctionInfo {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SharedFunctionInfo_result_guard.begin() {
        *_As_SharedFunctionInfo_result.p() = tagged.op_arrow();
        _As_SharedFunctionInfo_result_guard.end();
    }
    *_As_SharedFunctionInfo_result.p() = tagged.op_arrow();
    _As_SharedFunctionInfo_result.p()
}

pub unsafe fn _As_SimpleNameDictionary_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut SimpleNameDictionary {
    _As_SimpleNameDictionary((*obj).base.ptr())
}

pub unsafe fn _As_SimpleNameDictionary(ptr: usize) -> *mut *mut SimpleNameDictionary {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<SimpleNameDictionary>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_SimpleNameDictionary_result_guard.begin() {
        *_As_SimpleNameDictionary_result.p() = tagged.op_arrow();
        _As_SimpleNameDictionary_result_guard.end();
    }
    *_As_SimpleNameDictionary_result.p() = tagged.op_arrow();
    _As_SimpleNameDictionary_result.p()
}

pub unsafe fn _As_SimpleNumberDictionary_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut SimpleNumberDictionary {
    _As_SimpleNumberDictionary((*obj).base.ptr())
}

pub unsafe fn _As_SimpleNumberDictionary(ptr: usize) -> *mut *mut SimpleNumberDictionary {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<SimpleNumberDictionary>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_SimpleNumberDictionary_result_guard.begin() {
        *_As_SimpleNumberDictionary_result.p() = tagged.op_arrow();
        _As_SimpleNumberDictionary_result_guard.end();
    }
    *_As_SimpleNumberDictionary_result.p() = tagged.op_arrow();
    _As_SimpleNumberDictionary_result.p()
}

pub unsafe fn _As_SlicedString_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut SlicedString {
    _As_SlicedString((*obj).base.ptr())
}

pub unsafe fn _As_SlicedString(ptr: usize) -> *mut *mut SlicedString {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<SlicedString>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SlicedString_result_guard.begin() {
        *_As_SlicedString_result.p() = tagged.op_arrow();
        _As_SlicedString_result_guard.end();
    }
    *_As_SlicedString_result.p() = tagged.op_arrow();
    _As_SlicedString_result.p()
}

pub unsafe fn _As_SloppyArgumentsElements_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut SloppyArgumentsElements {
    _As_SloppyArgumentsElements((*obj).base.ptr())
}

pub unsafe fn _As_SloppyArgumentsElements(ptr: usize) -> *mut *mut SloppyArgumentsElements {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<SloppyArgumentsElements>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_SloppyArgumentsElements_result_guard.begin() {
        *_As_SloppyArgumentsElements_result.p() = tagged.op_arrow();
        _As_SloppyArgumentsElements_result_guard.end();
    }
    *_As_SloppyArgumentsElements_result.p() = tagged.op_arrow();
    _As_SloppyArgumentsElements_result.p()
}

pub unsafe fn _As_SmallOrderedHashMap_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut SmallOrderedHashMap {
    _As_SmallOrderedHashMap((*obj).base.ptr())
}

pub unsafe fn _As_SmallOrderedHashMap(ptr: usize) -> *mut *mut SmallOrderedHashMap {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<SmallOrderedHashMap>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SmallOrderedHashMap_result_guard.begin() {
        *_As_SmallOrderedHashMap_result.p() = tagged.op_arrow();
        _As_SmallOrderedHashMap_result_guard.end();
    }
    *_As_SmallOrderedHashMap_result.p() = tagged.op_arrow();
    _As_SmallOrderedHashMap_result.p()
}

pub unsafe fn _As_SmallOrderedHashSet_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut SmallOrderedHashSet {
    _As_SmallOrderedHashSet((*obj).base.ptr())
}

pub unsafe fn _As_SmallOrderedHashSet(ptr: usize) -> *mut *mut SmallOrderedHashSet {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<SmallOrderedHashSet>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SmallOrderedHashSet_result_guard.begin() {
        *_As_SmallOrderedHashSet_result.p() = tagged.op_arrow();
        _As_SmallOrderedHashSet_result_guard.end();
    }
    *_As_SmallOrderedHashSet_result.p() = tagged.op_arrow();
    _As_SmallOrderedHashSet_result.p()
}

pub unsafe fn _As_SmallOrderedNameDictionary_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut SmallOrderedNameDictionary {
    _As_SmallOrderedNameDictionary((*obj).base.ptr())
}

pub unsafe fn _As_SmallOrderedNameDictionary(ptr: usize) -> *mut *mut SmallOrderedNameDictionary {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<SmallOrderedNameDictionary>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_SmallOrderedNameDictionary_result_guard.begin() {
        *_As_SmallOrderedNameDictionary_result.p() = tagged.op_arrow();
        _As_SmallOrderedNameDictionary_result_guard.end();
    }
    *_As_SmallOrderedNameDictionary_result.p() = tagged.op_arrow();
    _As_SmallOrderedNameDictionary_result.p()
}

pub unsafe fn _As_SortState_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut SortState {
    _As_SortState((*obj).base.ptr())
}

pub unsafe fn _As_SortState(ptr: usize) -> *mut *mut SortState {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<SortState>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SortState_result_guard.begin() {
        *_As_SortState_result.p() = tagged.op_arrow();
        _As_SortState_result_guard.end();
    }
    *_As_SortState_result.p() = tagged.op_arrow();
    _As_SortState_result.p()
}

pub unsafe fn _As_SourceTextModule_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut SourceTextModule {
    _As_SourceTextModule((*obj).base.ptr())
}

pub unsafe fn _As_SourceTextModule(ptr: usize) -> *mut *mut SourceTextModule {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<SourceTextModule>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SourceTextModule_result_guard.begin() {
        *_As_SourceTextModule_result.p() = tagged.op_arrow();
        _As_SourceTextModule_result_guard.end();
    }
    *_As_SourceTextModule_result.p() = tagged.op_arrow();
    _As_SourceTextModule_result.p()
}

pub unsafe fn _As_SourceTextModuleInfo_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut SourceTextModuleInfo {
    _As_SourceTextModuleInfo((*obj).base.ptr())
}

pub unsafe fn _As_SourceTextModuleInfo(ptr: usize) -> *mut *mut SourceTextModuleInfo {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<SourceTextModuleInfo>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_SourceTextModuleInfo_result_guard.begin() {
        *_As_SourceTextModuleInfo_result.p() = tagged.op_arrow();
        _As_SourceTextModuleInfo_result_guard.end();
    }
    *_As_SourceTextModuleInfo_result.p() = tagged.op_arrow();
    _As_SourceTextModuleInfo_result.p()
}

pub unsafe fn _As_StoreHandler_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut StoreHandler {
    _As_StoreHandler((*obj).base.ptr())
}

pub unsafe fn _As_StoreHandler(ptr: usize) -> *mut *mut StoreHandler {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<StoreHandler>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_StoreHandler_result_guard.begin() {
        *_As_StoreHandler_result.p() = tagged.op_arrow();
        _As_StoreHandler_result_guard.end();
    }
    *_As_StoreHandler_result.p() = tagged.op_arrow();
    _As_StoreHandler_result.p()
}

pub unsafe fn _As_String_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut String_ {
    _As_String((*obj).base.ptr())
}

pub unsafe fn _As_String(ptr: usize) -> *mut *mut String_ {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<String_>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_String_result_guard.begin() {
        *_As_String_result.p() = tagged.op_arrow();
        _As_String_result_guard.end();
    }
    *_As_String_result.p() = tagged.op_arrow();
    _As_String_result.p()
}

pub unsafe fn _As_StringSet_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut StringSet {
    _As_StringSet((*obj).base.ptr())
}

pub unsafe fn _As_StringSet(ptr: usize) -> *mut *mut StringSet {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<StringSet>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_StringSet_result_guard.begin() {
        *_As_StringSet_result.p() = tagged.op_arrow();
        _As_StringSet_result_guard.end();
    }
    *_As_StringSet_result.p() = tagged.op_arrow();
    _As_StringSet_result.p()
}

pub unsafe fn _As_Struct_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Struct {
    _As_Struct((*obj).base.ptr())
}

pub unsafe fn _As_Struct(ptr: usize) -> *mut *mut Struct {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Struct>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Struct_result_guard.begin() {
        *_As_Struct_result.p() = tagged.op_arrow();
        _As_Struct_result_guard.end();
    }
    *_As_Struct_result.p() = tagged.op_arrow();
    _As_Struct_result.p()
}

pub unsafe fn _As_SwissNameDictionary_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut SwissNameDictionary {
    _As_SwissNameDictionary((*obj).base.ptr())
}

pub unsafe fn _As_SwissNameDictionary(ptr: usize) -> *mut *mut SwissNameDictionary {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<SwissNameDictionary>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SwissNameDictionary_result_guard.begin() {
        *_As_SwissNameDictionary_result.p() = tagged.op_arrow();
        _As_SwissNameDictionary_result_guard.end();
    }
    *_As_SwissNameDictionary_result.p() = tagged.op_arrow();
    _As_SwissNameDictionary_result.p()
}

pub unsafe fn _As_Symbol_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Symbol {
    _As_Symbol((*obj).base.ptr())
}

pub unsafe fn _As_Symbol(ptr: usize) -> *mut *mut Symbol {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Symbol>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Symbol_result_guard.begin() {
        *_As_Symbol_result.p() = tagged.op_arrow();
        _As_Symbol_result_guard.end();
    }
    *_As_Symbol_result.p() = tagged.op_arrow();
    _As_Symbol_result.p()
}

pub unsafe fn _As_SyntheticModule_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut SyntheticModule {
    _As_SyntheticModule((*obj).base.ptr())
}

pub unsafe fn _As_SyntheticModule(ptr: usize) -> *mut *mut SyntheticModule {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<SyntheticModule>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_SyntheticModule_result_guard.begin() {
        *_As_SyntheticModule_result.p() = tagged.op_arrow();
        _As_SyntheticModule_result_guard.end();
    }
    *_As_SyntheticModule_result.p() = tagged.op_arrow();
    _As_SyntheticModule_result.p()
}

pub unsafe fn _As_TemplateInfo_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut TemplateInfo {
    _As_TemplateInfo((*obj).base.ptr())
}

pub unsafe fn _As_TemplateInfo(ptr: usize) -> *mut *mut TemplateInfo {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TemplateInfo>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TemplateInfo_result_guard.begin() {
        *_As_TemplateInfo_result.p() = tagged.op_arrow();
        _As_TemplateInfo_result_guard.end();
    }
    *_As_TemplateInfo_result.p() = tagged.op_arrow();
    _As_TemplateInfo_result.p()
}

pub unsafe fn _As_TemplateInfoWithProperties_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TemplateInfoWithProperties {
    _As_TemplateInfoWithProperties((*obj).base.ptr())
}

pub unsafe fn _As_TemplateInfoWithProperties(ptr: usize) -> *mut *mut TemplateInfoWithProperties {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TemplateInfoWithProperties>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TemplateInfoWithProperties_result_guard.begin() {
        *_As_TemplateInfoWithProperties_result.p() = tagged.op_arrow();
        _As_TemplateInfoWithProperties_result_guard.end();
    }
    *_As_TemplateInfoWithProperties_result.p() = tagged.op_arrow();
    _As_TemplateInfoWithProperties_result.p()
}

pub unsafe fn _As_TemplateLiteralObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TemplateLiteralObject {
    _As_TemplateLiteralObject((*obj).base.ptr())
}

pub unsafe fn _As_TemplateLiteralObject(ptr: usize) -> *mut *mut TemplateLiteralObject {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TemplateLiteralObject>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TemplateLiteralObject_result_guard.begin() {
        *_As_TemplateLiteralObject_result.p() = tagged.op_arrow();
        _As_TemplateLiteralObject_result_guard.end();
    }
    *_As_TemplateLiteralObject_result.p() = tagged.op_arrow();
    _As_TemplateLiteralObject_result.p()
}

pub unsafe fn _As_ThinString_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut ThinString {
    _As_ThinString((*obj).base.ptr())
}

pub unsafe fn _As_ThinString(ptr: usize) -> *mut *mut ThinString {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ThinString>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ThinString_result_guard.begin() {
        *_As_ThinString_result.p() = tagged.op_arrow();
        _As_ThinString_result_guard.end();
    }
    *_As_ThinString_result.p() = tagged.op_arrow();
    _As_ThinString_result.p()
}

pub unsafe fn _As_TransitionArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut TransitionArray {
    _As_TransitionArray((*obj).base.ptr())
}

pub unsafe fn _As_TransitionArray(ptr: usize) -> *mut *mut TransitionArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TransitionArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TransitionArray_result_guard.begin() {
        *_As_TransitionArray_result.p() = tagged.op_arrow();
        _As_TransitionArray_result_guard.end();
    }
    *_As_TransitionArray_result.p() = tagged.op_arrow();
    _As_TransitionArray_result.p()
}

pub unsafe fn _As_TurbofanBitsetType_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurbofanBitsetType {
    _As_TurbofanBitsetType((*obj).base.ptr())
}

pub unsafe fn _As_TurbofanBitsetType(ptr: usize) -> *mut *mut TurbofanBitsetType {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TurbofanBitsetType>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TurbofanBitsetType_result_guard.begin() {
        *_As_TurbofanBitsetType_result.p() = tagged.op_arrow();
        _As_TurbofanBitsetType_result_guard.end();
    }
    *_As_TurbofanBitsetType_result.p() = tagged.op_arrow();
    _As_TurbofanBitsetType_result.p()
}

pub unsafe fn _As_TurbofanHeapConstantType_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurbofanHeapConstantType {
    _As_TurbofanHeapConstantType((*obj).base.ptr())
}

pub unsafe fn _As_TurbofanHeapConstantType(ptr: usize) -> *mut *mut TurbofanHeapConstantType {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurbofanHeapConstantType>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurbofanHeapConstantType_result_guard.begin() {
        *_As_TurbofanHeapConstantType_result.p() = tagged.op_arrow();
        _As_TurbofanHeapConstantType_result_guard.end();
    }
    *_As_TurbofanHeapConstantType_result.p() = tagged.op_arrow();
    _As_TurbofanHeapConstantType_result.p()
}

pub unsafe fn _As_TurbofanOtherNumberConstantType_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurbofanOtherNumberConstantType {
    _As_TurbofanOtherNumberConstantType((*obj).base.ptr())
}

pub unsafe fn _As_TurbofanOtherNumberConstantType(ptr: usize) -> *mut *mut TurbofanOtherNumberConstantType {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurbofanOtherNumberConstantType>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurbofanOtherNumberConstantType_result_guard.begin() {
        *_As_TurbofanOtherNumberConstantType_result.p() = tagged.op_arrow();
        _As_TurbofanOtherNumberConstantType_result_guard.end();
    }
    *_As_TurbofanOtherNumberConstantType_result.p() = tagged.op_arrow();
    _As_TurbofanOtherNumberConstantType_result.p()
}

pub unsafe fn _As_TurbofanRangeType_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut TurbofanRangeType {
    _As_TurbofanRangeType((*obj).base.ptr())
}

pub unsafe fn _As_TurbofanRangeType(ptr: usize) -> *mut *mut TurbofanRangeType {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TurbofanRangeType>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TurbofanRangeType_result_guard.begin() {
        *_As_TurbofanRangeType_result.p() = tagged.op_arrow();
        _As_TurbofanRangeType_result_guard.end();
    }
    *_As_TurbofanRangeType_result.p() = tagged.op_arrow();
    _As_TurbofanRangeType_result.p()
}

pub unsafe fn _As_TurbofanType_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut TurbofanType {
    _As_TurbofanType((*obj).base.ptr())
}

pub unsafe fn _As_TurbofanType(ptr: usize) -> *mut *mut TurbofanType {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TurbofanType>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TurbofanType_result_guard.begin() {
        *_As_TurbofanType_result.p() = tagged.op_arrow();
        _As_TurbofanType_result_guard.end();
    }
    *_As_TurbofanType_result.p() = tagged.op_arrow();
    _As_TurbofanType_result.p()
}

pub unsafe fn _As_TurbofanUnionType_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut TurbofanUnionType {
    _As_TurbofanUnionType((*obj).base.ptr())
}

pub unsafe fn _As_TurbofanUnionType(ptr: usize) -> *mut *mut TurbofanUnionType {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TurbofanUnionType>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TurbofanUnionType_result_guard.begin() {
        *_As_TurbofanUnionType_result.p() = tagged.op_arrow();
        _As_TurbofanUnionType_result_guard.end();
    }
    *_As_TurbofanUnionType_result.p() = tagged.op_arrow();
    _As_TurbofanUnionType_result.p()
}

pub unsafe fn _As_TurboshaftFloat64RangeType_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurboshaftFloat64RangeType {
    _As_TurboshaftFloat64RangeType((*obj).base.ptr())
}

pub unsafe fn _As_TurboshaftFloat64RangeType(ptr: usize) -> *mut *mut TurboshaftFloat64RangeType {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurboshaftFloat64RangeType>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurboshaftFloat64RangeType_result_guard.begin() {
        *_As_TurboshaftFloat64RangeType_result.p() = tagged.op_arrow();
        _As_TurboshaftFloat64RangeType_result_guard.end();
    }
    *_As_TurboshaftFloat64RangeType_result.p() = tagged.op_arrow();
    _As_TurboshaftFloat64RangeType_result.p()
}

pub unsafe fn _As_TurboshaftFloat64SetType_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurboshaftFloat64SetType {
    _As_TurboshaftFloat64SetType((*obj).base.ptr())
}

pub unsafe fn _As_TurboshaftFloat64SetType(ptr: usize) -> *mut *mut TurboshaftFloat64SetType {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurboshaftFloat64SetType>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurboshaftFloat64SetType_result_guard.begin() {
        *_As_TurboshaftFloat64SetType_result.p() = tagged.op_arrow();
        _As_TurboshaftFloat64SetType_result_guard.end();
    }
    *_As_TurboshaftFloat64SetType_result.p() = tagged.op_arrow();
    _As_TurboshaftFloat64SetType_result.p()
}

pub unsafe fn _As_TurboshaftFloat64Type_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurboshaftFloat64Type {
    _As_TurboshaftFloat64Type((*obj).base.ptr())
}

pub unsafe fn _As_TurboshaftFloat64Type(ptr: usize) -> *mut *mut TurboshaftFloat64Type {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurboshaftFloat64Type>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurboshaftFloat64Type_result_guard.begin() {
        *_As_TurboshaftFloat64Type_result.p() = tagged.op_arrow();
        _As_TurboshaftFloat64Type_result_guard.end();
    }
    *_As_TurboshaftFloat64Type_result.p() = tagged.op_arrow();
    _As_TurboshaftFloat64Type_result.p()
}

pub unsafe fn _As_TurboshaftType_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut TurboshaftType {
    _As_TurboshaftType((*obj).base.ptr())
}

pub unsafe fn _As_TurboshaftType(ptr: usize) -> *mut *mut TurboshaftType {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TurboshaftType>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TurboshaftType_result_guard.begin() {
        *_As_TurboshaftType_result.p() = tagged.op_arrow();
        _As_TurboshaftType_result_guard.end();
    }
    *_As_TurboshaftType_result.p() = tagged.op_arrow();
    _As_TurboshaftType_result.p()
}

pub unsafe fn _As_TurboshaftWord32RangeType_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurboshaftWord32RangeType {
    _As_TurboshaftWord32RangeType((*obj).base.ptr())
}

pub unsafe fn _As_TurboshaftWord32RangeType(ptr: usize) -> *mut *mut TurboshaftWord32RangeType {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurboshaftWord32RangeType>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurboshaftWord32RangeType_result_guard.begin() {
        *_As_TurboshaftWord32RangeType_result.p() = tagged.op_arrow();
        _As_TurboshaftWord32RangeType_result_guard.end();
    }
    *_As_TurboshaftWord32RangeType_result.p() = tagged.op_arrow();
    _As_TurboshaftWord32RangeType_result.p()
}

pub unsafe fn _As_TurboshaftWord32SetType_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurboshaftWord32SetType {
    _As_TurboshaftWord32SetType((*obj).base.ptr())
}

pub unsafe fn _As_TurboshaftWord32SetType(ptr: usize) -> *mut *mut TurboshaftWord32SetType {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurboshaftWord32SetType>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurboshaftWord32SetType_result_guard.begin() {
        *_As_TurboshaftWord32SetType_result.p() = tagged.op_arrow();
        _As_TurboshaftWord32SetType_result_guard.end();
    }
    *_As_TurboshaftWord32SetType_result.p() = tagged.op_arrow();
    _As_TurboshaftWord32SetType_result.p()
}

pub unsafe fn _As_TurboshaftWord32Type_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurboshaftWord32Type {
    _As_TurboshaftWord32Type((*obj).base.ptr())
}

pub unsafe fn _As_TurboshaftWord32Type(ptr: usize) -> *mut *mut TurboshaftWord32Type {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurboshaftWord32Type>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurboshaftWord32Type_result_guard.begin() {
        *_As_TurboshaftWord32Type_result.p() = tagged.op_arrow();
        _As_TurboshaftWord32Type_result_guard.end();
    }
    *_As_TurboshaftWord32Type_result.p() = tagged.op_arrow();
    _As_TurboshaftWord32Type_result.p()
}

pub unsafe fn _As_TurboshaftWord64RangeType_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurboshaftWord64RangeType {
    _As_TurboshaftWord64RangeType((*obj).base.ptr())
}

pub unsafe fn _As_TurboshaftWord64RangeType(ptr: usize) -> *mut *mut TurboshaftWord64RangeType {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurboshaftWord64RangeType>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurboshaftWord64RangeType_result_guard.begin() {
        *_As_TurboshaftWord64RangeType_result.p() = tagged.op_arrow();
        _As_TurboshaftWord64RangeType_result_guard.end();
    }
    *_As_TurboshaftWord64RangeType_result.p() = tagged.op_arrow();
    _As_TurboshaftWord64RangeType_result.p()
}

pub unsafe fn _As_TurboshaftWord64SetType_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurboshaftWord64SetType {
    _As_TurboshaftWord64SetType((*obj).base.ptr())
}

pub unsafe fn _As_TurboshaftWord64SetType(ptr: usize) -> *mut *mut TurboshaftWord64SetType {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurboshaftWord64SetType>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurboshaftWord64SetType_result_guard.begin() {
        *_As_TurboshaftWord64SetType_result.p() = tagged.op_arrow();
        _As_TurboshaftWord64SetType_result_guard.end();
    }
    *_As_TurboshaftWord64SetType_result.p() = tagged.op_arrow();
    _As_TurboshaftWord64SetType_result.p()
}

pub unsafe fn _As_TurboshaftWord64Type_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TurboshaftWord64Type {
    _As_TurboshaftWord64Type((*obj).base.ptr())
}

pub unsafe fn _As_TurboshaftWord64Type(ptr: usize) -> *mut *mut TurboshaftWord64Type {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TurboshaftWord64Type>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TurboshaftWord64Type_result_guard.begin() {
        *_As_TurboshaftWord64Type_result.p() = tagged.op_arrow();
        _As_TurboshaftWord64Type_result_guard.end();
    }
    *_As_TurboshaftWord64Type_result.p() = tagged.op_arrow();
    _As_TurboshaftWord64Type_result.p()
}

pub unsafe fn _As_UninitializedHeapNumber_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut UninitializedHeapNumber {
    _As_UninitializedHeapNumber((*obj).base.ptr())
}

pub unsafe fn _As_UninitializedHeapNumber(ptr: usize) -> *mut *mut UninitializedHeapNumber {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<UninitializedHeapNumber>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_UninitializedHeapNumber_result_guard.begin() {
        *_As_UninitializedHeapNumber_result.p() = tagged.op_arrow();
        _As_UninitializedHeapNumber_result_guard.end();
    }
    *_As_UninitializedHeapNumber_result.p() = tagged.op_arrow();
    _As_UninitializedHeapNumber_result.p()
}

pub unsafe fn _As_WasmArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmArray {
    _As_WasmArray((*obj).base.ptr())
}

pub unsafe fn _As_WasmArray(ptr: usize) -> *mut *mut WasmArray {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmArray_result_guard.begin() {
        *_As_WasmArray_result.p() = tagged.op_arrow();
        _As_WasmArray_result_guard.end();
    }
    *_As_WasmArray_result.p() = tagged.op_arrow();
    _As_WasmArray_result.p()
}

pub unsafe fn _As_WasmContinuationObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmContinuationObject {
    _As_WasmContinuationObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmContinuationObject(ptr: usize) -> *mut *mut WasmContinuationObject {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmContinuationObject>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_WasmContinuationObject_result_guard.begin() {
        *_As_WasmContinuationObject_result.p() = tagged.op_arrow();
        _As_WasmContinuationObject_result_guard.end();
    }
    *_As_WasmContinuationObject_result.p() = tagged.op_arrow();
    _As_WasmContinuationObject_result.p()
}

pub unsafe fn _As_WasmCustomMap_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmCustomMap {
    _As_WasmCustomMap((*obj).base.ptr())
}

pub unsafe fn _As_WasmCustomMap(ptr: usize) -> *mut *mut WasmCustomMap {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmCustomMap>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmCustomMap_result_guard.begin() {
        *_As_WasmCustomMap_result.p() = tagged.op_arrow();
        _As_WasmCustomMap_result_guard.end();
    }
    *_As_WasmCustomMap_result.p() = tagged.op_arrow();
    _As_WasmCustomMap_result.p()
}

pub unsafe fn _As_WasmCustomMapWrapper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmCustomMapWrapper {
    _As_WasmCustomMapWrapper((*obj).base.ptr())
}

pub unsafe fn _As_WasmCustomMapWrapper(ptr: usize) -> *mut *mut WasmCustomMapWrapper {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmCustomMapWrapper>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_WasmCustomMapWrapper_result_guard.begin() {
        *_As_WasmCustomMapWrapper_result.p() = tagged.op_arrow();
        _As_WasmCustomMapWrapper_result_guard.end();
    }
    *_As_WasmCustomMapWrapper_result.p() = tagged.op_arrow();
    _As_WasmCustomMapWrapper_result.p()
}

pub unsafe fn _As_WasmExceptionPackage_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmExceptionPackage {
    _As_WasmExceptionPackage((*obj).base.ptr())
}

pub unsafe fn _As_WasmExceptionPackage(ptr: usize) -> *mut *mut WasmExceptionPackage {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmExceptionPackage>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_WasmExceptionPackage_result_guard.begin() {
        *_As_WasmExceptionPackage_result.p() = tagged.op_arrow();
        _As_WasmExceptionPackage_result_guard.end();
    }
    *_As_WasmExceptionPackage_result.p() = tagged.op_arrow();
    _As_WasmExceptionPackage_result.p()
}

pub unsafe fn _As_WasmFastApiCallData_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmFastApiCallData {
    _As_WasmFastApiCallData((*obj).base.ptr())
}

pub unsafe fn _As_WasmFastApiCallData(ptr: usize) -> *mut *mut WasmFastApiCallData {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmFastApiCallData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmFastApiCallData_result_guard.begin() {
        *_As_WasmFastApiCallData_result.p() = tagged.op_arrow();
        _As_WasmFastApiCallData_result_guard.end();
    }
    *_As_WasmFastApiCallData_result.p() = tagged.op_arrow();
    _As_WasmFastApiCallData_result.p()
}

pub unsafe fn _As_WasmFuncRef_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmFuncRef {
    _As_WasmFuncRef((*obj).base.ptr())
}

pub unsafe fn _As_WasmFuncRef(ptr: usize) -> *mut *mut WasmFuncRef {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmFuncRef>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmFuncRef_result_guard.begin() {
        *_As_WasmFuncRef_result.p() = tagged.op_arrow();
        _As_WasmFuncRef_result_guard.end();
    }
    *_As_WasmFuncRef_result.p() = tagged.op_arrow();
    _As_WasmFuncRef_result.p()
}

pub unsafe fn _As_WasmGlobalObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmGlobalObject {
    _As_WasmGlobalObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmGlobalObject(ptr: usize) -> *mut *mut WasmGlobalObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmGlobalObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmGlobalObject_result_guard.begin() {
        *_As_WasmGlobalObject_result.p() = tagged.op_arrow();
        _As_WasmGlobalObject_result_guard.end();
    }
    *_As_WasmGlobalObject_result.p() = tagged.op_arrow();
    _As_WasmGlobalObject_result.p()
}

pub unsafe fn _As_WasmInstanceObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmInstanceObject {
    _As_WasmInstanceObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmInstanceObject(ptr: usize) -> *mut *mut WasmInstanceObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmInstanceObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmInstanceObject_result_guard.begin() {
        *_As_WasmInstanceObject_result.p() = tagged.op_arrow();
        _As_WasmInstanceObject_result_guard.end();
    }
    *_As_WasmInstanceObject_result.p() = tagged.op_arrow();
    _As_WasmInstanceObject_result.p()
}

pub unsafe fn _As_WasmMemoryObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmMemoryObject {
    _As_WasmMemoryObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmMemoryObject(ptr: usize) -> *mut *mut WasmMemoryObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmMemoryObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmMemoryObject_result_guard.begin() {
        *_As_WasmMemoryObject_result.p() = tagged.op_arrow();
        _As_WasmMemoryObject_result_guard.end();
    }
    *_As_WasmMemoryObject_result.p() = tagged.op_arrow();
    _As_WasmMemoryObject_result.p()
}

pub unsafe fn _As_WasmModuleObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmModuleObject {
    _As_WasmModuleObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmModuleObject(ptr: usize) -> *mut *mut WasmModuleObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmModuleObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmModuleObject_result_guard.begin() {
        *_As_WasmModuleObject_result.p() = tagged.op_arrow();
        _As_WasmModuleObject_result_guard.end();
    }
    *_As_WasmModuleObject_result.p() = tagged.op_arrow();
    _As_WasmModuleObject_result.p()
}

pub unsafe fn _As_WasmNull_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmNull {
    _As_WasmNull((*obj).base.ptr())
}

pub unsafe fn _As_WasmNull(ptr: usize) -> *mut *mut WasmNull {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmNull>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmNull_result_guard.begin() {
        *_As_WasmNull_result.p() = tagged.op_arrow();
        _As_WasmNull_result_guard.end();
    }
    *_As_WasmNull_result.p() = tagged.op_arrow();
    _As_WasmNull_result.p()
}

pub unsafe fn _As_WasmObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmObject {
    _As_WasmObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmObject(ptr: usize) -> *mut *mut WasmObject {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmObject_result_guard.begin() {
        *_As_WasmObject_result.p() = tagged.op_arrow();
        _As_WasmObject_result_guard.end();
    }
    *_As_WasmObject_result.p() = tagged.op_arrow();
    _As_WasmObject_result.p()
}

pub unsafe fn _As_WasmResumeData_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmResumeData {
    _As_WasmResumeData((*obj).base.ptr())
}

pub unsafe fn _As_WasmResumeData(ptr: usize) -> *mut *mut WasmResumeData {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmResumeData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmResumeData_result_guard.begin() {
        *_As_WasmResumeData_result.p() = tagged.op_arrow();
        _As_WasmResumeData_result_guard.end();
    }
    *_As_WasmResumeData_result.p() = tagged.op_arrow();
    _As_WasmResumeData_result.p()
}

pub unsafe fn _As_WasmStackObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmStackObject {
    _As_WasmStackObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmStackObject(ptr: usize) -> *mut *mut WasmStackObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmStackObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmStackObject_result_guard.begin() {
        *_As_WasmStackObject_result.p() = tagged.op_arrow();
        _As_WasmStackObject_result_guard.end();
    }
    *_As_WasmStackObject_result.p() = tagged.op_arrow();
    _As_WasmStackObject_result.p()
}

pub unsafe fn _As_WasmStringViewIter_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmStringViewIter {
    _As_WasmStringViewIter((*obj).base.ptr())
}

pub unsafe fn _As_WasmStringViewIter(ptr: usize) -> *mut *mut WasmStringViewIter {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmStringViewIter>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmStringViewIter_result_guard.begin() {
        *_As_WasmStringViewIter_result.p() = tagged.op_arrow();
        _As_WasmStringViewIter_result_guard.end();
    }
    *_As_WasmStringViewIter_result.p() = tagged.op_arrow();
    _As_WasmStringViewIter_result.p()
}

pub unsafe fn _As_WasmStruct_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmStruct {
    _As_WasmStruct((*obj).base.ptr())
}

pub unsafe fn _As_WasmStruct(ptr: usize) -> *mut *mut WasmStruct {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmStruct>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmStruct_result_guard.begin() {
        *_As_WasmStruct_result.p() = tagged.op_arrow();
        _As_WasmStruct_result_guard.end();
    }
    *_As_WasmStruct_result.p() = tagged.op_arrow();
    _As_WasmStruct_result.p()
}

pub unsafe fn _As_WasmSuspendingObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmSuspendingObject {
    _As_WasmSuspendingObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmSuspendingObject(ptr: usize) -> *mut *mut WasmSuspendingObject {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmSuspendingObject>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_WasmSuspendingObject_result_guard.begin() {
        *_As_WasmSuspendingObject_result.p() = tagged.op_arrow();
        _As_WasmSuspendingObject_result_guard.end();
    }
    *_As_WasmSuspendingObject_result.p() = tagged.op_arrow();
    _As_WasmSuspendingObject_result.p()
}

pub unsafe fn _As_WasmTableObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmTableObject {
    _As_WasmTableObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmTableObject(ptr: usize) -> *mut *mut WasmTableObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmTableObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmTableObject_result_guard.begin() {
        *_As_WasmTableObject_result.p() = tagged.op_arrow();
        _As_WasmTableObject_result_guard.end();
    }
    *_As_WasmTableObject_result.p() = tagged.op_arrow();
    _As_WasmTableObject_result.p()
}

pub unsafe fn _As_WasmTagObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmTagObject {
    _As_WasmTagObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmTagObject(ptr: usize) -> *mut *mut WasmTagObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmTagObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmTagObject_result_guard.begin() {
        *_As_WasmTagObject_result.p() = tagged.op_arrow();
        _As_WasmTagObject_result_guard.end();
    }
    *_As_WasmTagObject_result.p() = tagged.op_arrow();
    _As_WasmTagObject_result.p()
}

pub unsafe fn _As_WasmTypeInfo_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmTypeInfo {
    _As_WasmTypeInfo((*obj).base.ptr())
}

pub unsafe fn _As_WasmTypeInfo(ptr: usize) -> *mut *mut WasmTypeInfo {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmTypeInfo>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmTypeInfo_result_guard.begin() {
        *_As_WasmTypeInfo_result.p() = tagged.op_arrow();
        _As_WasmTypeInfo_result_guard.end();
    }
    *_As_WasmTypeInfo_result.p() = tagged.op_arrow();
    _As_WasmTypeInfo_result.p()
}

pub unsafe fn _As_WasmValueObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmValueObject {
    _As_WasmValueObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmValueObject(ptr: usize) -> *mut *mut WasmValueObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmValueObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmValueObject_result_guard.begin() {
        *_As_WasmValueObject_result.p() = tagged.op_arrow();
        _As_WasmValueObject_result_guard.end();
    }
    *_As_WasmValueObject_result.p() = tagged.op_arrow();
    _As_WasmValueObject_result.p()
}

pub unsafe fn _As_WeakArrayList_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WeakArrayList {
    _As_WeakArrayList((*obj).base.ptr())
}

pub unsafe fn _As_WeakArrayList(ptr: usize) -> *mut *mut WeakArrayList {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WeakArrayList>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WeakArrayList_result_guard.begin() {
        *_As_WeakArrayList_result.p() = tagged.op_arrow();
        _As_WeakArrayList_result_guard.end();
    }
    *_As_WeakArrayList_result.p() = tagged.op_arrow();
    _As_WeakArrayList_result.p()
}

pub unsafe fn _As_WeakCell_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WeakCell {
    _As_WeakCell((*obj).base.ptr())
}

pub unsafe fn _As_WeakCell(ptr: usize) -> *mut *mut WeakCell {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WeakCell>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WeakCell_result_guard.begin() {
        *_As_WeakCell_result.p() = tagged.op_arrow();
        _As_WeakCell_result_guard.end();
    }
    *_As_WeakCell_result.p() = tagged.op_arrow();
    _As_WeakCell_result.p()
}

pub unsafe fn _As_WeakFixedArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WeakFixedArray {
    _As_WeakFixedArray((*obj).base.ptr())
}

pub unsafe fn _As_WeakFixedArray(ptr: usize) -> *mut *mut WeakFixedArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WeakFixedArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WeakFixedArray_result_guard.begin() {
        *_As_WeakFixedArray_result.p() = tagged.op_arrow();
        _As_WeakFixedArray_result_guard.end();
    }
    *_As_WeakFixedArray_result.p() = tagged.op_arrow();
    _As_WeakFixedArray_result.p()
}

pub unsafe fn _As_WeakHomomorphicFixedArray_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WeakHomomorphicFixedArray {
    _As_WeakHomomorphicFixedArray((*obj).base.ptr())
}

pub unsafe fn _As_WeakHomomorphicFixedArray(ptr: usize) -> *mut *mut WeakHomomorphicFixedArray {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WeakHomomorphicFixedArray>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_WeakHomomorphicFixedArray_result_guard.begin() {
        *_As_WeakHomomorphicFixedArray_result.p() = tagged.op_arrow();
        _As_WeakHomomorphicFixedArray_result_guard.end();
    }
    *_As_WeakHomomorphicFixedArray_result.p() = tagged.op_arrow();
    _As_WeakHomomorphicFixedArray_result.p()
}

pub static _As_SeqOneByteString_result: rt::Global<*mut SeqOneByteString> = rt::Global::zeroed();

pub static _As_ClosureFeedbackCellArray_result: rt::Global<*mut ClosureFeedbackCellArray> = rt::Global::zeroed();

pub static _As_JSSyncDisposableStack_result: rt::Global<*mut JSSyncDisposableStack> = rt::Global::zeroed();

pub static _As_Oddball_result: rt::Global<*mut Oddball> = rt::Global::zeroed();

pub static _As_JSWeakMap_result: rt::Global<*mut JSWeakMap> = rt::Global::zeroed();

pub static _As_JSSegmentDataObjectWithIsWordLike_result: rt::Global<*mut JSSegmentDataObjectWithIsWordLike> =
    rt::Global::zeroed();

pub static _As_TemplateLiteralObject_result: rt::Global<*mut TemplateLiteralObject> = rt::Global::zeroed();

pub static _As_SeqTwoByteString_result: rt::Global<*mut SeqTwoByteString> = rt::Global::zeroed();

pub static _As_Boolean_result: rt::Global<*mut Boolean> = rt::Global::zeroed();

pub static _As_JSExternalObject_result: rt::Global<*mut JSExternalObject> = rt::Global::zeroed();

pub static _As_FunctionTemplateInfo_result: rt::Global<*mut FunctionTemplateInfo> = rt::Global::zeroed();

pub static _As_SlicedString_result: rt::Global<*mut SlicedString> = rt::Global::zeroed();

pub static _As_CompilationCacheTable_result: rt::Global<*mut CompilationCacheTable> = rt::Global::zeroed();

pub static _As_PreparseData_result: rt::Global<*mut PreparseData> = rt::Global::zeroed();

pub static _As_TurboshaftWord32SetType_result: rt::Global<*mut TurboshaftWord32SetType> = rt::Global::zeroed();

pub static _As_ArrayList_result: rt::Global<*mut ArrayList> = rt::Global::zeroed();

pub static _As_Cell_result: rt::Global<*mut Cell> = rt::Global::zeroed();

pub static _As_WasmTableObject_result: rt::Global<*mut WasmTableObject> = rt::Global::zeroed();

pub static _As_WasmTagObject_result: rt::Global<*mut WasmTagObject> = rt::Global::zeroed();

pub static _As_WeakCell_result: rt::Global<*mut WeakCell> = rt::Global::zeroed();

pub static _As_ExternalString_result: rt::Global<*mut ExternalString> = rt::Global::zeroed();

pub static _As_JSWrappedFunction_result: rt::Global<*mut JSWrappedFunction> = rt::Global::zeroed();

pub static _As_JSPrimitiveWrapper_result: rt::Global<*mut JSPrimitiveWrapper> = rt::Global::zeroed();

pub static _As_HeapNumber_result: rt::Global<*mut HeapNumber> = rt::Global::zeroed();

pub static _As_JSObject_result: rt::Global<*mut JSObject> = rt::Global::zeroed();

pub static _As_JSLocale_result: rt::Global<*mut JSLocale> = rt::Global::zeroed();

pub static _As_JSProxy_result: rt::Global<*mut JSProxy> = rt::Global::zeroed();

pub static _As_JSGeneratorObject_result: rt::Global<*mut JSGeneratorObject> = rt::Global::zeroed();

pub static _As_JSShadowRealm_result: rt::Global<*mut JSShadowRealm> = rt::Global::zeroed();

pub static _As_JSArrayIterator_result: rt::Global<*mut JSArrayIterator> = rt::Global::zeroed();

pub static _As_JSCustomElementsObject_result: rt::Global<*mut JSCustomElementsObject> = rt::Global::zeroed();

pub static _As_JSModuleNamespace_result: rt::Global<*mut JSModuleNamespace> = rt::Global::zeroed();

pub static _As_ExternalOneByteString_result: rt::Global<*mut ExternalOneByteString> = rt::Global::zeroed();

pub static _As_JSArrayBufferView_result: rt::Global<*mut JSArrayBufferView> = rt::Global::zeroed();

pub static _As_Map_result: rt::Global<*mut Map> = rt::Global::zeroed();

pub static _As_JSIteratorZipKeyedHelper_result: rt::Global<*mut JSIteratorZipKeyedHelper> = rt::Global::zeroed();

pub static _As_String_result: rt::Global<*mut String_> = rt::Global::zeroed();

pub static _As_JSIteratorHelper_result: rt::Global<*mut JSIteratorHelper> = rt::Global::zeroed();

pub static _As_JSDateTimeFormat_result: rt::Global<*mut JSDateTimeFormat> = rt::Global::zeroed();

pub static _As_TurbofanRangeType_result: rt::Global<*mut TurbofanRangeType> = rt::Global::zeroed();

pub static _As_JSSegmenter_result: rt::Global<*mut JSSegmenter> = rt::Global::zeroed();

pub static _As_SmallOrderedHashSet_result: rt::Global<*mut SmallOrderedHashSet> = rt::Global::zeroed();

pub static _As_DependentCode_result: rt::Global<*mut DependentCode> = rt::Global::zeroed();

pub static _As_NativeContext_result: rt::Global<*mut NativeContext> = rt::Global::zeroed();

pub static _As_WasmStringViewIter_result: rt::Global<*mut WasmStringViewIter> = rt::Global::zeroed();

pub static _As_JSFunctionOrBoundFunctionOrWrappedFunction_result: rt::Global<
    *mut JSFunctionOrBoundFunctionOrWrappedFunction,
> = rt::Global::zeroed();

pub static _As_SmallOrderedNameDictionary_result: rt::Global<*mut SmallOrderedNameDictionary> = rt::Global::zeroed();

pub static _As_JSTemporalPlainYearMonth_result: rt::Global<*mut JSTemporalPlainYearMonth> = rt::Global::zeroed();

pub static _As_SortState_result: rt::Global<*mut SortState> = rt::Global::zeroed();

pub static _As_DictionaryTemplateInfo_result: rt::Global<*mut DictionaryTemplateInfo> = rt::Global::zeroed();

pub static _As_JSMap_result: rt::Global<*mut JSMap> = rt::Global::zeroed();

pub static _As_JSBoundFunction_result: rt::Global<*mut JSBoundFunction> = rt::Global::zeroed();

pub static _As_JSRawJson_result: rt::Global<*mut JSRawJson> = rt::Global::zeroed();

pub static _As_JSIteratorTakeHelper_result: rt::Global<*mut JSIteratorTakeHelper> = rt::Global::zeroed();

pub static _As_PropertyArray_result: rt::Global<*mut PropertyArray> = rt::Global::zeroed();

pub static _As_JSSegmentDataObject_result: rt::Global<*mut JSSegmentDataObject> = rt::Global::zeroed();

pub static _As_UninitializedHeapNumber_result: rt::Global<*mut UninitializedHeapNumber> = rt::Global::zeroed();

pub static _As_JSDate_result: rt::Global<*mut JSDate> = rt::Global::zeroed();

pub static _As_DeoptimizationData_result: rt::Global<*mut DeoptimizationData> = rt::Global::zeroed();

pub static _As_JSTemporalInstant_result: rt::Global<*mut JSTemporalInstant> = rt::Global::zeroed();

pub static _As_NumberDictionary_result: rt::Global<*mut NumberDictionary> = rt::Global::zeroed();

pub static _As_WasmContinuationObject_result: rt::Global<*mut WasmContinuationObject> = rt::Global::zeroed();

pub static _As_JSIteratorDropHelper_result: rt::Global<*mut JSIteratorDropHelper> = rt::Global::zeroed();

pub static _As_SeqString_result: rt::Global<*mut SeqString> = rt::Global::zeroed();

pub static _As_ConsString_result: rt::Global<*mut ConsString> = rt::Global::zeroed();

pub static _As_Struct_result: rt::Global<*mut Struct> = rt::Global::zeroed();

pub static _As_SourceTextModuleInfo_result: rt::Global<*mut SourceTextModuleInfo> = rt::Global::zeroed();

pub static _As_StringSet_result: rt::Global<*mut StringSet> = rt::Global::zeroed();

pub static _As_PromiseReactionJobTask_result: rt::Global<*mut PromiseReactionJobTask> = rt::Global::zeroed();

pub static _As_JSCollectionIterator_result: rt::Global<*mut JSCollectionIterator> = rt::Global::zeroed();

pub static _As_InterceptorInfo_result: rt::Global<*mut InterceptorInfo> = rt::Global::zeroed();

pub static _As_SmallOrderedHashMap_result: rt::Global<*mut SmallOrderedHashMap> = rt::Global::zeroed();

pub static _As_TurbofanType_result: rt::Global<*mut TurbofanType> = rt::Global::zeroed();

pub static _As_JSArgumentsObject_result: rt::Global<*mut JSArgumentsObject> = rt::Global::zeroed();

pub static _As_ThinString_result: rt::Global<*mut ThinString> = rt::Global::zeroed();

pub static _As_NameDictionary_result: rt::Global<*mut NameDictionary> = rt::Global::zeroed();

pub static _As_TemplateInfoWithProperties_result: rt::Global<*mut TemplateInfoWithProperties> = rt::Global::zeroed();

pub static _As_JSIteratorFlatMapHelper_result: rt::Global<*mut JSIteratorFlatMapHelper> = rt::Global::zeroed();

pub static _As_FeedbackVector_result: rt::Global<*mut FeedbackVector> = rt::Global::zeroed();

pub static _As_JSAsyncDisposableStack_result: rt::Global<*mut JSAsyncDisposableStack> = rt::Global::zeroed();

pub static _As_JSPluralRules_result: rt::Global<*mut JSPluralRules> = rt::Global::zeroed();

pub static _As_JSGlobalObject_result: rt::Global<*mut JSGlobalObject> = rt::Global::zeroed();

pub static _As_JSFunction_result: rt::Global<*mut JSFunction> = rt::Global::zeroed();

pub static _As_JSMessageObject_result: rt::Global<*mut JSMessageObject> = rt::Global::zeroed();

pub static _As_SloppyArgumentsElements_result: rt::Global<*mut SloppyArgumentsElements> = rt::Global::zeroed();

pub static _As_JSMapIterator_result: rt::Global<*mut JSMapIterator> = rt::Global::zeroed();

pub static _As_DescriptorArray_result: rt::Global<*mut DescriptorArray> = rt::Global::zeroed();

pub static _As_JSPromise_result: rt::Global<*mut JSPromise> = rt::Global::zeroed();

pub static _As_ScriptContextTable_result: rt::Global<*mut ScriptContextTable> = rt::Global::zeroed();

pub static _As_ExternalTwoByteString_result: rt::Global<*mut ExternalTwoByteString> = rt::Global::zeroed();

pub static _As_JSRabGsabDataView_result: rt::Global<*mut JSRabGsabDataView> = rt::Global::zeroed();

pub static _As_EmbedderDataArray_result: rt::Global<*mut EmbedderDataArray> = rt::Global::zeroed();

pub static _As_JSIteratorMapHelper_result: rt::Global<*mut JSIteratorMapHelper> = rt::Global::zeroed();

pub static _As_JSDetachedTypedArray_result: rt::Global<*mut JSDetachedTypedArray> = rt::Global::zeroed();

pub static _As_AbstractCode_result: rt::Global<*mut AbstractCode> = rt::Global::zeroed();

pub static _As_WasmExceptionPackage_result: rt::Global<*mut WasmExceptionPackage> = rt::Global::zeroed();

pub static _As_TurboshaftFloat64Type_result: rt::Global<*mut TurboshaftFloat64Type> = rt::Global::zeroed();

pub static _As_WasmArray_result: rt::Global<*mut WasmArray> = rt::Global::zeroed();

pub static _As_ScopeInfo_result: rt::Global<*mut ScopeInfo> = rt::Global::zeroed();

pub static _As_JSTemporalPlainMonthDay_result: rt::Global<*mut JSTemporalPlainMonthDay> = rt::Global::zeroed();

pub static _As_BigIntBase_result: rt::Global<*mut BigIntBase> = rt::Global::zeroed();

pub static _As_TemplateInfo_result: rt::Global<*mut TemplateInfo> = rt::Global::zeroed();

pub static _As_WasmModuleObject_result: rt::Global<*mut WasmModuleObject> = rt::Global::zeroed();

pub static _As_JSFunctionWithPrototype_result: rt::Global<*mut JSFunctionWithPrototype> = rt::Global::zeroed();

pub static _As_BigInt_result: rt::Global<*mut BigInt> = rt::Global::zeroed();

pub static _As_StoreHandler_result: rt::Global<*mut StoreHandler> = rt::Global::zeroed();

pub static _As_JSRegExp_result: rt::Global<*mut JSRegExp> = rt::Global::zeroed();

pub static _As_ObjectHashSet_result: rt::Global<*mut ObjectHashSet> = rt::Global::zeroed();

pub static _As_EphemeronHashTable_result: rt::Global<*mut EphemeronHashTable> = rt::Global::zeroed();

pub static _As_JSFunctionWithoutPrototype_result: rt::Global<*mut JSFunctionWithoutPrototype> = rt::Global::zeroed();

pub static _As_OnHeapBasicBlockProfilerData_result: rt::Global<*mut OnHeapBasicBlockProfilerData> =
    rt::Global::zeroed();

pub static _As_TurboshaftFloat64SetType_result: rt::Global<*mut TurboshaftFloat64SetType> = rt::Global::zeroed();

pub static _As_OrderedNameDictionary_result: rt::Global<*mut OrderedNameDictionary> = rt::Global::zeroed();

pub static _As_OrderedHashSet_result: rt::Global<*mut OrderedHashSet> = rt::Global::zeroed();

pub static _As_WasmCustomMap_result: rt::Global<*mut WasmCustomMap> = rt::Global::zeroed();

pub static _As_ObjectTwoHashTable_result: rt::Global<*mut ObjectTwoHashTable> = rt::Global::zeroed();

pub static _As_FixedArrayBase_result: rt::Global<*mut FixedArrayBase> = rt::Global::zeroed();

pub static _As_CppGCManagedBase_result: rt::Global<*mut CppGCManagedBase> = rt::Global::zeroed();

pub static _As_JSWeakSet_result: rt::Global<*mut JSWeakSet> = rt::Global::zeroed();

pub static _As_TurbofanUnionType_result: rt::Global<*mut TurbofanUnionType> = rt::Global::zeroed();

pub static _As_JSIteratorFilterHelper_result: rt::Global<*mut JSIteratorFilterHelper> = rt::Global::zeroed();

pub static _As_JSSet_result: rt::Global<*mut JSSet> = rt::Global::zeroed();

pub static _As_NormalizedMapCache_result: rt::Global<*mut NormalizedMapCache> = rt::Global::zeroed();

pub static _As_WasmFastApiCallData_result: rt::Global<*mut WasmFastApiCallData> = rt::Global::zeroed();

pub static _As_JSDisplayNames_result: rt::Global<*mut JSDisplayNames> = rt::Global::zeroed();

pub static _As_ContextCell_result: rt::Global<*mut ContextCell> = rt::Global::zeroed();

pub static _As_JSValidIteratorWrapper_result: rt::Global<*mut JSValidIteratorWrapper> = rt::Global::zeroed();

pub static _As_JSNumberFormat_result: rt::Global<*mut JSNumberFormat> = rt::Global::zeroed();

pub static _As_FreeSpace_result: rt::Global<*mut FreeSpace> = rt::Global::zeroed();

pub static _As_TurboshaftWord32RangeType_result: rt::Global<*mut TurboshaftWord32RangeType> = rt::Global::zeroed();

pub static _As_Name_result: rt::Global<*mut Name> = rt::Global::zeroed();

pub static _As_JSTemporalPlainDate_result: rt::Global<*mut JSTemporalPlainDate> = rt::Global::zeroed();

pub static _As_JSGlobalProxy_result: rt::Global<*mut JSGlobalProxy> = rt::Global::zeroed();

pub static _As_JSListFormat_result: rt::Global<*mut JSListFormat> = rt::Global::zeroed();

pub static _As_TurbofanBitsetType_result: rt::Global<*mut TurbofanBitsetType> = rt::Global::zeroed();

pub static _As_Symbol_result: rt::Global<*mut Symbol> = rt::Global::zeroed();

pub static _As_JSDataViewOrRabGsabDataView_result: rt::Global<*mut JSDataViewOrRabGsabDataView> = rt::Global::zeroed();

pub static _As_ObjectHashTable_result: rt::Global<*mut ObjectHashTable> = rt::Global::zeroed();

pub static _As_TurboshaftWord64RangeType_result: rt::Global<*mut TurboshaftWord64RangeType> = rt::Global::zeroed();

pub static _As_Foreign_result: rt::Global<*mut Foreign> = rt::Global::zeroed();

pub static _As_TransitionArray_result: rt::Global<*mut TransitionArray> = rt::Global::zeroed();

pub static _As_JSSegments_result: rt::Global<*mut JSSegments> = rt::Global::zeroed();

pub static _As_Context_result: rt::Global<*mut Context> = rt::Global::zeroed();

pub static _As_GcSafeCode_result: rt::Global<*mut GcSafeCode> = rt::Global::zeroed();

pub static _As_DoubleStringCache_result: rt::Global<*mut DoubleStringCache> = rt::Global::zeroed();

pub static _As_PrimitiveHeapObject_result: rt::Global<*mut PrimitiveHeapObject> = rt::Global::zeroed();

pub static _As_SyntheticModule_result: rt::Global<*mut SyntheticModule> = rt::Global::zeroed();

pub static _As_JSFinalizationRegistry_result: rt::Global<*mut JSFinalizationRegistry> = rt::Global::zeroed();

pub static _As_DataHandler_result: rt::Global<*mut DataHandler> = rt::Global::zeroed();

pub static _As_WasmObject_result: rt::Global<*mut WasmObject> = rt::Global::zeroed();

pub static _As_JSTemporalZonedDateTime_result: rt::Global<*mut JSTemporalZonedDateTime> = rt::Global::zeroed();

pub static _As_LoadHandler_result: rt::Global<*mut LoadHandler> = rt::Global::zeroed();

pub static _As_JSIteratorHelperSimple_result: rt::Global<*mut JSIteratorHelperSimple> = rt::Global::zeroed();

pub static _As_SwissNameDictionary_result: rt::Global<*mut SwissNameDictionary> = rt::Global::zeroed();

pub static _As_WasmTypeInfo_result: rt::Global<*mut WasmTypeInfo> = rt::Global::zeroed();

pub static _As_RegExpMatchInfo_result: rt::Global<*mut RegExpMatchInfo> = rt::Global::zeroed();

pub static _As_SimpleNameDictionary_result: rt::Global<*mut SimpleNameDictionary> = rt::Global::zeroed();

pub static _As_PropertyCell_result: rt::Global<*mut PropertyCell> = rt::Global::zeroed();

pub static _As_SourceTextModule_result: rt::Global<*mut SourceTextModule> = rt::Global::zeroed();

pub static _As_FeedbackCell_result: rt::Global<*mut FeedbackCell> = rt::Global::zeroed();

pub static _As_Module_result: rt::Global<*mut Module> = rt::Global::zeroed();

pub static _As_TurboshaftWord64Type_result: rt::Global<*mut TurboshaftWord64Type> = rt::Global::zeroed();

pub static _As_JSReceiver_result: rt::Global<*mut JSReceiver> = rt::Global::zeroed();

pub static _As_JSWeakRef_result: rt::Global<*mut JSWeakRef> = rt::Global::zeroed();

pub static _As_JSArrayBuffer_result: rt::Global<*mut JSArrayBuffer> = rt::Global::zeroed();

pub static _As_FeedbackMetadata_result: rt::Global<*mut FeedbackMetadata> = rt::Global::zeroed();

pub static _As_JSDisposableStackBase_result: rt::Global<*mut JSDisposableStackBase> = rt::Global::zeroed();

pub static _As_TurboshaftWord32Type_result: rt::Global<*mut TurboshaftWord32Type> = rt::Global::zeroed();

pub static _As_AccessorInfo_result: rt::Global<*mut AccessorInfo> = rt::Global::zeroed();

pub static _As_WasmValueObject_result: rt::Global<*mut WasmValueObject> = rt::Global::zeroed();

pub static _As_ObjectBoilerplateDescription_result: rt::Global<*mut ObjectBoilerplateDescription> =
    rt::Global::zeroed();

pub static _As_FixedArray_result: rt::Global<*mut FixedArray> = rt::Global::zeroed();

pub static _As_OrderedHashMap_result: rt::Global<*mut OrderedHashMap> = rt::Global::zeroed();

pub static _As_Hole_result: rt::Global<*mut Hole> = rt::Global::zeroed();

pub static _As_JSAsyncFunctionObject_result: rt::Global<*mut JSAsyncFunctionObject> = rt::Global::zeroed();

pub static _As_JSTemporalPlainDateTime_result: rt::Global<*mut JSTemporalPlainDateTime> = rt::Global::zeroed();

pub static _As_WeakArrayList_result: rt::Global<*mut WeakArrayList> = rt::Global::zeroed();

pub static _As_JSWeakCollection_result: rt::Global<*mut JSWeakCollection> = rt::Global::zeroed();

pub static _As_MegaDomHandler_result: rt::Global<*mut MegaDomHandler> = rt::Global::zeroed();

pub static _As_JSArray_result: rt::Global<*mut JSArray> = rt::Global::zeroed();

pub static _As_JSIteratorZipHelper_result: rt::Global<*mut JSIteratorZipHelper> = rt::Global::zeroed();

pub static _As_WasmNull_result: rt::Global<*mut WasmNull> = rt::Global::zeroed();

pub static _As_JSTemporalDuration_result: rt::Global<*mut JSTemporalDuration> = rt::Global::zeroed();

pub static _As_AllocationSite_result: rt::Global<*mut AllocationSite> = rt::Global::zeroed();

pub static _As_WasmGlobalObject_result: rt::Global<*mut WasmGlobalObject> = rt::Global::zeroed();

pub static _As_TurboshaftFloat64RangeType_result: rt::Global<*mut TurboshaftFloat64RangeType> = rt::Global::zeroed();

pub static _As_CoverageInfo_result: rt::Global<*mut CoverageInfo> = rt::Global::zeroed();

pub static _As_TurbofanHeapConstantType_result: rt::Global<*mut TurbofanHeapConstantType> = rt::Global::zeroed();

pub static _As_JSAsyncGeneratorObject_result: rt::Global<*mut JSAsyncGeneratorObject> = rt::Global::zeroed();

pub static _As_JSTemporalPlainTime_result: rt::Global<*mut JSTemporalPlainTime> = rt::Global::zeroed();

pub static _As_CppHeapExternalObject_result: rt::Global<*mut CppHeapExternalObject> = rt::Global::zeroed();

pub static _As_WasmMemoryObject_result: rt::Global<*mut WasmMemoryObject> = rt::Global::zeroed();

pub static _As_WasmCustomMapWrapper_result: rt::Global<*mut WasmCustomMapWrapper> = rt::Global::zeroed();

pub static _As_JSAsyncFromSyncIterator_result: rt::Global<*mut JSAsyncFromSyncIterator> = rt::Global::zeroed();

pub static _As_TurbofanOtherNumberConstantType_result: rt::Global<*mut TurbofanOtherNumberConstantType> =
    rt::Global::zeroed();

pub static _As_RegisteredSymbolTable_result: rt::Global<*mut RegisteredSymbolTable> = rt::Global::zeroed();

pub static _As_JSSegmentIterator_result: rt::Global<*mut JSSegmentIterator> = rt::Global::zeroed();

pub static _As_WasmFuncRef_result: rt::Global<*mut WasmFuncRef> = rt::Global::zeroed();

pub static _As_JSDataView_result: rt::Global<*mut JSDataView> = rt::Global::zeroed();

pub static _As_JSObjectWithEmbedderSlots_result: rt::Global<*mut JSObjectWithEmbedderSlots> = rt::Global::zeroed();

pub static _As_JSRegExpStringIterator_result: rt::Global<*mut JSRegExpStringIterator> = rt::Global::zeroed();

pub static _As_WasmInstanceObject_result: rt::Global<*mut WasmInstanceObject> = rt::Global::zeroed();

pub static _As_JSDeferredModuleNamespace_result: rt::Global<*mut JSDeferredModuleNamespace> = rt::Global::zeroed();

pub static _As_HashSeedWrapper_result: rt::Global<*mut HashSeedWrapper> = rt::Global::zeroed();

pub static _As_WasmStruct_result: rt::Global<*mut WasmStruct> = rt::Global::zeroed();

pub static _As_JSCollator_result: rt::Global<*mut JSCollator> = rt::Global::zeroed();

pub static _As_TurboshaftType_result: rt::Global<*mut TurboshaftType> = rt::Global::zeroed();

pub static _As_JSRelativeTimeFormat_result: rt::Global<*mut JSRelativeTimeFormat> = rt::Global::zeroed();

pub static _As_JSAPIObjectWithEmbedderSlots_result: rt::Global<*mut JSAPIObjectWithEmbedderSlots> =
    rt::Global::zeroed();

pub static _As_SharedFunctionInfo_result: rt::Global<*mut SharedFunctionInfo> = rt::Global::zeroed();

pub static _As_JSCollection_result: rt::Global<*mut JSCollection> = rt::Global::zeroed();

pub static _As_JSStringIterator_result: rt::Global<*mut JSStringIterator> = rt::Global::zeroed();

pub static _As_JSSpecialObject_result: rt::Global<*mut JSSpecialObject> = rt::Global::zeroed();

pub static _As_InternalizedString_result: rt::Global<*mut InternalizedString> = rt::Global::zeroed();

pub static _As_Microtask_result: rt::Global<*mut Microtask> = rt::Global::zeroed();

pub static _As_NameToIndexHashTable_result: rt::Global<*mut NameToIndexHashTable> = rt::Global::zeroed();

pub static _As_WeakFixedArray_result: rt::Global<*mut WeakFixedArray> = rt::Global::zeroed();

pub static _As_JSV8BreakIterator_result: rt::Global<*mut JSV8BreakIterator> = rt::Global::zeroed();

pub static _As_ByteArray_result: rt::Global<*mut ByteArray> = rt::Global::zeroed();

pub static _As_FixedDoubleArray_result: rt::Global<*mut FixedDoubleArray> = rt::Global::zeroed();

pub static _As_FixedArrayExact_result: rt::Global<*mut FixedArrayExact> = rt::Global::zeroed();

pub static _As_TurboshaftWord64SetType_result: rt::Global<*mut TurboshaftWord64SetType> = rt::Global::zeroed();

pub static _As_WeakHomomorphicFixedArray_result: rt::Global<*mut WeakHomomorphicFixedArray> = rt::Global::zeroed();

pub static _As_JSTypedArray_result: rt::Global<*mut JSTypedArray> = rt::Global::zeroed();

pub static _As_JSSetIterator_result: rt::Global<*mut JSSetIterator> = rt::Global::zeroed();

pub static _As_SimpleNumberDictionary_result: rt::Global<*mut SimpleNumberDictionary> = rt::Global::zeroed();

pub static _As_JSIteratorConcatHelper_result: rt::Global<*mut JSIteratorConcatHelper> = rt::Global::zeroed();

pub static _As_WasmResumeData_result: rt::Global<*mut WasmResumeData> = rt::Global::zeroed();

pub static _As_WasmStackObject_result: rt::Global<*mut WasmStackObject> = rt::Global::zeroed();

pub static _As_ObjectTemplateInfo_result: rt::Global<*mut ObjectTemplateInfo> = rt::Global::zeroed();

pub static _As_WasmSuspendingObject_result: rt::Global<*mut WasmSuspendingObject> = rt::Global::zeroed();

pub static _As_GlobalDictionary_result: rt::Global<*mut GlobalDictionary> = rt::Global::zeroed();

pub static _As_JSDurationFormat_result: rt::Global<*mut JSDurationFormat> = rt::Global::zeroed();

pub static _As_TemplateInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmFastApiCallData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_UninitializedHeapNumber_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSIteratorConcatHelper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_NumberDictionary_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSTemporalPlainYearMonth_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSTemporalZonedDateTime_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_NameToIndexHashTable_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SeqOneByteString_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_DeoptimizationData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSWrappedFunction_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSPromise_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSWeakRef_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_InterceptorInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SmallOrderedNameDictionary_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSIteratorMapHelper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Foreign_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Microtask_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSBoundFunction_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_GlobalDictionary_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SortState_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSTemporalDuration_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSDisposableStackBase_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ScopeInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_NativeContext_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmCustomMapWrapper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurboshaftFloat64Type_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Symbol_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_OnHeapBasicBlockProfilerData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_FixedDoubleArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSRegExpStringIterator_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmCustomMap_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurbofanType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_CppGCManagedBase_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmTagObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmGlobalObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSDurationFormat_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ObjectHashTable_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSTemporalPlainDate_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_FixedArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SeqTwoByteString_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSAPIObjectWithEmbedderSlots_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSSyncDisposableStack_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_FixedArrayBase_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_BigInt_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSValidIteratorWrapper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSFunctionWithPrototype_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_DictionaryTemplateInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_FeedbackMetadata_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSIteratorFilterHelper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurbofanOtherNumberConstantType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_DataHandler_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SeqString_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ExternalTwoByteString_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_PreparseData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Context_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_OrderedHashMap_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ByteArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSSpecialObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSIteratorZipKeyedHelper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSTemporalPlainMonthDay_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TransitionArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Cell_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SimpleNameDictionary_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Boolean_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SlicedString_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmExceptionPackage_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmStackObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurboshaftWord32RangeType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSAsyncFromSyncIterator_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_AbstractCode_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSGlobalObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Oddball_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_FixedArrayExact_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ClosureFeedbackCellArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Struct_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_StoreHandler_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Name_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Module_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_CoverageInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_GcSafeCode_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmStruct_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_PropertyCell_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_NormalizedMapCache_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSSegmentDataObjectWithIsWordLike_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmStringViewIter_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_InternalizedString_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSCollection_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ExternalString_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SmallOrderedHashMap_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurboshaftFloat64RangeType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSMapIterator_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_BigIntBase_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSModuleNamespace_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SharedFunctionInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSArrayIterator_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_OrderedNameDictionary_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_StringSet_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSRelativeTimeFormat_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmNull_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSProxy_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Map_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TemplateLiteralObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmTypeInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_CppHeapExternalObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSArrayBufferView_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSV8BreakIterator_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSIteratorFlatMapHelper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurboshaftWord64Type_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSStringIterator_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSListFormat_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSPluralRules_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSSegmentIterator_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmContinuationObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSDateTimeFormat_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ExternalOneByteString_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSAsyncGeneratorObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSTemporalPlainDateTime_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ArrayList_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_DoubleStringCache_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_FreeSpace_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSIteratorHelper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_LoadHandler_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSDate_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSNumberFormat_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ObjectTemplateInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmValueObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Hole_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_NameDictionary_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSDeferredModuleNamespace_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSSet_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SimpleNumberDictionary_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurbofanUnionType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmTableObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_FeedbackVector_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WeakFixedArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSDetachedTypedArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSReceiver_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSTemporalInstant_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ObjectTwoHashTable_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurboshaftWord64SetType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurboshaftType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_DescriptorArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSCollectionIterator_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSFunctionWithoutPrototype_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSWeakSet_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSAsyncFunctionObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSFunctionOrBoundFunctionOrWrappedFunction_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SourceTextModule_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_String_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_PromiseReactionJobTask_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSFunction_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_FunctionTemplateInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSShadowRealm_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSTemporalPlainTime_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_MegaDomHandler_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SmallOrderedHashSet_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurboshaftFloat64SetType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSWeakMap_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_EphemeronHashTable_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_OrderedHashSet_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmModuleObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSWeakCollection_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurbofanHeapConstantType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSAsyncDisposableStack_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSIteratorDropHelper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_RegExpMatchInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_HashSeedWrapper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_AccessorInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSArrayBuffer_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TemplateInfoWithProperties_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_PrimitiveHeapObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SwissNameDictionary_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurboshaftWord32Type_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmResumeData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSSegmenter_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmSuspendingObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSRawJson_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSArgumentsObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSCustomElementsObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSMessageObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SourceTextModuleInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSDisplayNames_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_DependentCode_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmFuncRef_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSIteratorHelperSimple_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SyntheticModule_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WeakArrayList_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurbofanRangeType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ScriptContextTable_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ThinString_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSExternalObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSRabGsabDataView_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SloppyArgumentsElements_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmInstanceObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSSetIterator_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSRegExp_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSFinalizationRegistry_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ObjectBoilerplateDescription_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ContextCell_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSIteratorTakeHelper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_AllocationSite_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_RegisteredSymbolTable_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSObjectWithEmbedderSlots_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSMap_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSDataView_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurboshaftWord32SetType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSSegmentDataObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmMemoryObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurboshaftWord64RangeType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_HeapNumber_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSDataViewOrRabGsabDataView_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSCollator_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSTypedArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSLocale_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WeakHomomorphicFixedArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_PropertyArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WeakCell_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_FeedbackCell_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_CompilationCacheTable_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSIteratorZipHelper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ConsString_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSPrimitiveWrapper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_EmbedderDataArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ObjectHashSet_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSSegments_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSGeneratorObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TurbofanBitsetType_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_JSGlobalProxy_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn _As_AtomRegExpData_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut AtomRegExpData {
    _As_AtomRegExpData((*obj).base.ptr())
}

pub unsafe fn _As_AtomRegExpData(ptr: usize) -> *mut *mut AtomRegExpData {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<AtomRegExpData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_AtomRegExpData_result_guard.begin() {
        *_As_AtomRegExpData_result.p() = tagged.op_arrow();
        _As_AtomRegExpData_result_guard.end();
    }
    *_As_AtomRegExpData_result.p() = tagged.op_arrow();
    _As_AtomRegExpData_result.p()
}

pub unsafe fn _As_BytecodeArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut BytecodeArray {
    _As_BytecodeArray((*obj).base.ptr())
}

pub unsafe fn _As_BytecodeArray(ptr: usize) -> *mut *mut BytecodeArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<BytecodeArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_BytecodeArray_result_guard.begin() {
        *_As_BytecodeArray_result.p() = tagged.op_arrow();
        _As_BytecodeArray_result_guard.end();
    }
    *_As_BytecodeArray_result.p() = tagged.op_arrow();
    _As_BytecodeArray_result.p()
}

pub unsafe fn _As_Code_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Code {
    _As_Code((*obj).base.ptr())
}

pub unsafe fn _As_Code(ptr: usize) -> *mut *mut Code {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Code>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Code_result_guard.begin() {
        *_As_Code_result.p() = tagged.op_arrow();
        _As_Code_result_guard.end();
    }
    *_As_Code_result.p() = tagged.op_arrow();
    _As_Code_result.p()
}

pub unsafe fn _As_DebugInfo_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut DebugInfo {
    _As_DebugInfo((*obj).base.ptr())
}

pub unsafe fn _As_DebugInfo(ptr: usize) -> *mut *mut DebugInfo {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<DebugInfo>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_DebugInfo_result_guard.begin() {
        *_As_DebugInfo_result.p() = tagged.op_arrow();
        _As_DebugInfo_result_guard.end();
    }
    *_As_DebugInfo_result.p() = tagged.op_arrow();
    _As_DebugInfo_result.p()
}

pub unsafe fn _As_ExposedTrustedObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut ExposedTrustedObject {
    _As_ExposedTrustedObject((*obj).base.ptr())
}

pub unsafe fn _As_ExposedTrustedObject(ptr: usize) -> *mut *mut ExposedTrustedObject {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ExposedTrustedObject>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_ExposedTrustedObject_result_guard.begin() {
        *_As_ExposedTrustedObject_result.p() = tagged.op_arrow();
        _As_ExposedTrustedObject_result_guard.end();
    }
    *_As_ExposedTrustedObject_result.p() = tagged.op_arrow();
    _As_ExposedTrustedObject_result.p()
}

pub unsafe fn _As_InstructionStream_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut InstructionStream {
    _As_InstructionStream((*obj).base.ptr())
}

pub unsafe fn _As_InstructionStream(ptr: usize) -> *mut *mut InstructionStream {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<InstructionStream>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_InstructionStream_result_guard.begin() {
        *_As_InstructionStream_result.p() = tagged.op_arrow();
        _As_InstructionStream_result_guard.end();
    }
    *_As_InstructionStream_result.p() = tagged.op_arrow();
    _As_InstructionStream_result.p()
}

pub unsafe fn _As_InterpreterData_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut InterpreterData {
    _As_InterpreterData((*obj).base.ptr())
}

pub unsafe fn _As_InterpreterData(ptr: usize) -> *mut *mut InterpreterData {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<InterpreterData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_InterpreterData_result_guard.begin() {
        *_As_InterpreterData_result.p() = tagged.op_arrow();
        _As_InterpreterData_result_guard.end();
    }
    *_As_InterpreterData_result.p() = tagged.op_arrow();
    _As_InterpreterData_result.p()
}

pub unsafe fn _As_IrRegExpData_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut IrRegExpData {
    _As_IrRegExpData((*obj).base.ptr())
}

pub unsafe fn _As_IrRegExpData(ptr: usize) -> *mut *mut IrRegExpData {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<IrRegExpData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_IrRegExpData_result_guard.begin() {
        *_As_IrRegExpData_result.p() = tagged.op_arrow();
        _As_IrRegExpData_result_guard.end();
    }
    *_As_IrRegExpData_result.p() = tagged.op_arrow();
    _As_IrRegExpData_result.p()
}

pub unsafe fn _As_ProtectedFixedArray_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut ProtectedFixedArray {
    _As_ProtectedFixedArray((*obj).base.ptr())
}

pub unsafe fn _As_ProtectedFixedArray(ptr: usize) -> *mut *mut ProtectedFixedArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<ProtectedFixedArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_ProtectedFixedArray_result_guard.begin() {
        *_As_ProtectedFixedArray_result.p() = tagged.op_arrow();
        _As_ProtectedFixedArray_result_guard.end();
    }
    *_As_ProtectedFixedArray_result.p() = tagged.op_arrow();
    _As_ProtectedFixedArray_result.p()
}

pub unsafe fn _As_ProtectedWeakFixedArray_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut ProtectedWeakFixedArray {
    _As_ProtectedWeakFixedArray((*obj).base.ptr())
}

pub unsafe fn _As_ProtectedWeakFixedArray(ptr: usize) -> *mut *mut ProtectedWeakFixedArray {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<ProtectedWeakFixedArray>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_ProtectedWeakFixedArray_result_guard.begin() {
        *_As_ProtectedWeakFixedArray_result.p() = tagged.op_arrow();
        _As_ProtectedWeakFixedArray_result_guard.end();
    }
    *_As_ProtectedWeakFixedArray_result.p() = tagged.op_arrow();
    _As_ProtectedWeakFixedArray_result.p()
}

pub unsafe fn _As_RegExpData_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut RegExpData {
    _As_RegExpData((*obj).base.ptr())
}

pub unsafe fn _As_RegExpData(ptr: usize) -> *mut *mut RegExpData {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<RegExpData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_RegExpData_result_guard.begin() {
        *_As_RegExpData_result.p() = tagged.op_arrow();
        _As_RegExpData_result_guard.end();
    }
    *_As_RegExpData_result.p() = tagged.op_arrow();
    _As_RegExpData_result.p()
}

pub unsafe fn _As_SharedFunctionInfoWrapper_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut SharedFunctionInfoWrapper {
    _As_SharedFunctionInfoWrapper((*obj).base.ptr())
}

pub unsafe fn _As_SharedFunctionInfoWrapper(ptr: usize) -> *mut *mut SharedFunctionInfoWrapper {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfoWrapper>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_SharedFunctionInfoWrapper_result_guard.begin() {
        *_As_SharedFunctionInfoWrapper_result.p() = tagged.op_arrow();
        _As_SharedFunctionInfoWrapper_result_guard.end();
    }
    *_As_SharedFunctionInfoWrapper_result.p() = tagged.op_arrow();
    _As_SharedFunctionInfoWrapper_result.p()
}

pub unsafe fn _As_TrustedByteArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut TrustedByteArray {
    _As_TrustedByteArray((*obj).base.ptr())
}

pub unsafe fn _As_TrustedByteArray(ptr: usize) -> *mut *mut TrustedByteArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TrustedByteArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TrustedByteArray_result_guard.begin() {
        *_As_TrustedByteArray_result.p() = tagged.op_arrow();
        _As_TrustedByteArray_result_guard.end();
    }
    *_As_TrustedByteArray_result.p() = tagged.op_arrow();
    _As_TrustedByteArray_result.p()
}

pub unsafe fn _As_TrustedFixedArray_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut TrustedFixedArray {
    _As_TrustedFixedArray((*obj).base.ptr())
}

pub unsafe fn _As_TrustedFixedArray(ptr: usize) -> *mut *mut TrustedFixedArray {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TrustedFixedArray>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TrustedFixedArray_result_guard.begin() {
        *_As_TrustedFixedArray_result.p() = tagged.op_arrow();
        _As_TrustedFixedArray_result_guard.end();
    }
    *_As_TrustedFixedArray_result.p() = tagged.op_arrow();
    _As_TrustedFixedArray_result.p()
}

pub unsafe fn _As_TrustedFixedArrayBase_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TrustedFixedArrayBase {
    _As_TrustedFixedArrayBase((*obj).base.ptr())
}

pub unsafe fn _As_TrustedFixedArrayBase(ptr: usize) -> *mut *mut TrustedFixedArrayBase {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TrustedFixedArrayBase>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TrustedFixedArrayBase_result_guard.begin() {
        *_As_TrustedFixedArrayBase_result.p() = tagged.op_arrow();
        _As_TrustedFixedArrayBase_result_guard.end();
    }
    *_As_TrustedFixedArrayBase_result.p() = tagged.op_arrow();
    _As_TrustedFixedArrayBase_result.p()
}

pub unsafe fn _As_TrustedForeign_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut TrustedForeign {
    _As_TrustedForeign((*obj).base.ptr())
}

pub unsafe fn _As_TrustedForeign(ptr: usize) -> *mut *mut TrustedForeign {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TrustedForeign>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TrustedForeign_result_guard.begin() {
        *_As_TrustedForeign_result.p() = tagged.op_arrow();
        _As_TrustedForeign_result_guard.end();
    }
    *_As_TrustedForeign_result.p() = tagged.op_arrow();
    _As_TrustedForeign_result.p()
}

pub unsafe fn _As_TrustedObject_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut TrustedObject {
    _As_TrustedObject((*obj).base.ptr())
}

pub unsafe fn _As_TrustedObject(ptr: usize) -> *mut *mut TrustedObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<TrustedObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_TrustedObject_result_guard.begin() {
        *_As_TrustedObject_result.p() = tagged.op_arrow();
        _As_TrustedObject_result_guard.end();
    }
    *_As_TrustedObject_result.p() = tagged.op_arrow();
    _As_TrustedObject_result.p()
}

pub unsafe fn _As_TrustedWeakFixedArray_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut TrustedWeakFixedArray {
    _As_TrustedWeakFixedArray((*obj).base.ptr())
}

pub unsafe fn _As_TrustedWeakFixedArray(ptr: usize) -> *mut *mut TrustedWeakFixedArray {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<TrustedWeakFixedArray>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_TrustedWeakFixedArray_result_guard.begin() {
        *_As_TrustedWeakFixedArray_result.p() = tagged.op_arrow();
        _As_TrustedWeakFixedArray_result_guard.end();
    }
    *_As_TrustedWeakFixedArray_result.p() = tagged.op_arrow();
    _As_TrustedWeakFixedArray_result.p()
}

pub unsafe fn _As_UncompiledData_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut UncompiledData {
    _As_UncompiledData((*obj).base.ptr())
}

pub unsafe fn _As_UncompiledData(ptr: usize) -> *mut *mut UncompiledData {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<UncompiledData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_UncompiledData_result_guard.begin() {
        *_As_UncompiledData_result.p() = tagged.op_arrow();
        _As_UncompiledData_result_guard.end();
    }
    *_As_UncompiledData_result.p() = tagged.op_arrow();
    _As_UncompiledData_result.p()
}

pub unsafe fn _As_UncompiledDataWithPreparseData_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut UncompiledDataWithPreparseData {
    _As_UncompiledDataWithPreparseData((*obj).base.ptr())
}

pub unsafe fn _As_UncompiledDataWithPreparseData(ptr: usize) -> *mut *mut UncompiledDataWithPreparseData {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<UncompiledDataWithPreparseData>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_UncompiledDataWithPreparseData_result_guard.begin() {
        *_As_UncompiledDataWithPreparseData_result.p() = tagged.op_arrow();
        _As_UncompiledDataWithPreparseData_result_guard.end();
    }
    *_As_UncompiledDataWithPreparseData_result.p() = tagged.op_arrow();
    _As_UncompiledDataWithPreparseData_result.p()
}

pub unsafe fn _As_UncompiledDataWithPreparseDataAndJob_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut UncompiledDataWithPreparseDataAndJob {
    _As_UncompiledDataWithPreparseDataAndJob((*obj).base.ptr())
}

pub unsafe fn _As_UncompiledDataWithPreparseDataAndJob(ptr: usize) -> *mut *mut UncompiledDataWithPreparseDataAndJob {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<UncompiledDataWithPreparseDataAndJob>(
        GetObjectFromRaw(ptr as *mut rt::c_void),
    );
    if _As_UncompiledDataWithPreparseDataAndJob_result_guard.begin() {
        *_As_UncompiledDataWithPreparseDataAndJob_result.p() = tagged.op_arrow();
        _As_UncompiledDataWithPreparseDataAndJob_result_guard.end();
    }
    *_As_UncompiledDataWithPreparseDataAndJob_result.p() = tagged.op_arrow();
    _As_UncompiledDataWithPreparseDataAndJob_result.p()
}

pub unsafe fn _As_UncompiledDataWithoutPreparseData_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut UncompiledDataWithoutPreparseData {
    _As_UncompiledDataWithoutPreparseData((*obj).base.ptr())
}

pub unsafe fn _As_UncompiledDataWithoutPreparseData(ptr: usize) -> *mut *mut UncompiledDataWithoutPreparseData {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<UncompiledDataWithoutPreparseData>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_UncompiledDataWithoutPreparseData_result_guard.begin() {
        *_As_UncompiledDataWithoutPreparseData_result.p() = tagged.op_arrow();
        _As_UncompiledDataWithoutPreparseData_result_guard.end();
    }
    *_As_UncompiledDataWithoutPreparseData_result.p() = tagged.op_arrow();
    _As_UncompiledDataWithoutPreparseData_result.p()
}

pub unsafe fn _As_UncompiledDataWithoutPreparseDataWithJob_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut UncompiledDataWithoutPreparseDataWithJob {
    _As_UncompiledDataWithoutPreparseDataWithJob((*obj).base.ptr())
}

pub unsafe fn _As_UncompiledDataWithoutPreparseDataWithJob(
    ptr: usize,
) -> *mut *mut UncompiledDataWithoutPreparseDataWithJob {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<UncompiledDataWithoutPreparseDataWithJob>(
        GetObjectFromRaw(ptr as *mut rt::c_void),
    );
    if _As_UncompiledDataWithoutPreparseDataWithJob_result_guard.begin() {
        *_As_UncompiledDataWithoutPreparseDataWithJob_result.p() = tagged.op_arrow();
        _As_UncompiledDataWithoutPreparseDataWithJob_result_guard.end();
    }
    *_As_UncompiledDataWithoutPreparseDataWithJob_result.p() = tagged.op_arrow();
    _As_UncompiledDataWithoutPreparseDataWithJob_result.p()
}

pub unsafe fn _As_WasmCapiFunctionData_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmCapiFunctionData {
    _As_WasmCapiFunctionData((*obj).base.ptr())
}

pub unsafe fn _As_WasmCapiFunctionData(ptr: usize) -> *mut *mut WasmCapiFunctionData {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmCapiFunctionData>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_WasmCapiFunctionData_result_guard.begin() {
        *_As_WasmCapiFunctionData_result.p() = tagged.op_arrow();
        _As_WasmCapiFunctionData_result_guard.end();
    }
    *_As_WasmCapiFunctionData_result.p() = tagged.op_arrow();
    _As_WasmCapiFunctionData_result.p()
}

pub unsafe fn _As_WasmDispatchTable_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmDispatchTable {
    _As_WasmDispatchTable((*obj).base.ptr())
}

pub unsafe fn _As_WasmDispatchTable(ptr: usize) -> *mut *mut WasmDispatchTable {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmDispatchTable>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmDispatchTable_result_guard.begin() {
        *_As_WasmDispatchTable_result.p() = tagged.op_arrow();
        _As_WasmDispatchTable_result_guard.end();
    }
    *_As_WasmDispatchTable_result.p() = tagged.op_arrow();
    _As_WasmDispatchTable_result.p()
}

pub unsafe fn _As_WasmDispatchTableForImports_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmDispatchTableForImports {
    _As_WasmDispatchTableForImports((*obj).base.ptr())
}

pub unsafe fn _As_WasmDispatchTableForImports(ptr: usize) -> *mut *mut WasmDispatchTableForImports {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmDispatchTableForImports>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_WasmDispatchTableForImports_result_guard.begin() {
        *_As_WasmDispatchTableForImports_result.p() = tagged.op_arrow();
        _As_WasmDispatchTableForImports_result_guard.end();
    }
    *_As_WasmDispatchTableForImports_result.p() = tagged.op_arrow();
    _As_WasmDispatchTableForImports_result.p()
}

pub unsafe fn _As_WasmExportedFunctionData_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmExportedFunctionData {
    _As_WasmExportedFunctionData((*obj).base.ptr())
}

pub unsafe fn _As_WasmExportedFunctionData(ptr: usize) -> *mut *mut WasmExportedFunctionData {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmExportedFunctionData>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_WasmExportedFunctionData_result_guard.begin() {
        *_As_WasmExportedFunctionData_result.p() = tagged.op_arrow();
        _As_WasmExportedFunctionData_result_guard.end();
    }
    *_As_WasmExportedFunctionData_result.p() = tagged.op_arrow();
    _As_WasmExportedFunctionData_result.p()
}

pub unsafe fn _As_WasmFunctionData_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmFunctionData {
    _As_WasmFunctionData((*obj).base.ptr())
}

pub unsafe fn _As_WasmFunctionData(ptr: usize) -> *mut *mut WasmFunctionData {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmFunctionData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmFunctionData_result_guard.begin() {
        *_As_WasmFunctionData_result.p() = tagged.op_arrow();
        _As_WasmFunctionData_result_guard.end();
    }
    *_As_WasmFunctionData_result.p() = tagged.op_arrow();
    _As_WasmFunctionData_result.p()
}

pub unsafe fn _As_WasmImportData_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut WasmImportData {
    _As_WasmImportData((*obj).base.ptr())
}

pub unsafe fn _As_WasmImportData(ptr: usize) -> *mut *mut WasmImportData {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmImportData>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmImportData_result_guard.begin() {
        *_As_WasmImportData_result.p() = tagged.op_arrow();
        _As_WasmImportData_result_guard.end();
    }
    *_As_WasmImportData_result.p() = tagged.op_arrow();
    _As_WasmImportData_result.p()
}

pub unsafe fn _As_WasmInternalFunction_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmInternalFunction {
    _As_WasmInternalFunction((*obj).base.ptr())
}

pub unsafe fn _As_WasmInternalFunction(ptr: usize) -> *mut *mut WasmInternalFunction {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmInternalFunction>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_WasmInternalFunction_result_guard.begin() {
        *_As_WasmInternalFunction_result.p() = tagged.op_arrow();
        _As_WasmInternalFunction_result_guard.end();
    }
    *_As_WasmInternalFunction_result.p() = tagged.op_arrow();
    _As_WasmInternalFunction_result.p()
}

pub unsafe fn _As_WasmSuspenderObject_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmSuspenderObject {
    _As_WasmSuspenderObject((*obj).base.ptr())
}

pub unsafe fn _As_WasmSuspenderObject(ptr: usize) -> *mut *mut WasmSuspenderObject {
    let tagged =
        internal_UncheckedCast_Tagged_Object_244_56155::<WasmSuspenderObject>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_WasmSuspenderObject_result_guard.begin() {
        *_As_WasmSuspenderObject_result.p() = tagged.op_arrow();
        _As_WasmSuspenderObject_result_guard.end();
    }
    *_As_WasmSuspenderObject_result.p() = tagged.op_arrow();
    _As_WasmSuspenderObject_result.p()
}

pub unsafe fn _As_WasmTrustedInstanceData_Tagged_HeapObject_ref(
    obj: *mut Tagged_HeapObject,
) -> *mut *mut WasmTrustedInstanceData {
    _As_WasmTrustedInstanceData((*obj).base.ptr())
}

pub unsafe fn _As_WasmTrustedInstanceData(ptr: usize) -> *mut *mut WasmTrustedInstanceData {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<WasmTrustedInstanceData>(GetObjectFromRaw(
        ptr as *mut rt::c_void,
    ));
    if _As_WasmTrustedInstanceData_result_guard.begin() {
        *_As_WasmTrustedInstanceData_result.p() = tagged.op_arrow();
        _As_WasmTrustedInstanceData_result_guard.end();
    }
    *_As_WasmTrustedInstanceData_result.p() = tagged.op_arrow();
    _As_WasmTrustedInstanceData_result.p()
}

pub static _As_ProtectedFixedArray_result: rt::Global<*mut ProtectedFixedArray> = rt::Global::zeroed();

pub static _As_TrustedObject_result: rt::Global<*mut TrustedObject> = rt::Global::zeroed();

pub static _As_UncompiledDataWithoutPreparseDataWithJob_result: rt::Global<
    *mut UncompiledDataWithoutPreparseDataWithJob,
> = rt::Global::zeroed();

pub static _As_ExposedTrustedObject_result: rt::Global<*mut ExposedTrustedObject> = rt::Global::zeroed();

pub static _As_BytecodeArray_result: rt::Global<*mut BytecodeArray> = rt::Global::zeroed();

pub static _As_TrustedByteArray_result: rt::Global<*mut TrustedByteArray> = rt::Global::zeroed();

pub static _As_TrustedWeakFixedArray_result: rt::Global<*mut TrustedWeakFixedArray> = rt::Global::zeroed();

pub static _As_IrRegExpData_result: rt::Global<*mut IrRegExpData> = rt::Global::zeroed();

pub static _As_SharedFunctionInfoWrapper_result: rt::Global<*mut SharedFunctionInfoWrapper> = rt::Global::zeroed();

pub static _As_InterpreterData_result: rt::Global<*mut InterpreterData> = rt::Global::zeroed();

pub static _As_ProtectedWeakFixedArray_result: rt::Global<*mut ProtectedWeakFixedArray> = rt::Global::zeroed();

pub static _As_WasmDispatchTable_result: rt::Global<*mut WasmDispatchTable> = rt::Global::zeroed();

pub static _As_DebugInfo_result: rt::Global<*mut DebugInfo> = rt::Global::zeroed();

pub static _As_Code_result: rt::Global<*mut Code> = rt::Global::zeroed();

pub static _As_UncompiledDataWithoutPreparseData_result: rt::Global<*mut UncompiledDataWithoutPreparseData> =
    rt::Global::zeroed();

pub static _As_WasmSuspenderObject_result: rt::Global<*mut WasmSuspenderObject> = rt::Global::zeroed();

pub static _As_WasmInternalFunction_result: rt::Global<*mut WasmInternalFunction> = rt::Global::zeroed();

pub static _As_UncompiledDataWithPreparseData_result: rt::Global<*mut UncompiledDataWithPreparseData> =
    rt::Global::zeroed();

pub static _As_AtomRegExpData_result: rt::Global<*mut AtomRegExpData> = rt::Global::zeroed();

pub static _As_UncompiledData_result: rt::Global<*mut UncompiledData> = rt::Global::zeroed();

pub static _As_TrustedFixedArray_result: rt::Global<*mut TrustedFixedArray> = rt::Global::zeroed();

pub static _As_WasmFunctionData_result: rt::Global<*mut WasmFunctionData> = rt::Global::zeroed();

pub static _As_WasmImportData_result: rt::Global<*mut WasmImportData> = rt::Global::zeroed();

pub static _As_TrustedForeign_result: rt::Global<*mut TrustedForeign> = rt::Global::zeroed();

pub static _As_InstructionStream_result: rt::Global<*mut InstructionStream> = rt::Global::zeroed();

pub static _As_WasmDispatchTableForImports_result: rt::Global<*mut WasmDispatchTableForImports> = rt::Global::zeroed();

pub static _As_TrustedFixedArrayBase_result: rt::Global<*mut TrustedFixedArrayBase> = rt::Global::zeroed();

pub static _As_WasmCapiFunctionData_result: rt::Global<*mut WasmCapiFunctionData> = rt::Global::zeroed();

pub static _As_UncompiledDataWithPreparseDataAndJob_result: rt::Global<*mut UncompiledDataWithPreparseDataAndJob> =
    rt::Global::zeroed();

pub static _As_WasmExportedFunctionData_result: rt::Global<*mut WasmExportedFunctionData> = rt::Global::zeroed();

pub static _As_RegExpData_result: rt::Global<*mut RegExpData> = rt::Global::zeroed();

pub static _As_WasmTrustedInstanceData_result: rt::Global<*mut WasmTrustedInstanceData> = rt::Global::zeroed();

pub static _As_TrustedFixedArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_InstructionStream_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_RegExpData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TrustedByteArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmDispatchTable_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ExposedTrustedObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TrustedForeign_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TrustedFixedArrayBase_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_UncompiledDataWithPreparseData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_DebugInfo_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmCapiFunctionData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TrustedWeakFixedArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_TrustedObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_InterpreterData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_BytecodeArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmImportData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmFunctionData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmTrustedInstanceData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmDispatchTableForImports_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_UncompiledData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_UncompiledDataWithPreparseDataAndJob_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_SharedFunctionInfoWrapper_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_UncompiledDataWithoutPreparseDataWithJob_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Code_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_AtomRegExpData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_IrRegExpData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_UncompiledDataWithoutPreparseData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmInternalFunction_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ProtectedFixedArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_ProtectedWeakFixedArray_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmSuspenderObject_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_WasmExportedFunctionData_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn _As_False_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut False {
    _As_False((*obj).base.ptr())
}

pub unsafe fn _As_False(ptr: usize) -> *mut *mut False {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<False>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_False_result_guard.begin() {
        *_As_False_result.p() = tagged.op_arrow();
        _As_False_result_guard.end();
    }
    *_As_False_result.p() = tagged.op_arrow();
    _As_False_result.p()
}

pub unsafe fn _As_Null_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Null {
    _As_Null((*obj).base.ptr())
}

pub unsafe fn _As_Null(ptr: usize) -> *mut *mut Null {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Null>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Null_result_guard.begin() {
        *_As_Null_result.p() = tagged.op_arrow();
        _As_Null_result_guard.end();
    }
    *_As_Null_result.p() = tagged.op_arrow();
    _As_Null_result.p()
}

pub unsafe fn _As_True_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut True {
    _As_True((*obj).base.ptr())
}

pub unsafe fn _As_True(ptr: usize) -> *mut *mut True {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<True>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_True_result_guard.begin() {
        *_As_True_result.p() = tagged.op_arrow();
        _As_True_result_guard.end();
    }
    *_As_True_result.p() = tagged.op_arrow();
    _As_True_result.p()
}

pub unsafe fn _As_Undefined_Tagged_HeapObject_ref(obj: *mut Tagged_HeapObject) -> *mut *mut Undefined {
    _As_Undefined((*obj).base.ptr())
}

pub unsafe fn _As_Undefined(ptr: usize) -> *mut *mut Undefined {
    let tagged = internal_UncheckedCast_Tagged_Object_244_56155::<Undefined>(GetObjectFromRaw(ptr as *mut rt::c_void));
    if _As_Undefined_result_guard.begin() {
        *_As_Undefined_result.p() = tagged.op_arrow();
        _As_Undefined_result_guard.end();
    }
    *_As_Undefined_result.p() = tagged.op_arrow();
    _As_Undefined_result.p()
}

pub static _As_True_result: rt::Global<*mut True> = rt::Global::zeroed();

pub static _As_Undefined_result: rt::Global<*mut Undefined> = rt::Global::zeroed();

pub static _As_Null_result: rt::Global<*mut Null> = rt::Global::zeroed();

pub static _As_False_result: rt::Global<*mut False> = rt::Global::zeroed();

pub static _As_Undefined_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_False_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_Null_result_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static _As_True_result_guard: rt::StaticGuard = rt::StaticGuard::new();

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_Object")]
pub unsafe extern "C" fn _v8_internal_Print_Object_c(p0: *mut rt::c_void) { _v8_internal_Print_Object(p0) }

pub unsafe fn _v8_internal_Print_Object(object: *mut rt::c_void) { Print(GetObjectFromRaw(object)); }

/// Used by lldb_visualizers.py to create a representation of a V8 object.
pub unsafe fn _v8_internal_Print_Object_To_String(ret: *mut basic_string<i8>, object: *mut rt::c_void) {
    rt::local!(strm, stringstream);
    stringstream::ctor(strm);
    let _strm = rt::guard(strm);
    Print_ostream_ref(
        GetObjectFromRaw(object),
        (strm as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, strm);
}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_LoadHandler")]
pub unsafe extern "C" fn _v8_internal_Print_LoadHandler_c(p0: *mut rt::c_void) { _v8_internal_Print_LoadHandler(p0) }

pub unsafe fn _v8_internal_Print_LoadHandler(object: *mut rt::c_void) {}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_StoreHandler")]
pub unsafe extern "C" fn _v8_internal_Print_StoreHandler_c(p0: *mut rt::c_void) { _v8_internal_Print_StoreHandler(p0) }

pub unsafe fn _v8_internal_Print_StoreHandler(object: *mut rt::c_void) {}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_Code")]
pub unsafe extern "C" fn _v8_internal_Print_Code_c(p0: *mut rt::c_void) { _v8_internal_Print_Code(p0) }

pub unsafe fn _v8_internal_Print_Code(object: *mut rt::c_void) {
    let address = object as usize;
    let isolate = Isolate::Current();
    let wasm_code = WasmCodeManager::LookupCode_Isolate_ptr(GetWasmCodeManager(), isolate, address);
    if !wasm_code.is_null() {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        WasmCode::Disassemble(wasm_code, std::ptr::null::<i8>(), os as *mut ostream, address);
        return;
    }
    let mut lookup_result = Heap::TryFindCodeForInnerPointerForPrinting(Isolate::heap(isolate), address);
    if !lookup_result.base.base.base.base.base.__Cr_has_value_const_bef97() {
        PrintF(c"%p is not within the current isolate's code or embedded spaces\n".as_ptr(), rt::va!(object));
        return;
    }
    Print_1_usize(
        (*__Cr_optional_15d95::<internal_Tagged_c3d49<Code>>::__Cr_value_f7c19(&raw mut lookup_result)).base.base,
    );
}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_Dispatch_Handle")]
pub unsafe extern "C" fn _v8_internal_Print_Dispatch_Handle_c(p0: u32) { _v8_internal_Print_Dispatch_Handle(p0) }

pub unsafe fn _v8_internal_Print_Dispatch_Handle(handle: u32) {
    JSDispatchTable::PrintEntry(
        Isolate::js_dispatch_table(Isolate::Current()),
        StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_feac3(handle),
    );
}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_OnlyCode")]
pub unsafe extern "C" fn _v8_internal_Print_OnlyCode_c(p0: *mut rt::c_void, p1: usize) {
    _v8_internal_Print_OnlyCode(p0, p1)
}

pub unsafe fn _v8_internal_Print_OnlyCode(object: *mut rt::c_void, range_limit: usize) {
    let address = object as usize;
    let isolate = Isolate::Current();
    if !WasmCodeManager::LookupCode_Isolate_ptr(GetWasmCodeManager(), isolate, address).is_null() {
        PrintF(c"Not supported on wasm code".as_ptr(), rt::va!());
        return;
    }
    let lookup_result = Heap::TryFindCodeForInnerPointerForPrinting(Isolate::heap(isolate), address);
    if !lookup_result.base.base.base.base.base.__Cr_has_value_const_bef97() {
        PrintF(c"%p is not within the current isolate's code or embedded spaces\n".as_ptr(), rt::va!(object));
    }
}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_StackTrace")]
pub unsafe extern "C" fn _v8_internal_Print_StackTrace_c() { _v8_internal_Print_StackTrace() }

pub unsafe fn _v8_internal_Print_StackTrace() {
    let isolate = Isolate::Current();
    Isolate::PrintStack(
        isolate,
        *stdout.p(),
        Isolate::kPrintStackVerbose,
        StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
    );
}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_StackTraceConcise")]
pub unsafe extern "C" fn _v8_internal_Print_StackTraceConcise_c() { _v8_internal_Print_StackTraceConcise() }

pub unsafe fn _v8_internal_Print_StackTraceConcise() {
    let isolate = Isolate::Current();
    Isolate::PrintStack(
        isolate,
        *stdout.p(),
        Isolate::kPrintStackConcise,
        StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
    );
}

/// This class is easy to navigate in a GUI debugger and not intended for
/// use elsewhere.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceDebugDetails {
    pub type_: StackFrame_Type,
    pub summary: basic_string<i8>,
    pub functions: vector_Tagged_SharedFunctionInfo,
    pub expressions: vector_Tagged_Object,
}

impl rt::Destroy for StackTraceDebugDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTraceDebugDetails) { StackTraceDebugDetails::dtor(this) }
}

impl StackTraceDebugDetails {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).summary);
        (*this).functions = vector_Tagged_SharedFunctionInfo::new();
        (*this).expressions = vector_Tagged_Object::new();
    }

    #[inline]
    pub unsafe fn ctor_StackTraceDebugDetails_ref(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).summary, &raw mut (*p1).summary);
        (*this).functions = vector_Tagged_SharedFunctionInfo::__Cr_new_T_8c437(&raw mut (*p1).functions);
        (*this).expressions = vector_Tagged_Object::__Cr_new_T_8c437(&raw mut (*p1).expressions);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Tagged_Object::__Cr_dtor_6810b(&raw mut (*this).expressions);
        vector_Tagged_SharedFunctionInfo::__Cr_dtor_6810b(&raw mut (*this).functions);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).summary);
    }
}

/// Used by lldb_visualizers.py to create a representation of the V8 stack.
pub unsafe fn _v8_internal_Expand_StackTrace(ret: *mut vector_StackTraceDebugDetails, isolate: *mut Isolate) {
    *ret = vector_StackTraceDebugDetails::new();
    let _stack = rt::guard(ret);
    let mut frame_index: i32 = 0;
    {
        rt::local!(it, StackFrameIterator);
        StackFrameIterator::ctor(it, isolate);
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            {
                let frame = CommonFrame::cast(StackFrameIterator::frame(it));
                rt::local!(details, StackTraceDebugDetails);
                StackTraceDebugDetails::ctor(details);
                let _details = rt::guard(details);
                (*details).type_ = ((**(frame as *const *const StackFrame_vtable)).type_)(frame as *const StackFrame);
                if StackFrame::is_javascript(frame as *const StackFrame) {
                    let this_1 = JavaScriptFrame::cast(frame as *mut StackFrame) as *const JavaScriptFrame;
                    ((**(this_1 as *const *const JavaScriptFrame_vtable)).GetFunctions)(
                        this_1,
                        &raw mut (*details).functions,
                    );
                    if !StackFrame::is_optimized_js(frame as *const StackFrame) {
                        let exprcount = CommonFrame::ComputeExpressionsCount(frame);
                        for i in 0..exprcount {
                            vector_Tagged_Object::__Cr_push_back_T_780bf(
                                &raw mut (*details).expressions,
                                CommonFrame::GetExpression(frame, i),
                            );
                        }
                    }
                }
                let _scope = rt::scoped(HandleScope::new(isolate));
                StringStream::ClearMentionedObjectCache(isolate);
                let mut allocator = HeapStringAllocator::new();
                let _allocator = rt::guard(&raw mut allocator);
                let mut accumulator =
                    StringStream::new(&raw mut allocator as *mut StringAllocator, StringStream::kPrintObjectVerbose);
                ((**(frame as *const *const StackFrame_vtable)).Print)(
                    frame as *const StackFrame,
                    &raw mut accumulator,
                    StackFrame::OVERVIEW,
                    frame_index,
                    rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
                );
                frame_index = frame_index.wrapping_add(1);
                let mut overview = StringStream::ToCString(&raw const accumulator);
                let _overview = rt::guard(&raw mut overview);
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*details).summary, overview.get());
                vector_StackTraceDebugDetails::push_back_StackTraceDebugDetails_ref(ret, details);
            }
            StackFrameIterator::Advance(it);
        }
    }
    core::mem::forget(_stack);
}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_TransitionTree")]
pub unsafe extern "C" fn _v8_internal_Print_TransitionTree_c(p0: *mut rt::c_void, p1: bool) {
    _v8_internal_Print_TransitionTree(p0, p1)
}

pub unsafe fn _v8_internal_Print_TransitionTree(object: *mut rt::c_void, start_at_root: bool) {
    let o = GetObjectFromRaw(object);
    if !IsMap(o) {
        rt::printf(c"Please provide a valid Map\n".as_ptr(), rt::va!());
    }
}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_Object_MarkBit")]
pub unsafe extern "C" fn _v8_internal_Print_Object_MarkBit_c(p0: *mut rt::c_void) {
    _v8_internal_Print_Object_MarkBit(p0)
}

pub unsafe fn _v8_internal_Print_Object_MarkBit(object: *mut rt::c_void) {}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_FunctionCallbackInfo")]
pub unsafe extern "C" fn _v8_internal_Print_FunctionCallbackInfo_c(p0: *mut rt::c_void) {
    _v8_internal_Print_FunctionCallbackInfo(p0)
}

pub unsafe fn _v8_internal_Print_FunctionCallbackInfo(function_callback_info: *mut rt::c_void) {}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_PropertyCallbackInfo")]
pub unsafe extern "C" fn _v8_internal_Print_PropertyCallbackInfo_c(p0: *mut rt::c_void) {
    _v8_internal_Print_PropertyCallbackInfo(p0)
}

pub unsafe fn _v8_internal_Print_PropertyCallbackInfo(property_callback_info: *mut rt::c_void) {}
