// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/objects-printer.cc

use crate::instance_types;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::stdout;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::ios::{dec, hex};
use crate::lib::math::isnan_f64;
use crate::lib::memory::UniquePtrI8Array;
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_i8, print_str};
use crate::lib::span::span;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::vector::{
    VectorObjectTaggedAllocator, VectorSharedFunctionInfoTaggedAllocator, VectorStackTraceDebugDetails,
};
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::logging::unreachable;
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::{StrongAlias, print_gc_epoch};
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    ACQUIRE_LOAD, ExtendedMapKind, HeapObjectReferenceType, MAX_SAFE_INTEGER, MIN_SAFE_INTEGER, RELAXED_LOAD,
    print_extended_map_kind,
};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::copies::base::macros::round_down_4294967296;
use crate::src::debug::debug_wasm_objects::WasmValueObject;
use crate::src::execution::frames::{
    CommonFrame, JavaScriptFrame, JavaScriptFrameVtable, StackFrame, StackFrameIterator, StackFrameIteratorBase,
    StackFramePrintMode, StackFrameType, StackFrameVtable,
};
use crate::src::execution::isolate::{Isolate, PrintStackMode};
use crate::src::execution::isolate_utils::get_isolate_from_heap_object;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler};
use crate::src::numbers::conversions::{double_to_integer, is_minus_zero};
use crate::src::objects::{objects, tagged_impl};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::{AliasedArgumentsEntry, JSArgumentsObject, SloppyArgumentsElements};
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{
    cast, cast_ptr, is_heap_object, trusted_cast_ptr, unchecked_cast, unchecked_cast_2, unchecked_cast_ptr,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper, GcSafeCode};
use crate::src::objects::code_kind::code_kind_to_string;
use crate::src::objects::compilation_cache_table::CompilationCacheTable;
use crate::src::objects::contexts::{
    Context, ContextCell, ContextCellState, NativeContext, ScriptContextTable, print_context_cell_state,
};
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
use crate::src::objects::elements_kind::elements_kind_to_string;
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, FixedArrayExact, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TaggedArrayBaseScriptContextTable, TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray,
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
use crate::src::objects::heap_object::{
    CastTraitsString, HeapObject, is_accessor_pair, is_map, is_wasm_custom_map_heap_object,
};
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{is_any_wasm_object_map, is_context_map, is_js_object_map, is_trusted_object};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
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
use crate::src::objects::map::{
    CastTraitsExtendedMap, ExtendedMap, Map, NormalizedMapCache, is_meta_map, is_meta_map_heap_object_ptr,
};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{AsyncResumeTask, CallableTask, CallbackTask, Microtask};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module, ScriptOrModule};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::DoubleStringCache;
use crate::src::objects::objects::{
    Brief, CastTraitsJSObject, Object, VARIABLE_SIZE_SENTINEL, outside_sandbox_or_in_readonly_space, print,
    print_brief, print_instance_type, print_with_os,
};
use crate::src::objects::oddball::{
    Boolean, CastTraitsFalse, CastTraitsNull, CastTraitsTrue, CastTraitsUndefined, False, Null, Oddball, True,
    Undefined,
};
use crate::src::objects::oddball_predicates::{
    is_arguments_marker, is_basic_block_counters_marker, is_exception_hole, is_hash_table_hole, is_optimized_out,
    is_promise_hole, is_property_cell_hole, is_self_reference_marker, is_stale_register, is_tdz_hole,
    is_termination_exception, is_the_hole, is_undefined, is_uninitialized_hole, is_wasm_null_heap_object,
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
    INVALID_ENUM_CACHE_SENTINEL, PropertyDetails, PropertyDetailsPrintMode, PropertyLocation,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::{ScopeInfo, print_scope_type};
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
    SeqString, SeqTwoByteString, SlicedString, String, ThinString,
};
use crate::src::objects::string_set::StringSet;
use crate::src::objects::struct_::{AccessorPair, ClassPositions, ForInEnumeratorHolder, Struct, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedStringUnion};
use crate::src::objects::tagged_impl::{short_print_ostream, short_print_string_stream};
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
use crate::src::objects::union::Union;
use crate::src::roots::roots::get_read_only_roots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::strings::string_stream::{HeapStringAllocator, ObjectPrintMode, StringAllocator, StringStream};
use crate::src::utils::ostreams::{AsHex, StdoutStream, print_as_hex};
use crate::src::utils::utils::print_f;
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCodeManager};
use crate::src::wasm::wasm_engine::get_wasm_code_manager;
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCapiFunctionData, WasmContinuationObject, WasmCustomMap, WasmCustomMapWrapper, WasmDispatchTable,
    WasmDispatchTableForImports, WasmExceptionPackage, WasmExceptionTag, WasmExportedFunctionData, WasmFastApiCallData,
    WasmFuncRef, WasmFunctionData, WasmGlobalObject, WasmImportData, WasmInstanceObject, WasmInternalFunction,
    WasmMemoryObject, WasmModuleObject, WasmNull, WasmObject, WasmResumeData, WasmStackObject, WasmStringViewIter,
    WasmStruct, WasmSuspenderObject, WasmSuspendingObject, WasmTableObject, WasmTagObject, WasmTrustedInstanceData,
    WasmTypeInfo,
};
use rt::offset_of;

pub static UNAVAILABLE_STRING: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"unavailable"));

pub unsafe fn print_double(os: *mut basic_ostream, val: f64) {
    if is_minus_zero(val) {
        print_str(os, c"-0.0".as_ptr());
    } else if val == double_to_integer(val) && val >= MIN_SAFE_INTEGER && val <= MAX_SAFE_INTEGER {
        // Print integer HeapNumbers in safe integer range with max precision: as
        // 9007199254740991.0 instead of 9.0072e+15
        let i: isize = rt::f64_to_isize(val);
        print_str(basic_ostream::shl_isize(os, i), c".0".as_ptr());
    } else if isnan_f64(val) {
        print_str(
            basic_ostream::shl_2(
                basic_ostream::shl_usize(
                    basic_ostream::shl_2(print_str(basic_ostream::shl_f64(os, val), c" (0x".as_ptr()), Some(hex)),
                    double_to_uint64(val),
                ),
                Some(dec),
            ),
            c")".as_ptr(),
        );
    } else {
        basic_ostream::shl_f64(os, val);
    }
}

impl HeapObject {
    pub unsafe fn print(this: *mut Self) { Self::print_with_obj(TaggedObject::from_heap_object(this)); }

    pub unsafe fn print_with_obj(obj: TaggedObject) { print(obj); }

    pub unsafe fn print_with_obj_and_os(obj: TaggedObject, os: *mut basic_ostream) { print_with_os(obj, os); }

    /// Dispatched behavior.
    pub unsafe fn heap_object_short_print(this: *mut Self, os: *mut basic_ostream) {
        print_str(print_as_hex(os, &AsHex::address(Self::ptr(this))), c" ".as_ptr());
        // short_print of various object types (e.g. JSPrimitiveWrapper, Tuple2, Cell,
        // PropertyCell, ContextCell, etc.) recursively calls short_print on nested
        // tagged fields. With in-sandbox memory corruption, an attacker can construct
        // arbitrarily deep chains or cycles of such objects to exhaust the native
        // stack during diagnostic printing. Limit the recursion depth to prevent
        // stack overflows.
        let max_short_print_recursion_depth: i32 = 4;
        if *RECURSION_DEPTH.p() >= max_short_print_recursion_depth {
            print_str(os, c"<...>".as_ptr());
            return;
        }
        let _recursion_guard =
            rt::scoped(ScopedModification::<i32>::new(RECURSION_DEPTH.p(), (*RECURSION_DEPTH.p()).wrapping_add(1)));
        if is_wasm_null_heap_object(TaggedHeapObject::from_heap_object(this)) {
            print_str(os, c"WasmNull".as_ptr());
            return;
        }
        if is_heap_object::<String, CastTraitsString>(this) {
            rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
            let mut accumulator =
                StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
            String::string_short_print(
                cast_ptr::<Self, String, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow(),
                &raw mut accumulator,
            );
            print_str(os, rt::scoped(StringStream::to_c_string(&raw const accumulator)).0.get());
            return;
        }
        if is_heap_object::<JSObject, CastTraitsJSObject>(this) {
            rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
            let mut accumulator =
                StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
            JSObject::js_object_short_print(
                cast_ptr::<Self, JSObject, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow(),
                &raw mut accumulator,
            );
            print_str(os, rt::scoped(StringStream::to_c_string(&raw const accumulator)).0.get());
            return;
        }
        let instance_type = Map::instance_type(Self::map(this).arrow());
        // Skip invalid trusted objects. Technically it'd be fine to still handle
        // them below since we only print the objects, but such an object will
        // quickly lead to out-of-sandbox segfaults and so fuzzers will complain.
        if is_trusted_object(instance_type)
            && !outside_sandbox_or_in_readonly_space(TaggedHeapObject::from_heap_object(this))
        {
            print_str(os, c"<Invalid TrustedObject (outside trusted space)>\n".as_ptr());
            return;
        }
        match instance_type {
            instance_types::MAP_TYPE => {
                let map = cast_ptr::<Self, Map, TaggedHeapObject>(this, SourceLocation::current_if_debug());
                if is_meta_map(map) {
                    // This is one of the meta maps, print only relevant fields.
                    print_str(
                        print_brief(
                            print_str(os, c"<MetaMap (".as_ptr()),
                            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                Map::native_context_or_null(map.arrow()).base,
                            ),
                        ),
                        c")>".as_ptr(),
                    );
                } else {
                    if Map::is_extended_map(map.arrow()) {
                        print_str(os, c"<ExtendedMap".as_ptr());
                    } else {
                        print_str(os, c"<Map".as_ptr());
                    }
                    if Map::instance_size(map.arrow()) != VARIABLE_SIZE_SENTINEL {
                        print_str(
                            basic_ostream::shl_i32(print_str(os, c"[".as_ptr()), Map::instance_size(map.arrow())),
                            c"]".as_ptr(),
                        );
                    }
                    print_str(os, c"(".as_ptr());
                    if is_js_object_map(map) {
                        print_str(os, elements_kind_to_string(Map::elements_kind(map.arrow())));
                    } else {
                        print_instance_type(os, Map::instance_type(map.arrow()));
                    }
                    print_str(os, c")>".as_ptr());
                }
            }
            instance_types::AWAIT_CONTEXT_TYPE => {
                print_str(os, c"<AwaitContext generator= ".as_ptr());
                rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
                let mut accumulator =
                    StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
                short_print_string_stream::<{ HeapObjectReferenceType::STRONG as i32 }>(
                    Context::extension(
                        cast_ptr::<Self, Context, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow(),
                    )
                    .base,
                    &raw mut accumulator,
                );
                print_str(os, rt::scoped(StringStream::to_c_string(&raw const accumulator)).0.get());
                print_i8(os, b'>' as i8);
            }
            instance_types::BLOCK_CONTEXT_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<BlockContext[".as_ptr()),
                        Context::length(
                            cast_ptr::<Self, Context, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::CATCH_CONTEXT_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<CatchContext[".as_ptr()),
                        Context::length(
                            cast_ptr::<Self, Context, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<DebugEvaluateContext[".as_ptr()),
                        Context::length(
                            cast_ptr::<Self, Context, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::EVAL_CONTEXT_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<EvalContext[".as_ptr()),
                        Context::length(
                            cast_ptr::<Self, Context, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::FUNCTION_CONTEXT_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<FunctionContext[".as_ptr()),
                        Context::length(
                            cast_ptr::<Self, Context, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::MODULE_CONTEXT_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<ModuleContext[".as_ptr()),
                        Context::length(
                            cast_ptr::<Self, Context, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::NATIVE_CONTEXT_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<NativeContext[".as_ptr()),
                        Context::length(
                            cast_ptr::<Self, Context, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::SCRIPT_CONTEXT_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<ScriptContext[".as_ptr()),
                        Context::length(
                            cast_ptr::<Self, Context, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::WITH_CONTEXT_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<WithContext[".as_ptr()),
                        Context::length(
                            cast_ptr::<Self, Context, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE => {
                print_str(
                    basic_ostream::shl_u32(
                        print_str(os, c"<ScriptContextTable[".as_ptr()),
                        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(
                            &mut TaggedArrayBaseScriptContextTable::capacity(
                                cast_ptr::<Self, ScriptContextTable, TaggedHeapObject>(
                                    this,
                                    SourceLocation::current_if_debug(),
                                )
                                .arrow() as *const TaggedArrayBaseScriptContextTable,
                            ),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::HASH_TABLE_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<HashTable[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, FixedArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::ORDERED_HASH_MAP_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<OrderedHashMap[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, FixedArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::ORDERED_HASH_SET_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<OrderedHashSet[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, FixedArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::ORDERED_NAME_DICTIONARY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<OrderedNameDictionary[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, FixedArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::NAME_DICTIONARY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<NameDictionary[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, FixedArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::SWISS_NAME_DICTIONARY_TYPE => {
                print_str(
                    basic_ostream::shl_u32(
                        print_str(os, c"<SwissNameDictionary[".as_ptr()),
                        SwissNameDictionary::capacity(
                            cast_ptr::<Self, SwissNameDictionary, TaggedHeapObject>(
                                this,
                                SourceLocation::current_if_debug(),
                            )
                            .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::GLOBAL_DICTIONARY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<GlobalDictionary[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, FixedArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::NUMBER_DICTIONARY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<NumberDictionary[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, FixedArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<SimpleNumberDictionary[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, FixedArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::FIXED_ARRAY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<FixedArray[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, FixedArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<ObjectBoilerplateDescription[".as_ptr()),
                        &<TaggedArrayBase<ObjectBoilerplateDescription, Object>>::capacity(
                            cast_ptr::<Self, ObjectBoilerplateDescription, TaggedHeapObject>(
                                this,
                                SourceLocation::current_if_debug(),
                            )
                            .arrow()
                                as *const TaggedArrayBase<ObjectBoilerplateDescription, Object>,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::FIXED_DOUBLE_ARRAY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<FixedDoubleArray[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, FixedDoubleArray, TaggedHeapObject>(
                                this,
                                SourceLocation::current_if_debug(),
                            )
                            .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::BYTE_ARRAY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<ByteArray[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, ByteArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::BYTECODE_ARRAY_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<BytecodeArray[".as_ptr()),
                        BytecodeArray::length(
                            trusted_cast_ptr::<Self, Tagged<BytecodeArray>, TaggedHeapObject, BytecodeArray>(this)
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::DESCRIPTOR_ARRAY_TYPE => {
                print_str(
                    basic_ostream::shl_i16(
                        print_str(os, c"<DescriptorArray[".as_ptr()),
                        DescriptorArray::number_of_descriptors(
                            cast_ptr::<Self, DescriptorArray, TaggedHeapObject>(
                                this,
                                SourceLocation::current_if_debug(),
                            )
                            .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::WEAK_FIXED_ARRAY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<WeakFixedArray[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, WeakFixedArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::TRUSTED_FIXED_ARRAY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<TrustedFixedArray[".as_ptr()),
                        &TrustedFixedArrayBase::length(
                            trusted_cast_ptr::<Self, Tagged<TrustedFixedArray>, TaggedHeapObject, TrustedFixedArray>(
                                this,
                            )
                            .arrow() as *const TrustedFixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<TrustedWeakFixedArray[".as_ptr()),
                        &TrustedFixedArrayBase::length(
                            trusted_cast_ptr::<
                                Self,
                                Tagged<TrustedWeakFixedArray>,
                                TaggedHeapObject,
                                TrustedWeakFixedArray,
                            >(this)
                            .arrow() as *const TrustedFixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::PROTECTED_FIXED_ARRAY_TYPE => {
                print_str(print_gc_epoch::<HeapObjectSizeTag>(print_str(os, c"<ProtectedFixedArray[".as_ptr()), &TrustedFixedArrayBase::length(trusted_cast_ptr::<Self, Tagged<ProtectedFixedArray>, TaggedHeapObject, ProtectedFixedArray>(this).arrow() as *const TrustedFixedArrayBase)), c"]>".as_ptr());
            }
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<ProtectedWeakFixedArray[".as_ptr()),
                        &TrustedFixedArrayBase::length(
                            trusted_cast_ptr::<
                                Self,
                                Tagged<ProtectedWeakFixedArray>,
                                TaggedHeapObject,
                                ProtectedWeakFixedArray,
                            >(this)
                            .arrow() as *const TrustedFixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::TRANSITION_ARRAY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<TransitionArray[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, TransitionArray, TaggedHeapObject>(
                                this,
                                SourceLocation::current_if_debug(),
                            )
                            .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::PROPERTY_ARRAY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<PropertyArray[".as_ptr()),
                        &PropertyArray::length(
                            cast_ptr::<Self, PropertyArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::CONTEXT_CELL_TYPE => {
                let cell = cast_ptr::<Self, ContextCell, TaggedHeapObject>(this, SourceLocation::current_if_debug());
                print_context_cell_state(print_str(os, c"<ContextCell[".as_ptr()), ContextCell::state(cell.arrow()));
                match ContextCell::state(cell.arrow()) {
                    ContextCellState::Const | ContextCellState::Smi => {
                        print_brief(
                            print_str(os, c"=".as_ptr()),
                            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                ContextCell::tagged_value(cell.arrow()).base.base,
                            ),
                        );
                    }
                    ContextCellState::Int32 => {
                        basic_ostream::shl_i32(print_str(os, c"=".as_ptr()), ContextCell::int32_value(cell.arrow()));
                    }
                    ContextCellState::Float64 => {
                        basic_ostream::shl_f64(print_str(os, c"=".as_ptr()), ContextCell::float64_value(cell.arrow()));
                    }
                    ContextCellState::Detached => {}
                }
                print_str(os, c"]>".as_ptr());
            }
            instance_types::FEEDBACK_CELL_TYPE => {
                let roots = get_read_only_roots();
                print_str(os, c"<FeedbackCell[".as_ptr());
                if Self::map(this).base.base.eq(roots.no_closures_cell_map().base.base.base) {
                    print_str(os, c"no feedback".as_ptr());
                } else if Self::map(this).base.base.eq(roots.one_closure_cell_map().base.base.base) {
                    print_str(os, c"one closure".as_ptr());
                } else if Self::map(this).base.base.eq(roots.many_closures_cell_map().base.base.base) {
                    print_str(os, c"many closures".as_ptr());
                } else {
                    print_str(os, c"!!!INVALID MAP!!!".as_ptr());
                }
                print_str(os, c"]>".as_ptr());
            }
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<ClosureFeedbackCellArray[".as_ptr()),
                        &FixedArrayBase::length(
                            cast_ptr::<Self, ClosureFeedbackCellArray, TaggedHeapObject>(
                                this,
                                SourceLocation::current_if_debug(),
                            )
                            .arrow() as *const FixedArrayBase,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::FEEDBACK_VECTOR_TYPE => {
                print_str(
                    print_gc_epoch::<HeapObjectSizeTag>(
                        print_str(os, c"<FeedbackVector[".as_ptr()),
                        &FeedbackVector::length(
                            cast_ptr::<Self, FeedbackVector, TaggedHeapObject>(
                                this,
                                SourceLocation::current_if_debug(),
                            )
                            .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::FREE_SPACE_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<FreeSpace[".as_ptr()),
                        FreeSpace::size_with_relaxed_load_tag(
                            cast_ptr::<Self, FreeSpace, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                .arrow(),
                            RELAXED_LOAD,
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::PREPARSE_DATA_TYPE => {
                let data = cast_ptr::<Self, PreparseData, TaggedHeapObject>(this, SourceLocation::current_if_debug());
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(os, c"<PreparseData[data=".as_ptr()),
                                PreparseData::data_length(data.arrow()),
                            ),
                            c" children=".as_ptr(),
                        ),
                        PreparseData::children_length(data.arrow()),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
                let data = trusted_cast_ptr::<
                    Self,
                    Tagged<UncompiledDataWithoutPreparseData>,
                    TaggedHeapObject,
                    UncompiledDataWithoutPreparseData,
                >(this);
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(os, c"<UncompiledDataWithoutPreparseData (".as_ptr()),
                                UncompiledData::start_position(data.arrow() as *const UncompiledData),
                            ),
                            c", ".as_ptr(),
                        ),
                        UncompiledData::end_position(data.arrow() as *const UncompiledData),
                    ),
                    c")]>".as_ptr(),
                );
            }
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
                let data = trusted_cast_ptr::<
                    Self,
                    Tagged<UncompiledDataWithPreparseData>,
                    TaggedHeapObject,
                    UncompiledDataWithPreparseData,
                >(this);
                print_str(
                    print_brief(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    basic_ostream::shl_i32(
                                        print_str(os, c"<UncompiledDataWithPreparseData (".as_ptr()),
                                        UncompiledData::start_position(data.arrow() as *const UncompiledData),
                                    ),
                                    c", ".as_ptr(),
                                ),
                                UncompiledData::end_position(data.arrow() as *const UncompiledData),
                            ),
                            c") preparsed=".as_ptr(),
                        ),
                        &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                            UncompiledDataWithPreparseData::preparse_data(data.arrow()).base.base,
                        ),
                    ),
                    c">".as_ptr(),
                );
            }
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => {
                print_str(os, c"<UninitializedHeapNumber>".as_ptr());
            }
            instance_types::SHARED_FUNCTION_INFO_TYPE => {
                let shared =
                    cast_ptr::<Self, SharedFunctionInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug());
                rt::scoped!(UniquePtrI8Array, debug_name = SharedFunctionInfo::debug_name_c_str(shared.arrow()));
                if *debug_name.index(0) != 0 {
                    print_str(
                        print_str(print_str(os, c"<SharedFunctionInfo ".as_ptr()), debug_name.get()),
                        c">".as_ptr(),
                    );
                } else {
                    print_str(os, c"<SharedFunctionInfo>".as_ptr());
                }
            }
            instance_types::JS_MESSAGE_OBJECT_TYPE => {
                print_str(os, c"<JSMessageObject>".as_ptr());
            }
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
                print_str(os, c"<PromiseFulfillReactionJobTask".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, PromiseFulfillReactionJobTask, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
                print_str(os, c"<PromiseRejectReactionJobTask".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, PromiseRejectReactionJobTask, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::ASYNC_RESUME_TASK_TYPE => {
                print_str(os, c"<AsyncResumeTask".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, AsyncResumeTask, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::CALLABLE_TASK_TYPE => {
                print_str(os, c"<CallableTask".as_ptr());
                CallableTask::brief_print_details(
                    cast_ptr::<Self, CallableTask, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow(),
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::CALLBACK_TASK_TYPE => {
                print_str(os, c"<CallbackTask".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, CallbackTask, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
                print_str(os, c"<PromiseResolveThenableJobTask".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, PromiseResolveThenableJobTask, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::ACCESS_CHECK_INFO_TYPE => {
                print_str(os, c"<AccessCheckInfo".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, AccessCheckInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::ACCESSOR_PAIR_TYPE => {
                print_str(os, c"<AccessorPair".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, AccessorPair, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => {
                print_str(os, c"<AliasedArgumentsEntry".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, AliasedArgumentsEntry, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
                print_str(os, c"<ArrayBoilerplateDescription".as_ptr());
                ArrayBoilerplateDescription::brief_print_details(
                    cast_ptr::<Self, ArrayBoilerplateDescription, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow(),
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE => {
                print_str(os, c"<AsyncGeneratorRequest".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, AsyncGeneratorRequest, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::BREAK_POINT_TYPE => {
                print_str(os, c"<BreakPoint".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, BreakPoint, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::BREAK_POINT_INFO_TYPE => {
                print_str(os, c"<BreakPointInfo".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, BreakPointInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::BYTECODE_WRAPPER_TYPE => {
                print_str(os, c"<BytecodeWrapper".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, BytecodeWrapper, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::CALL_SITE_INFO_TYPE => {
                print_str(os, c"<CallSiteInfo".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, CallSiteInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::CLASS_BOILERPLATE_TYPE => {
                print_str(os, c"<ClassBoilerplate".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, ClassBoilerplate, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::CLASS_POSITIONS_TYPE => {
                print_str(os, c"<ClassPositions".as_ptr());
                ClassPositions::brief_print_details(
                    cast_ptr::<Self, ClassPositions, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow(),
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::CODE_WRAPPER_TYPE => {
                print_str(os, c"<CodeWrapper".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, CodeWrapper, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => {
                print_str(os, c"<DebugScriptScopeInfo".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, DebugScriptScopeInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::ENUM_CACHE_TYPE => {
                print_str(os, c"<EnumCache".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, EnumCache, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::ERROR_STACK_DATA_TYPE => {
                print_str(os, c"<ErrorStackData".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, ErrorStackData, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => {
                print_str(os, c"<ForInEnumeratorHolder".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, ForInEnumeratorHolder, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => {
                print_str(os, c"<FunctionTemplateRareData".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, FunctionTemplateRareData, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::MODULE_REQUEST_TYPE => {
                print_str(os, c"<ModuleRequest".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, ModuleRequest, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::PROMISE_CAPABILITY_TYPE => {
                print_str(os, c"<PromiseCapability".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, PromiseCapability, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::PROMISE_REACTION_TYPE => {
                print_str(os, c"<PromiseReaction".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, PromiseReaction, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => {
                print_str(os, c"<PropertyDescriptorObject".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, PropertyDescriptorObject, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::PROTOTYPE_INFO_TYPE => {
                print_str(os, c"<PrototypeInfo".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, PrototypeInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
                print_str(os, c"<PrototypeSharedClosureInfo".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, PrototypeSharedClosureInfo, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
                print_str(os, c"<RegExpBoilerplateDescription".as_ptr());
                RegExpBoilerplateDescription::brief_print_details(
                    cast_ptr::<Self, RegExpBoilerplateDescription, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow(),
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::REG_EXP_DATA_WRAPPER_TYPE => {
                print_str(os, c"<RegExpDataWrapper".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, RegExpDataWrapper, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::SCRIPT_TYPE => {
                print_str(os, c"<Script".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, Script, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::SCRIPT_OR_MODULE_TYPE => {
                print_str(os, c"<ScriptOrModule".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, ScriptOrModule, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
                print_str(os, c"<SourceTextModuleInfoEntry".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, SourceTextModuleInfoEntry, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::STACK_FRAME_INFO_TYPE => {
                print_str(os, c"<StackFrameInfo".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, StackFrameInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::STACK_TRACE_INFO_TYPE => {
                print_str(os, c"<StackTraceInfo".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, StackTraceInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => {
                print_str(os, c"<TemplateObjectDescription".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, TemplateObjectDescription, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::TUPLE2_TYPE => {
                print_str(os, c"<Tuple2".as_ptr());
                Tuple2::brief_print_details(
                    cast_ptr::<Self, Tuple2, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow(),
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::WASM_EXCEPTION_TAG_TYPE => {
                print_str(os, c"<WasmExceptionTag".as_ptr());
                Struct::brief_print_details(
                    cast_ptr::<Self, WasmExceptionTag, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut Struct,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::ALLOCATION_SITE_TYPE => {
                print_str(os, c"<AllocationSite>".as_ptr());
            }
            instance_types::SCOPE_INFO_TYPE => {
                let scope = cast_ptr::<Self, ScopeInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug());
                print_str(os, c"<ScopeInfo".as_ptr());
                if !ScopeInfo::is_empty(scope.arrow()) {
                    print_scope_type(print_str(os, c" ".as_ptr()), ScopeInfo::scope_type(scope.arrow()));
                }
                print_str(os, c">".as_ptr());
            }
            instance_types::CODE_TYPE => {
                let code = trusted_cast_ptr::<Self, Tagged<Code>, TaggedHeapObject, Code>(this);
                print_str(print_str(os, c"<Code ".as_ptr()), code_kind_to_string(Code::kind(code.arrow())));
                if Code::is_builtin(code.arrow()) {
                    print_str(print_str(os, c" ".as_ptr()), Builtins::name(Code::builtin_id(code.arrow())));
                }
                print_str(os, c">".as_ptr());
            }
            instance_types::HOLE_TYPE => 'switch: {
                if is_the_hole(this) {
                    print_str(os, c"<the_hole_value>".as_ptr());
                    break 'switch;
                }
                if is_property_cell_hole(this) {
                    print_str(os, c"<property_cell_hole_value>".as_ptr());
                    break 'switch;
                }
                if is_hash_table_hole(this) {
                    print_str(os, c"<hash_table_hole_value>".as_ptr());
                    break 'switch;
                }
                if is_promise_hole(this) {
                    print_str(os, c"<promise_hole_value>".as_ptr());
                    break 'switch;
                }
                if is_tdz_hole(this) {
                    print_str(os, c"<tdz_hole_value>".as_ptr());
                    break 'switch;
                }
                if is_exception_hole(this) {
                    print_str(os, c"<exception>".as_ptr());
                    break 'switch;
                }
                if is_termination_exception(this) {
                    print_str(os, c"<termination_exception>".as_ptr());
                    break 'switch;
                }
                if is_uninitialized_hole(this) {
                    print_str(os, c"<uninitialized_value>".as_ptr());
                    break 'switch;
                }
                if is_arguments_marker(this) {
                    print_str(os, c"<arguments_marker>".as_ptr());
                    break 'switch;
                }
                if is_optimized_out(this) {
                    print_str(os, c"<optimized_out>".as_ptr());
                    break 'switch;
                }
                if is_stale_register(this) {
                    print_str(os, c"<stale_register>".as_ptr());
                    break 'switch;
                }
                if is_self_reference_marker(this) {
                    print_str(os, c"<self_reference_marker>".as_ptr());
                    break 'switch;
                }
                if is_basic_block_counters_marker(this) {
                    print_str(os, c"<basic_block_counters_marker>".as_ptr());
                    break 'switch;
                }
                unreachable!();
            }
            instance_types::INSTRUCTION_STREAM_TYPE => {
                let istream =
                    trusted_cast_ptr::<Self, Tagged<InstructionStream>, TaggedHeapObject, InstructionStream>(this);
                let code = InstructionStream::code(istream.arrow(), ACQUIRE_LOAD);
                print_str(
                    print_str(os, c"<InstructionStream ".as_ptr()),
                    code_kind_to_string(Code::kind(code.arrow())),
                );
                if Code::is_builtin(code.arrow()) {
                    print_str(print_str(os, c" ".as_ptr()), Builtins::name(Code::builtin_id(code.arrow())));
                }
                print_str(os, c">".as_ptr());
            }
            instance_types::ODDBALL_TYPE => {
                if is_heap_object::<Undefined, CastTraitsUndefined>(this) {
                    print_str(os, c"<undefined>".as_ptr());
                } else if is_heap_object::<Null, CastTraitsNull>(this) {
                    print_str(os, c"<null>".as_ptr());
                } else if is_heap_object::<True, CastTraitsTrue>(this) {
                    print_str(os, c"<true>".as_ptr());
                } else if is_heap_object::<False, CastTraitsFalse>(this) {
                    print_str(os, c"<false>".as_ptr());
                } else {
                    print_str(os, c"<Odd Oddball: ".as_ptr());
                    print_str(
                        os,
                        rt::scoped(String::to_c_string(
                            Oddball::to_string(
                                cast_ptr::<Self, Oddball, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                                    .arrow(),
                            )
                            .arrow(),
                            std::ptr::null_mut::<usize>(),
                        ))
                        .0
                        .get(),
                    );
                    print_str(os, c">".as_ptr());
                }
            }
            instance_types::SYMBOL_TYPE => {
                let symbol = cast_ptr::<Self, Symbol, TaggedHeapObject>(this, SourceLocation::current_if_debug());
                Symbol::symbol_short_print(symbol.arrow(), os);
            }
            instance_types::HEAP_NUMBER_TYPE => {
                print_str(os, c"<HeapNumber ".as_ptr());
                HeapNumber::heap_number_short_print(
                    cast_ptr::<Self, HeapNumber, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow(),
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::BIGINT_TYPE => {
                print_str(os, c"<BigInt ".as_ptr());
                BigIntBase::bigint_base_short_print(
                    cast_ptr::<Self, BigInt, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut BigIntBase,
                    os,
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::JS_PROXY_TYPE => {
                print_str(os, c"<JSProxy>".as_ptr());
            }
            instance_types::FOREIGN_TYPE => {
                print_str(os, c"<Foreign>".as_ptr());
            }
            instance_types::CELL_TYPE => {
                print_str(os, c"<Cell value= ".as_ptr());
                rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
                let mut accumulator =
                    StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
                short_print_string_stream::<{ HeapObjectReferenceType::WEAK as i32 }>(
                    Cell::maybe_value(
                        cast_ptr::<Self, Cell, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow(),
                    )
                    .base,
                    &raw mut accumulator,
                );
                print_str(os, rt::scoped(StringStream::to_c_string(&raw const accumulator)).0.get());
                print_i8(os, b'>' as i8);
            }
            instance_types::PROPERTY_CELL_TYPE => {
                let cell = cast_ptr::<Self, PropertyCell, TaggedHeapObject>(this, SourceLocation::current_if_debug());
                print_str(os, c"<PropertyCell name=".as_ptr());
                short_print_ostream::<{ HeapObjectReferenceType::STRONG as i32 }>(
                    PropertyCell::name(cell.arrow()).base.base,
                    os,
                );
                print_str(os, c" value=".as_ptr());
                rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
                let mut accumulator =
                    StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
                objects::short_print_string_stream(
                    PropertyCell::value_with_tag(cell.arrow(), ACQUIRE_LOAD),
                    &raw mut accumulator,
                );
                print_str(os, rt::scoped(StringStream::to_c_string(&raw const accumulator)).0.get());
                print_i8(os, b'>' as i8);
            }
            instance_types::ACCESSOR_INFO_TYPE => {
                let info = cast_ptr::<Self, AccessorInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug());
                print_str(os, c"<AccessorInfo ".as_ptr());
                print_brief(
                    print_str(os, c"name= ".as_ptr()),
                    &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                        AccessorInfo::name(info.arrow()).base.base,
                    ),
                );
                print_brief(
                    print_str(os, c", data= ".as_ptr()),
                    &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(AccessorInfo::data(info.arrow()).base),
                );
                print_str(os, c">".as_ptr());
            }
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE => {
                let info =
                    cast_ptr::<Self, FunctionTemplateInfo, TaggedHeapObject>(this, SourceLocation::current_if_debug());
                print_str(os, c"<FunctionTemplateInfo ".as_ptr());
                let mut isolate = std::ptr::null_mut::<Isolate>();
                if get_isolate_from_heap_object(TaggedHeapObject::from_heap_object(this), &raw mut isolate) {
                    basic_ostream::shl_void(
                        print_str(os, c"callback= ".as_ptr()),
                        FunctionTemplateInfo::callback(info.arrow(), IsolateForSandbox::new::<Isolate>(isolate))
                            as *mut rt::c_void,
                    );
                } else {
                    print_str(print_str(os, c"callback= ".as_ptr()), UNAVAILABLE_STRING.p() as *const i8);
                }
                print_brief(
                    print_str(os, c", data= ".as_ptr()),
                    &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                        FunctionTemplateInfo::callback_data(info.arrow(), ACQUIRE_LOAD).base,
                    ),
                );
                print_str(os, c", has_side_effects= ".as_ptr());
                if FunctionTemplateInfo::has_side_effects(info.arrow()) {
                    print_str(os, c"true>".as_ptr());
                } else {
                    print_str(os, c"false>".as_ptr());
                }
            }
            instance_types::WASM_CUSTOM_MAP_TYPE => {
                print_str(
                    basic_ostream::shl_u32(
                        print_str(os, c"<WasmCustomMap [canonical type ".as_ptr()),
                        WasmTypeInfo::type_index(
                            Map::wasm_type_info(
                                cast_ptr::<Self, WasmCustomMap, TaggedHeapObject>(
                                    this,
                                    SourceLocation::current_if_debug(),
                                )
                                .arrow() as *const Map,
                            )
                            .arrow(),
                        )
                        .base
                        .index,
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::WASM_DISPATCH_TABLE_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<WasmDispatchTable[".as_ptr()),
                        WasmDispatchTable::length(
                            trusted_cast_ptr::<Self, Tagged<WasmDispatchTable>, TaggedHeapObject, WasmDispatchTable>(
                                this,
                            )
                            .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c"<WasmDispatchTableForImports[".as_ptr()),
                        WasmDispatchTableForImports::length(
                            trusted_cast_ptr::<
                                Self,
                                Tagged<WasmDispatchTableForImports>,
                                TaggedHeapObject,
                                WasmDispatchTableForImports,
                            >(this)
                            .arrow(),
                        ),
                    ),
                    c"]>".as_ptr(),
                );
            }
            _ => {
                print_str(
                    print_instance_type(
                        print_str(os, c"<Other heap object (".as_ptr()),
                        Map::instance_type(Self::map(this).arrow()),
                    ),
                    c")>".as_ptr(),
                );
            }
        }
    }
}

/// short_print of various object types (e.g. JSPrimitiveWrapper, Tuple2, Cell,
/// PropertyCell, ContextCell, etc.) recursively calls short_print on nested
/// tagged fields. With in-sandbox memory corruption, an attacker can construct
/// arbitrarily deep chains or cycles of such objects to exhaust the native
/// stack during diagnostic printing. Limit the recursion depth to prevent
/// stack overflows.
rt::thread_local! { pub static RECURSION_DEPTH: i32; }

impl HeapNumber {
    pub unsafe fn heap_number_short_print(this: *mut Self, os: *mut basic_ostream) {
        print_double(os, Self::value(this));
    }
}

impl Name {
    /// TODO(cbruni): remove once the new maptracer is in place.
    pub unsafe fn name_short_print(this: *mut Self) {
        if is_heap_object::<String, CastTraitsString>(&raw const (*this).base.base) {
            print_f(
                c"%s".as_ptr(),
                rt::va!(
                    rt::scoped(String::to_c_string(
                        cast_ptr::<Self, String, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                        std::ptr::null_mut::<usize>()
                    ))
                    .0
                    .get()
                ),
            );
        } else {
            let s = cast_ptr::<Self, Symbol, Tagged<Self>>(this, SourceLocation::current_if_debug());
            if is_undefined(Symbol::description(s.arrow()).base) {
                print_f(c"#<%s>".as_ptr(), rt::va!(Symbol::private_symbol_to_name(s.arrow())));
            } else {
                print_f(
                    c"<%s>".as_ptr(),
                    rt::va!(
                        rt::scoped(String::to_c_string(
                            cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(
                                Symbol::description(s.arrow())
                            )
                            .arrow(),
                            std::ptr::null_mut::<usize>()
                        ))
                        .0
                        .get()
                    ),
                );
            }
        }
    }

    /// TODO(cbruni): remove once the new maptracer is in place.
    pub unsafe fn name_short_print_with_str(this: *mut Self, str_: span<i8>) -> i32 {
        if is_heap_object::<String, CastTraitsString>(&raw const (*this).base.base) {
            sn_print_f(
                str_,
                c"%s".as_ptr(),
                rt::va!(
                    rt::scoped(String::to_c_string(
                        cast_ptr::<Self, String, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                        std::ptr::null_mut::<usize>()
                    ))
                    .0
                    .get()
                ),
            )
        } else {
            let s = cast_ptr::<Self, Symbol, Tagged<Self>>(this, SourceLocation::current_if_debug());
            if is_undefined(Symbol::description(s.arrow()).base) {
                sn_print_f(str_, c"#<%s>".as_ptr(), rt::va!(Symbol::private_symbol_to_name(s.arrow())))
            } else {
                sn_print_f(
                    str_,
                    c"<%s>".as_ptr(),
                    rt::va!(
                        rt::scoped(String::to_c_string(
                            cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(
                                Symbol::description(s.arrow())
                            )
                            .arrow(),
                            std::ptr::null_mut::<usize>()
                        ))
                        .0
                        .get()
                    ),
                )
            }
        }
    }
}

impl Symbol {
    pub unsafe fn symbol_short_print(this: *mut Self, os: *mut basic_ostream) {
        print_str(os, c"<Symbol:".as_ptr());
        if !is_undefined(Self::description(this).base) {
            print_str(os, c" ".as_ptr());
            let description_as_string =
                cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Self::description(this));
            String::print_uc16(
                description_as_string.arrow(),
                os,
                0,
                String::length(description_as_string.arrow()) as i32,
            );
        } else {
            print_str(print_str(print_str(os, c" (".as_ptr()), Self::private_symbol_to_name(this)), c")".as_ptr());
        }
        print_str(os, c">".as_ptr());
    }
}

impl Map {
    pub unsafe fn print_map_details(this: *mut Self, os: *mut basic_ostream) {
        Self::map_print(this, os);
        DescriptorArray::print_descriptors(Self::instance_descriptors(this).arrow(), os);
    }

    /// Dispatched behavior.
    pub unsafe fn map_print(this: *mut Self, os: *mut basic_ostream) {
        let is_meta_map = is_meta_map_heap_object_ptr(this as *const HeapObject);
        let is_extended_map = is_heap_object::<ExtendedMap, CastTraitsExtendedMap>(this as *const HeapObject);
        let is_wasm_map = is_any_wasm_object_map(<Tagged<Self>>::from_ptr(this));
        let is_custom_map =
            is_wasm_custom_map_heap_object(TaggedHeapObject::from_heap_object(this as *const HeapObject));
        basic_ostream::shl_void(
            print_str(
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
        print_instance_type(print_str(os, c"\n - type: ".as_ptr()), Self::instance_type(this));
        if is_meta_map {
            // This is one of the meta maps, print only relevant fields.
            print_brief(
                print_str(os, c"\n - native_context: ".as_ptr()),
                &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::native_context_or_null(this).base),
            );
            basic_ostream::shl_i32(print_str(os, c"\n - meta map size: ".as_ptr()), Self::allocated_size(this));
            print_str(os, c"\n".as_ptr());
            return;
        }
        print_str(os, c"\n - instance size: ".as_ptr());
        if Self::instance_size(this) == VARIABLE_SIZE_SENTINEL {
            print_str(os, c"variable".as_ptr());
        } else {
            basic_ostream::shl_i32(os, Self::instance_size(this));
        }
        if is_js_object_map(<Tagged<Self>>::from_ptr(this)) {
            basic_ostream::shl_i32(
                print_str(os, c"\n - inobject properties: ".as_ptr()),
                Self::get_in_object_properties(this),
            );
            basic_ostream::shl_i32(
                print_str(os, c"\n - unused property fields: ".as_ptr()),
                Self::unused_property_fields(this),
            );
        }
        print_str(print_str(os, c"\n - elements kind: ".as_ptr()), elements_kind_to_string(Self::elements_kind(this)));
        print_str(os, c"\n - enum length: ".as_ptr());
        if Self::enum_length(this) == INVALID_ENUM_CACHE_SENTINEL {
            print_str(os, c"invalid".as_ptr());
        } else {
            basic_ostream::shl_i32(os, Self::enum_length(this));
        }
        if Self::is_deprecated(this) {
            print_str(os, c"\n - deprecated_map".as_ptr());
        }
        if Self::is_stable(this) {
            print_str(os, c"\n - stable_map".as_ptr());
        }
        if Self::is_migration_target(this) {
            print_str(os, c"\n - migration_target".as_ptr());
        }
        if Self::is_dictionary_map(this) {
            print_str(os, c"\n - dictionary_map".as_ptr());
        }
        if Self::has_named_interceptor(this) {
            print_str(os, c"\n - named_interceptor".as_ptr());
        }
        if Self::has_indexed_interceptor(this) {
            print_str(os, c"\n - indexed_interceptor".as_ptr());
        }
        if Self::may_have_interesting_properties(this) {
            print_str(os, c"\n - may_have_interesting_properties".as_ptr());
        }
        if Self::is_undetectable(this) {
            print_str(os, c"\n - undetectable".as_ptr());
        }
        if Self::is_callable(this) {
            print_str(os, c"\n - callable".as_ptr());
        }
        if Self::is_constructor(this) {
            print_str(os, c"\n - constructor".as_ptr());
        }
        if Self::is_access_check_needed(this) {
            print_str(os, c"\n - access_check_needed".as_ptr());
        }
        if !Self::is_extensible(this) {
            print_str(os, c"\n - non-extensible".as_ptr());
        }
        if is_context_map(<Tagged<Self>>::from_ptr(this)) {
            print_brief(
                print_str(os, c"\n - native context: ".as_ptr()),
                &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::native_context(this).base.base),
            );
        } else if Self::is_prototype_map(this) {
            print_str(os, c"\n - prototype_map".as_ptr());
            print_brief(
                print_str(os, c"\n - prototype info: ".as_ptr()),
                &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::prototype_info(this).base.base),
            );
        } else if is_wasm_map {
            print_brief(
                print_str(os, c"\n - wasm_type_info: ".as_ptr()),
                &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::wasm_type_info(this).base.base),
            );
            let proto_info = Self::prototype_info(this).base;
            if !HeapObject::is_smi_object(proto_info) {
                print_brief(
                    print_str(os, c"\n - prototype info: ".as_ptr()),
                    &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(proto_info.base),
                );
            }
        } else {
            print_brief(
                print_str(os, c"\n - back pointer: ".as_ptr()),
                &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::get_back_pointer(this).base),
            );
        }
        print_brief(
            print_str(os, c"\n - prototype_validity_cell: ".as_ptr()),
            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                Self::prototype_validity_cell(this, RELAXED_LOAD).base.base,
            ),
        );
        if !is_wasm_map {
            print_brief(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            print_str(
                                print_str(os, c"\n - instance descriptors ".as_ptr()),
                                if Self::owns_descriptors(this) { c"(own) ".as_ptr() } else { rt::EMPTY.as_ptr() },
                            ),
                            c"#".as_ptr(),
                        ),
                        Self::number_of_own_descriptors(this),
                    ),
                    c": ".as_ptr(),
                ),
                &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::instance_descriptors(this).base.base),
            );
        }
        // Read-only maps can't have transitions, which is fortunate because we need
        // the isolate to iterate over the transitions.
        if !HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(this as *const HeapObject)) {
            let isolate: *mut Isolate = if HeapLayout::in_writable_shared_space(TaggedHeapObject::from_heap_object(
                this as *const HeapObject,
            )) {
                Isolate::shared_space_isolate(Isolate::Current())
            } else {
                Isolate::Current()
            };
            let mut transitions = TransitionsAccessor::new(isolate, <Tagged<Self>>::from_ptr(this), false);
            let nof_transitions = TransitionsAccessor::number_of_transitions(&raw mut transitions);
            if nof_transitions > 0
                || TransitionsAccessor::has_prototype_transitions(&raw mut transitions)
                || TransitionsAccessor::has_side_step_transitions(&raw mut transitions)
            {
                print_str(
                    basic_ostream::shl_i32(print_str(os, c"\n - transitions #".as_ptr()), nof_transitions),
                    c": ".as_ptr(),
                );
                let mut heap_object = TaggedHeapObject::new();
                let mut smi = TaggedSmi::new();
                if Self::raw_transitions(this).base.to_smi_with_value(&raw mut smi) {
                    print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(smi.base));
                } else if Self::raw_transitions(this).base.get_heap_object_with_result(&raw mut heap_object) {
                    print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(heap_object.base));
                }
            }
        }
        print_brief(
            print_str(os, c"\n - prototype: ".as_ptr()),
            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::prototype(this).base.base),
        );
        if !is_context_map(<Tagged<Self>>::from_ptr(this)) {
            print_brief(
                print_str(os, c"\n - constructor: ".as_ptr()),
                &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::get_constructor(this).base),
            );
        }
        print_brief(
            print_str(os, c"\n - dependent code: ".as_ptr()),
            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::dependent_code(this).base.base),
        );
        basic_ostream::shl_i32(
            print_str(os, c"\n - construction counter: ".as_ptr()),
            Self::construction_counter(this),
        );
        if is_extended_map {
            let map_ex = unchecked_cast_ptr::<Self, ExtendedMap, Tagged<Self>>(this);
            print_str(os, c"\n -------".as_ptr());
            print_extended_map_kind(
                print_str(os, c"\n - extended map kind: ".as_ptr()),
                ExtendedMap::map_kind(map_ex.arrow()),
            );
            basic_ostream::shl_i32(
                print_str(os, c"\n - extended map size: ".as_ptr()),
                ExtendedMap::map_size(map_ex.arrow()),
            );
            match ExtendedMap::map_kind(map_ex.arrow()) {
                ExtendedMapKind::JSInterceptorMap => {
                    let js_interceptor_map = unchecked_cast_2::<ExtendedMap, Tagged<JSInterceptorMap>>(map_ex);
                    if JSInterceptorMap::supports_fast_iterable_to_list(js_interceptor_map.arrow()) {
                        print_str(os, c"\n - supports_fast_iterable_to_list".as_ptr());
                    }
                    print_brief(
                        print_str(os, c"\n - named_interceptor: ".as_ptr()),
                        &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                            JSInterceptorMap::named_interceptor(js_interceptor_map.arrow()).base.base,
                        ),
                    );
                    print_brief(
                        print_str(os, c"\n - indexed_interceptor: ".as_ptr()),
                        &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                            JSInterceptorMap::indexed_interceptor(js_interceptor_map.arrow()).base.base,
                        ),
                    );
                    print_brief(
                        print_str(os, c"\n - fast_case_validity_cell: ".as_ptr()),
                        &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                            JSInterceptorMap::fast_case_validity_cell(js_interceptor_map.arrow()).base.base,
                        ),
                    );
                }
            }
        }
        print_str(os, c"\n".as_ptr());
    }
}

impl DescriptorArray {
    /// Print all the descriptors.
    pub unsafe fn print_descriptors(this: *mut Self, os: *mut basic_ostream) {
        let mut range = InternalIndexRange::new(Self::number_of_descriptors(this) as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let key = Self::get_key(this, i);
            print_str(basic_ostream::shl_i32(print_str(os, c"\n  [".as_ptr()), i.as_int()), c"]: ".as_ptr());
            short_print_ostream::<{ HeapObjectReferenceType::STRONG as i32 }>(key.base.base, os);
            print_str(os, c" ".as_ptr());
            Self::print_descriptor_details(this, os, i, PropertyDetails::PRINT_FULL);
            InternalIndex::inc(&raw mut begin);
        }
        print_str(os, c"\n".as_ptr());
    }

    pub unsafe fn print_descriptor_details(
        this: *mut Self,
        os: *mut basic_ostream,
        descriptor: InternalIndex,
        mode: PropertyDetailsPrintMode,
    ) {
        let mut details = Self::get_details(this, descriptor);
        PropertyDetails::print_as_fast_to(&raw mut details, os, mode);
        print_str(os, c" @ ".as_ptr());
        match details.location() {
            PropertyLocation::Field => {
                let field_type = Self::get_field_type(this, descriptor);
                FieldType::print_to(field_type, os);
            }
            PropertyLocation::Descriptor => {
                let value = Self::get_strong_value(this, descriptor);
                print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(value.base));
                if is_accessor_pair(value) {
                    let pair = cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(value);
                    print_str(
                        print_brief(
                            print_str(
                                print_brief(
                                    print_str(os, c"(get: ".as_ptr()),
                                    &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                        AccessorPair::getter(pair.arrow()).base,
                                    ),
                                ),
                                c", set: ".as_ptr(),
                            ),
                            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                AccessorPair::setter(pair.arrow()).base,
                            ),
                        ),
                        c")".as_ptr(),
                    );
                }
            }
        }
    }
}

#[inline]
pub unsafe fn get_object_from_raw(object: *mut rt::c_void) -> TaggedObject {
    let mut object_ptr = object as usize;
    if round_down_4294967296(object_ptr) == NULL_ADDRESS {
        // Try to decompress pointer.
        let isolate = Isolate::try_get_current();
        if !isolate.is_null() {
            object_ptr = V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(object_ptr as u32);
        } else {
            object_ptr = V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(object_ptr as u32);
        }
    }
    TaggedObject::with_o(object_ptr)
}

///
/// The following functions are used by our gdb macros.
///
pub unsafe fn _v8_internal_get_object(object: *mut rt::c_void) -> TaggedObject { get_object_from_raw(object) }

pub unsafe fn _as_abstract_code_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut AbstractCode {
    _as_abstract_code((*obj).base.ptr())
}

pub unsafe fn _as_abstract_code(ptr: usize) -> *mut *mut AbstractCode {
    let tagged = unchecked_cast::<Tagged<AbstractCode>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_ABSTRACT_CODE_RESULT_GUARD.begin() {
        *AS_ABSTRACT_CODE_RESULT.p() = tagged.arrow();
        AS_ABSTRACT_CODE_RESULT_GUARD.end();
    }
    *AS_ABSTRACT_CODE_RESULT.p() = tagged.arrow();
    AS_ABSTRACT_CODE_RESULT.p()
}

pub unsafe fn _as_accessor_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut AccessorInfo {
    _as_accessor_info((*obj).base.ptr())
}

pub unsafe fn _as_accessor_info(ptr: usize) -> *mut *mut AccessorInfo {
    let tagged = unchecked_cast::<Tagged<AccessorInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_ACCESSOR_INFO_RESULT_GUARD.begin() {
        *AS_ACCESSOR_INFO_RESULT.p() = tagged.arrow();
        AS_ACCESSOR_INFO_RESULT_GUARD.end();
    }
    *AS_ACCESSOR_INFO_RESULT.p() = tagged.arrow();
    AS_ACCESSOR_INFO_RESULT.p()
}

pub unsafe fn _as_allocation_site_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut AllocationSite {
    _as_allocation_site((*obj).base.ptr())
}

pub unsafe fn _as_allocation_site(ptr: usize) -> *mut *mut AllocationSite {
    let tagged = unchecked_cast::<Tagged<AllocationSite>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_ALLOCATION_SITE_RESULT_GUARD.begin() {
        *AS_ALLOCATION_SITE_RESULT.p() = tagged.arrow();
        AS_ALLOCATION_SITE_RESULT_GUARD.end();
    }
    *AS_ALLOCATION_SITE_RESULT.p() = tagged.arrow();
    AS_ALLOCATION_SITE_RESULT.p()
}

pub unsafe fn _as_array_list_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ArrayList {
    _as_array_list((*obj).base.ptr())
}

pub unsafe fn _as_array_list(ptr: usize) -> *mut *mut ArrayList {
    let tagged = unchecked_cast::<Tagged<ArrayList>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_ARRAY_LIST_RESULT_GUARD.begin() {
        *AS_ARRAY_LIST_RESULT.p() = tagged.arrow();
        AS_ARRAY_LIST_RESULT_GUARD.end();
    }
    *AS_ARRAY_LIST_RESULT.p() = tagged.arrow();
    AS_ARRAY_LIST_RESULT.p()
}

pub unsafe fn _as_bigint_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut BigInt { _as_bigint((*obj).base.ptr()) }

pub unsafe fn _as_bigint(ptr: usize) -> *mut *mut BigInt {
    let tagged = unchecked_cast::<Tagged<BigInt>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_BIGINT_RESULT_GUARD.begin() {
        *AS_BIGINT_RESULT.p() = tagged.arrow();
        AS_BIGINT_RESULT_GUARD.end();
    }
    *AS_BIGINT_RESULT.p() = tagged.arrow();
    AS_BIGINT_RESULT.p()
}

pub unsafe fn _as_bigint_base_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut BigIntBase {
    _as_bigint_base((*obj).base.ptr())
}

pub unsafe fn _as_bigint_base(ptr: usize) -> *mut *mut BigIntBase {
    let tagged = unchecked_cast::<Tagged<BigIntBase>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_BIGINT_BASE_RESULT_GUARD.begin() {
        *AS_BIGINT_BASE_RESULT.p() = tagged.arrow();
        AS_BIGINT_BASE_RESULT_GUARD.end();
    }
    *AS_BIGINT_BASE_RESULT.p() = tagged.arrow();
    AS_BIGINT_BASE_RESULT.p()
}

pub unsafe fn _as_boolean_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Boolean {
    _as_boolean((*obj).base.ptr())
}

pub unsafe fn _as_boolean(ptr: usize) -> *mut *mut Boolean {
    let tagged = unchecked_cast::<Tagged<Boolean>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_BOOLEAN_RESULT_GUARD.begin() {
        *AS_BOOLEAN_RESULT.p() = tagged.arrow();
        AS_BOOLEAN_RESULT_GUARD.end();
    }
    *AS_BOOLEAN_RESULT.p() = tagged.arrow();
    AS_BOOLEAN_RESULT.p()
}

pub unsafe fn _as_byte_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ByteArray {
    _as_byte_array((*obj).base.ptr())
}

pub unsafe fn _as_byte_array(ptr: usize) -> *mut *mut ByteArray {
    let tagged = unchecked_cast::<Tagged<ByteArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_BYTE_ARRAY_RESULT_GUARD.begin() {
        *AS_BYTE_ARRAY_RESULT.p() = tagged.arrow();
        AS_BYTE_ARRAY_RESULT_GUARD.end();
    }
    *AS_BYTE_ARRAY_RESULT.p() = tagged.arrow();
    AS_BYTE_ARRAY_RESULT.p()
}

pub unsafe fn _as_cell_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Cell { _as_cell((*obj).base.ptr()) }

pub unsafe fn _as_cell(ptr: usize) -> *mut *mut Cell {
    let tagged = unchecked_cast::<Tagged<Cell>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_CELL_RESULT_GUARD.begin() {
        *AS_CELL_RESULT.p() = tagged.arrow();
        AS_CELL_RESULT_GUARD.end();
    }
    *AS_CELL_RESULT.p() = tagged.arrow();
    AS_CELL_RESULT.p()
}

pub unsafe fn _as_closure_feedback_cell_array_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut ClosureFeedbackCellArray {
    _as_closure_feedback_cell_array((*obj).base.ptr())
}

pub unsafe fn _as_closure_feedback_cell_array(ptr: usize) -> *mut *mut ClosureFeedbackCellArray {
    let tagged = unchecked_cast::<Tagged<ClosureFeedbackCellArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT_GUARD.begin() {
        *AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT.p() = tagged.arrow();
        AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT_GUARD.end();
    }
    *AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT.p() = tagged.arrow();
    AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT.p()
}

pub unsafe fn _as_compilation_cache_table_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut CompilationCacheTable {
    _as_compilation_cache_table((*obj).base.ptr())
}

pub unsafe fn _as_compilation_cache_table(ptr: usize) -> *mut *mut CompilationCacheTable {
    let tagged = unchecked_cast::<Tagged<CompilationCacheTable>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_COMPILATION_CACHE_TABLE_RESULT_GUARD.begin() {
        *AS_COMPILATION_CACHE_TABLE_RESULT.p() = tagged.arrow();
        AS_COMPILATION_CACHE_TABLE_RESULT_GUARD.end();
    }
    *AS_COMPILATION_CACHE_TABLE_RESULT.p() = tagged.arrow();
    AS_COMPILATION_CACHE_TABLE_RESULT.p()
}

pub unsafe fn _as_cons_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ConsString {
    _as_cons_string((*obj).base.ptr())
}

pub unsafe fn _as_cons_string(ptr: usize) -> *mut *mut ConsString {
    let tagged = unchecked_cast::<Tagged<ConsString>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_CONS_STRING_RESULT_GUARD.begin() {
        *AS_CONS_STRING_RESULT.p() = tagged.arrow();
        AS_CONS_STRING_RESULT_GUARD.end();
    }
    *AS_CONS_STRING_RESULT.p() = tagged.arrow();
    AS_CONS_STRING_RESULT.p()
}

pub unsafe fn _as_context_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Context {
    _as_context((*obj).base.ptr())
}

pub unsafe fn _as_context(ptr: usize) -> *mut *mut Context {
    let tagged = unchecked_cast::<Tagged<Context>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_CONTEXT_RESULT_GUARD.begin() {
        *AS_CONTEXT_RESULT.p() = tagged.arrow();
        AS_CONTEXT_RESULT_GUARD.end();
    }
    *AS_CONTEXT_RESULT.p() = tagged.arrow();
    AS_CONTEXT_RESULT.p()
}

pub unsafe fn _as_context_cell_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ContextCell {
    _as_context_cell((*obj).base.ptr())
}

pub unsafe fn _as_context_cell(ptr: usize) -> *mut *mut ContextCell {
    let tagged = unchecked_cast::<Tagged<ContextCell>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_CONTEXT_CELL_RESULT_GUARD.begin() {
        *AS_CONTEXT_CELL_RESULT.p() = tagged.arrow();
        AS_CONTEXT_CELL_RESULT_GUARD.end();
    }
    *AS_CONTEXT_CELL_RESULT.p() = tagged.arrow();
    AS_CONTEXT_CELL_RESULT.p()
}

pub unsafe fn _as_coverage_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut CoverageInfo {
    _as_coverage_info((*obj).base.ptr())
}

pub unsafe fn _as_coverage_info(ptr: usize) -> *mut *mut CoverageInfo {
    let tagged = unchecked_cast::<Tagged<CoverageInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_COVERAGE_INFO_RESULT_GUARD.begin() {
        *AS_COVERAGE_INFO_RESULT.p() = tagged.arrow();
        AS_COVERAGE_INFO_RESULT_GUARD.end();
    }
    *AS_COVERAGE_INFO_RESULT.p() = tagged.arrow();
    AS_COVERAGE_INFO_RESULT.p()
}

pub unsafe fn _as_cpp_gc_managed_base_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut CppGCManagedBase {
    _as_cpp_gc_managed_base((*obj).base.ptr())
}

pub unsafe fn _as_cpp_gc_managed_base(ptr: usize) -> *mut *mut CppGCManagedBase {
    let tagged = unchecked_cast::<Tagged<CppGCManagedBase>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_CPP_GC_MANAGED_BASE_RESULT_GUARD.begin() {
        *AS_CPP_GC_MANAGED_BASE_RESULT.p() = tagged.arrow();
        AS_CPP_GC_MANAGED_BASE_RESULT_GUARD.end();
    }
    *AS_CPP_GC_MANAGED_BASE_RESULT.p() = tagged.arrow();
    AS_CPP_GC_MANAGED_BASE_RESULT.p()
}

pub unsafe fn _as_cpp_heap_external_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut CppHeapExternalObject {
    _as_cpp_heap_external_object((*obj).base.ptr())
}

pub unsafe fn _as_cpp_heap_external_object(ptr: usize) -> *mut *mut CppHeapExternalObject {
    let tagged = unchecked_cast::<Tagged<CppHeapExternalObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT_GUARD.begin() {
        *AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT.p() = tagged.arrow();
        AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT.p() = tagged.arrow();
    AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_data_handler_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut DataHandler {
    _as_data_handler((*obj).base.ptr())
}

pub unsafe fn _as_data_handler(ptr: usize) -> *mut *mut DataHandler {
    let tagged = unchecked_cast::<Tagged<DataHandler>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_DATA_HANDLER_RESULT_GUARD.begin() {
        *AS_DATA_HANDLER_RESULT.p() = tagged.arrow();
        AS_DATA_HANDLER_RESULT_GUARD.end();
    }
    *AS_DATA_HANDLER_RESULT.p() = tagged.arrow();
    AS_DATA_HANDLER_RESULT.p()
}

pub unsafe fn _as_deoptimization_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut DeoptimizationData {
    _as_deoptimization_data((*obj).base.ptr())
}

pub unsafe fn _as_deoptimization_data(ptr: usize) -> *mut *mut DeoptimizationData {
    let tagged = unchecked_cast::<Tagged<DeoptimizationData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_DEOPTIMIZATION_DATA_RESULT_GUARD.begin() {
        *AS_DEOPTIMIZATION_DATA_RESULT.p() = tagged.arrow();
        AS_DEOPTIMIZATION_DATA_RESULT_GUARD.end();
    }
    *AS_DEOPTIMIZATION_DATA_RESULT.p() = tagged.arrow();
    AS_DEOPTIMIZATION_DATA_RESULT.p()
}

pub unsafe fn _as_dependent_code_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut DependentCode {
    _as_dependent_code((*obj).base.ptr())
}

pub unsafe fn _as_dependent_code(ptr: usize) -> *mut *mut DependentCode {
    let tagged = unchecked_cast::<Tagged<DependentCode>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_DEPENDENT_CODE_RESULT_GUARD.begin() {
        *AS_DEPENDENT_CODE_RESULT.p() = tagged.arrow();
        AS_DEPENDENT_CODE_RESULT_GUARD.end();
    }
    *AS_DEPENDENT_CODE_RESULT.p() = tagged.arrow();
    AS_DEPENDENT_CODE_RESULT.p()
}

pub unsafe fn _as_descriptor_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut DescriptorArray {
    _as_descriptor_array((*obj).base.ptr())
}

pub unsafe fn _as_descriptor_array(ptr: usize) -> *mut *mut DescriptorArray {
    let tagged = unchecked_cast::<Tagged<DescriptorArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_DESCRIPTOR_ARRAY_RESULT_GUARD.begin() {
        *AS_DESCRIPTOR_ARRAY_RESULT.p() = tagged.arrow();
        AS_DESCRIPTOR_ARRAY_RESULT_GUARD.end();
    }
    *AS_DESCRIPTOR_ARRAY_RESULT.p() = tagged.arrow();
    AS_DESCRIPTOR_ARRAY_RESULT.p()
}

pub unsafe fn _as_dictionary_template_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut DictionaryTemplateInfo {
    _as_dictionary_template_info((*obj).base.ptr())
}

pub unsafe fn _as_dictionary_template_info(ptr: usize) -> *mut *mut DictionaryTemplateInfo {
    let tagged = unchecked_cast::<Tagged<DictionaryTemplateInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_DICTIONARY_TEMPLATE_INFO_RESULT_GUARD.begin() {
        *AS_DICTIONARY_TEMPLATE_INFO_RESULT.p() = tagged.arrow();
        AS_DICTIONARY_TEMPLATE_INFO_RESULT_GUARD.end();
    }
    *AS_DICTIONARY_TEMPLATE_INFO_RESULT.p() = tagged.arrow();
    AS_DICTIONARY_TEMPLATE_INFO_RESULT.p()
}

pub unsafe fn _as_double_string_cache_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut DoubleStringCache {
    _as_double_string_cache((*obj).base.ptr())
}

pub unsafe fn _as_double_string_cache(ptr: usize) -> *mut *mut DoubleStringCache {
    let tagged = unchecked_cast::<Tagged<DoubleStringCache>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_DOUBLE_STRING_CACHE_RESULT_GUARD.begin() {
        *AS_DOUBLE_STRING_CACHE_RESULT.p() = tagged.arrow();
        AS_DOUBLE_STRING_CACHE_RESULT_GUARD.end();
    }
    *AS_DOUBLE_STRING_CACHE_RESULT.p() = tagged.arrow();
    AS_DOUBLE_STRING_CACHE_RESULT.p()
}

pub unsafe fn _as_embedder_data_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut EmbedderDataArray {
    _as_embedder_data_array((*obj).base.ptr())
}

pub unsafe fn _as_embedder_data_array(ptr: usize) -> *mut *mut EmbedderDataArray {
    let tagged = unchecked_cast::<Tagged<EmbedderDataArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_EMBEDDER_DATA_ARRAY_RESULT_GUARD.begin() {
        *AS_EMBEDDER_DATA_ARRAY_RESULT.p() = tagged.arrow();
        AS_EMBEDDER_DATA_ARRAY_RESULT_GUARD.end();
    }
    *AS_EMBEDDER_DATA_ARRAY_RESULT.p() = tagged.arrow();
    AS_EMBEDDER_DATA_ARRAY_RESULT.p()
}

pub unsafe fn _as_ephemeron_hash_table_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut EphemeronHashTable {
    _as_ephemeron_hash_table((*obj).base.ptr())
}

pub unsafe fn _as_ephemeron_hash_table(ptr: usize) -> *mut *mut EphemeronHashTable {
    let tagged = unchecked_cast::<Tagged<EphemeronHashTable>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_EPHEMERON_HASH_TABLE_RESULT_GUARD.begin() {
        *AS_EPHEMERON_HASH_TABLE_RESULT.p() = tagged.arrow();
        AS_EPHEMERON_HASH_TABLE_RESULT_GUARD.end();
    }
    *AS_EPHEMERON_HASH_TABLE_RESULT.p() = tagged.arrow();
    AS_EPHEMERON_HASH_TABLE_RESULT.p()
}

pub unsafe fn _as_external_one_byte_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ExternalOneByteString {
    _as_external_one_byte_string((*obj).base.ptr())
}

pub unsafe fn _as_external_one_byte_string(ptr: usize) -> *mut *mut ExternalOneByteString {
    let tagged = unchecked_cast::<Tagged<ExternalOneByteString>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_EXTERNAL_ONE_BYTE_STRING_RESULT_GUARD.begin() {
        *AS_EXTERNAL_ONE_BYTE_STRING_RESULT.p() = tagged.arrow();
        AS_EXTERNAL_ONE_BYTE_STRING_RESULT_GUARD.end();
    }
    *AS_EXTERNAL_ONE_BYTE_STRING_RESULT.p() = tagged.arrow();
    AS_EXTERNAL_ONE_BYTE_STRING_RESULT.p()
}

pub unsafe fn _as_external_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ExternalString {
    _as_external_string((*obj).base.ptr())
}

pub unsafe fn _as_external_string(ptr: usize) -> *mut *mut ExternalString {
    let tagged = unchecked_cast::<Tagged<ExternalString>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_EXTERNAL_STRING_RESULT_GUARD.begin() {
        *AS_EXTERNAL_STRING_RESULT.p() = tagged.arrow();
        AS_EXTERNAL_STRING_RESULT_GUARD.end();
    }
    *AS_EXTERNAL_STRING_RESULT.p() = tagged.arrow();
    AS_EXTERNAL_STRING_RESULT.p()
}

pub unsafe fn _as_external_two_byte_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ExternalTwoByteString {
    _as_external_two_byte_string((*obj).base.ptr())
}

pub unsafe fn _as_external_two_byte_string(ptr: usize) -> *mut *mut ExternalTwoByteString {
    let tagged = unchecked_cast::<Tagged<ExternalTwoByteString>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_EXTERNAL_TWO_BYTE_STRING_RESULT_GUARD.begin() {
        *AS_EXTERNAL_TWO_BYTE_STRING_RESULT.p() = tagged.arrow();
        AS_EXTERNAL_TWO_BYTE_STRING_RESULT_GUARD.end();
    }
    *AS_EXTERNAL_TWO_BYTE_STRING_RESULT.p() = tagged.arrow();
    AS_EXTERNAL_TWO_BYTE_STRING_RESULT.p()
}

pub unsafe fn _as_feedback_cell_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut FeedbackCell {
    _as_feedback_cell((*obj).base.ptr())
}

pub unsafe fn _as_feedback_cell(ptr: usize) -> *mut *mut FeedbackCell {
    let tagged = unchecked_cast::<Tagged<FeedbackCell>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FEEDBACK_CELL_RESULT_GUARD.begin() {
        *AS_FEEDBACK_CELL_RESULT.p() = tagged.arrow();
        AS_FEEDBACK_CELL_RESULT_GUARD.end();
    }
    *AS_FEEDBACK_CELL_RESULT.p() = tagged.arrow();
    AS_FEEDBACK_CELL_RESULT.p()
}

pub unsafe fn _as_feedback_metadata_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut FeedbackMetadata {
    _as_feedback_metadata((*obj).base.ptr())
}

pub unsafe fn _as_feedback_metadata(ptr: usize) -> *mut *mut FeedbackMetadata {
    let tagged = unchecked_cast::<Tagged<FeedbackMetadata>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FEEDBACK_METADATA_RESULT_GUARD.begin() {
        *AS_FEEDBACK_METADATA_RESULT.p() = tagged.arrow();
        AS_FEEDBACK_METADATA_RESULT_GUARD.end();
    }
    *AS_FEEDBACK_METADATA_RESULT.p() = tagged.arrow();
    AS_FEEDBACK_METADATA_RESULT.p()
}

pub unsafe fn _as_feedback_vector_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut FeedbackVector {
    _as_feedback_vector((*obj).base.ptr())
}

pub unsafe fn _as_feedback_vector(ptr: usize) -> *mut *mut FeedbackVector {
    let tagged = unchecked_cast::<Tagged<FeedbackVector>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FEEDBACK_VECTOR_RESULT_GUARD.begin() {
        *AS_FEEDBACK_VECTOR_RESULT.p() = tagged.arrow();
        AS_FEEDBACK_VECTOR_RESULT_GUARD.end();
    }
    *AS_FEEDBACK_VECTOR_RESULT.p() = tagged.arrow();
    AS_FEEDBACK_VECTOR_RESULT.p()
}

pub unsafe fn _as_fixed_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut FixedArray {
    _as_fixed_array((*obj).base.ptr())
}

pub unsafe fn _as_fixed_array(ptr: usize) -> *mut *mut FixedArray {
    let tagged = unchecked_cast::<Tagged<FixedArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_FIXED_ARRAY_RESULT.p() = tagged.arrow();
        AS_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_FIXED_ARRAY_RESULT.p() = tagged.arrow();
    AS_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_fixed_array_base_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut FixedArrayBase {
    _as_fixed_array_base((*obj).base.ptr())
}

pub unsafe fn _as_fixed_array_base(ptr: usize) -> *mut *mut FixedArrayBase {
    let tagged = unchecked_cast::<Tagged<FixedArrayBase>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FIXED_ARRAY_BASE_RESULT_GUARD.begin() {
        *AS_FIXED_ARRAY_BASE_RESULT.p() = tagged.arrow();
        AS_FIXED_ARRAY_BASE_RESULT_GUARD.end();
    }
    *AS_FIXED_ARRAY_BASE_RESULT.p() = tagged.arrow();
    AS_FIXED_ARRAY_BASE_RESULT.p()
}

pub unsafe fn _as_fixed_array_exact_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut FixedArrayExact {
    _as_fixed_array_exact((*obj).base.ptr())
}

pub unsafe fn _as_fixed_array_exact(ptr: usize) -> *mut *mut FixedArrayExact {
    let tagged = unchecked_cast::<Tagged<FixedArrayExact>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FIXED_ARRAY_EXACT_RESULT_GUARD.begin() {
        *AS_FIXED_ARRAY_EXACT_RESULT.p() = tagged.arrow();
        AS_FIXED_ARRAY_EXACT_RESULT_GUARD.end();
    }
    *AS_FIXED_ARRAY_EXACT_RESULT.p() = tagged.arrow();
    AS_FIXED_ARRAY_EXACT_RESULT.p()
}

pub unsafe fn _as_fixed_double_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut FixedDoubleArray {
    _as_fixed_double_array((*obj).base.ptr())
}

pub unsafe fn _as_fixed_double_array(ptr: usize) -> *mut *mut FixedDoubleArray {
    let tagged = unchecked_cast::<Tagged<FixedDoubleArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FIXED_DOUBLE_ARRAY_RESULT_GUARD.begin() {
        *AS_FIXED_DOUBLE_ARRAY_RESULT.p() = tagged.arrow();
        AS_FIXED_DOUBLE_ARRAY_RESULT_GUARD.end();
    }
    *AS_FIXED_DOUBLE_ARRAY_RESULT.p() = tagged.arrow();
    AS_FIXED_DOUBLE_ARRAY_RESULT.p()
}

pub unsafe fn _as_foreign_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Foreign {
    _as_foreign((*obj).base.ptr())
}

pub unsafe fn _as_foreign(ptr: usize) -> *mut *mut Foreign {
    let tagged = unchecked_cast::<Tagged<Foreign>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FOREIGN_RESULT_GUARD.begin() {
        *AS_FOREIGN_RESULT.p() = tagged.arrow();
        AS_FOREIGN_RESULT_GUARD.end();
    }
    *AS_FOREIGN_RESULT.p() = tagged.arrow();
    AS_FOREIGN_RESULT.p()
}

pub unsafe fn _as_free_space_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut FreeSpace {
    _as_free_space((*obj).base.ptr())
}

pub unsafe fn _as_free_space(ptr: usize) -> *mut *mut FreeSpace {
    let tagged = unchecked_cast::<Tagged<FreeSpace>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FREE_SPACE_RESULT_GUARD.begin() {
        *AS_FREE_SPACE_RESULT.p() = tagged.arrow();
        AS_FREE_SPACE_RESULT_GUARD.end();
    }
    *AS_FREE_SPACE_RESULT.p() = tagged.arrow();
    AS_FREE_SPACE_RESULT.p()
}

pub unsafe fn _as_function_template_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut FunctionTemplateInfo {
    _as_function_template_info((*obj).base.ptr())
}

pub unsafe fn _as_function_template_info(ptr: usize) -> *mut *mut FunctionTemplateInfo {
    let tagged = unchecked_cast::<Tagged<FunctionTemplateInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FUNCTION_TEMPLATE_INFO_RESULT_GUARD.begin() {
        *AS_FUNCTION_TEMPLATE_INFO_RESULT.p() = tagged.arrow();
        AS_FUNCTION_TEMPLATE_INFO_RESULT_GUARD.end();
    }
    *AS_FUNCTION_TEMPLATE_INFO_RESULT.p() = tagged.arrow();
    AS_FUNCTION_TEMPLATE_INFO_RESULT.p()
}

pub unsafe fn _as_gc_safe_code_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut GcSafeCode {
    _as_gc_safe_code((*obj).base.ptr())
}

pub unsafe fn _as_gc_safe_code(ptr: usize) -> *mut *mut GcSafeCode {
    let tagged = unchecked_cast::<Tagged<GcSafeCode>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_GC_SAFE_CODE_RESULT_GUARD.begin() {
        *AS_GC_SAFE_CODE_RESULT.p() = tagged.arrow();
        AS_GC_SAFE_CODE_RESULT_GUARD.end();
    }
    *AS_GC_SAFE_CODE_RESULT.p() = tagged.arrow();
    AS_GC_SAFE_CODE_RESULT.p()
}

pub unsafe fn _as_global_dictionary_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut GlobalDictionary {
    _as_global_dictionary((*obj).base.ptr())
}

pub unsafe fn _as_global_dictionary(ptr: usize) -> *mut *mut GlobalDictionary {
    let tagged = unchecked_cast::<Tagged<GlobalDictionary>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_GLOBAL_DICTIONARY_RESULT_GUARD.begin() {
        *AS_GLOBAL_DICTIONARY_RESULT.p() = tagged.arrow();
        AS_GLOBAL_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_GLOBAL_DICTIONARY_RESULT.p() = tagged.arrow();
    AS_GLOBAL_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_hash_seed_wrapper_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut HashSeedWrapper {
    _as_hash_seed_wrapper((*obj).base.ptr())
}

pub unsafe fn _as_hash_seed_wrapper(ptr: usize) -> *mut *mut HashSeedWrapper {
    let tagged = unchecked_cast::<Tagged<HashSeedWrapper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_HASH_SEED_WRAPPER_RESULT_GUARD.begin() {
        *AS_HASH_SEED_WRAPPER_RESULT.p() = tagged.arrow();
        AS_HASH_SEED_WRAPPER_RESULT_GUARD.end();
    }
    *AS_HASH_SEED_WRAPPER_RESULT.p() = tagged.arrow();
    AS_HASH_SEED_WRAPPER_RESULT.p()
}

pub unsafe fn _as_heap_number_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut HeapNumber {
    _as_heap_number((*obj).base.ptr())
}

pub unsafe fn _as_heap_number(ptr: usize) -> *mut *mut HeapNumber {
    let tagged = unchecked_cast::<Tagged<HeapNumber>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_HEAP_NUMBER_RESULT_GUARD.begin() {
        *AS_HEAP_NUMBER_RESULT.p() = tagged.arrow();
        AS_HEAP_NUMBER_RESULT_GUARD.end();
    }
    *AS_HEAP_NUMBER_RESULT.p() = tagged.arrow();
    AS_HEAP_NUMBER_RESULT.p()
}

pub unsafe fn _as_hole_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Hole { _as_hole((*obj).base.ptr()) }

pub unsafe fn _as_hole(ptr: usize) -> *mut *mut Hole {
    let tagged = unchecked_cast::<Tagged<Hole>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_HOLE_RESULT_GUARD.begin() {
        *AS_HOLE_RESULT.p() = tagged.arrow();
        AS_HOLE_RESULT_GUARD.end();
    }
    *AS_HOLE_RESULT.p() = tagged.arrow();
    AS_HOLE_RESULT.p()
}

pub unsafe fn _as_interceptor_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut InterceptorInfo {
    _as_interceptor_info((*obj).base.ptr())
}

pub unsafe fn _as_interceptor_info(ptr: usize) -> *mut *mut InterceptorInfo {
    let tagged = unchecked_cast::<Tagged<InterceptorInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_INTERCEPTOR_INFO_RESULT_GUARD.begin() {
        *AS_INTERCEPTOR_INFO_RESULT.p() = tagged.arrow();
        AS_INTERCEPTOR_INFO_RESULT_GUARD.end();
    }
    *AS_INTERCEPTOR_INFO_RESULT.p() = tagged.arrow();
    AS_INTERCEPTOR_INFO_RESULT.p()
}

pub unsafe fn _as_internalized_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut InternalizedString {
    _as_internalized_string((*obj).base.ptr())
}

pub unsafe fn _as_internalized_string(ptr: usize) -> *mut *mut InternalizedString {
    let tagged = unchecked_cast::<Tagged<InternalizedString>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_INTERNALIZED_STRING_RESULT_GUARD.begin() {
        *AS_INTERNALIZED_STRING_RESULT.p() = tagged.arrow();
        AS_INTERNALIZED_STRING_RESULT_GUARD.end();
    }
    *AS_INTERNALIZED_STRING_RESULT.p() = tagged.arrow();
    AS_INTERNALIZED_STRING_RESULT.p()
}

pub unsafe fn _as_jsapi_object_with_embedder_slots_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSAPIObjectWithEmbedderSlots {
    _as_jsapi_object_with_embedder_slots((*obj).base.ptr())
}

pub unsafe fn _as_jsapi_object_with_embedder_slots(ptr: usize) -> *mut *mut JSAPIObjectWithEmbedderSlots {
    let tagged = unchecked_cast::<Tagged<JSAPIObjectWithEmbedderSlots>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD.begin() {
        *AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p() = tagged.arrow();
        AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD.end();
    }
    *AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p() = tagged.arrow();
    AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p()
}

pub unsafe fn _as_js_arguments_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSArgumentsObject {
    _as_js_arguments_object((*obj).base.ptr())
}

pub unsafe fn _as_js_arguments_object(ptr: usize) -> *mut *mut JSArgumentsObject {
    let tagged = unchecked_cast::<Tagged<JSArgumentsObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ARGUMENTS_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_ARGUMENTS_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_ARGUMENTS_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_ARGUMENTS_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_ARGUMENTS_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSArray {
    _as_js_array((*obj).base.ptr())
}

pub unsafe fn _as_js_array(ptr: usize) -> *mut *mut JSArray {
    let tagged = unchecked_cast::<Tagged<JSArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ARRAY_RESULT_GUARD.begin() {
        *AS_JS_ARRAY_RESULT.p() = tagged.arrow();
        AS_JS_ARRAY_RESULT_GUARD.end();
    }
    *AS_JS_ARRAY_RESULT.p() = tagged.arrow();
    AS_JS_ARRAY_RESULT.p()
}

pub unsafe fn _as_js_array_buffer_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSArrayBuffer {
    _as_js_array_buffer((*obj).base.ptr())
}

pub unsafe fn _as_js_array_buffer(ptr: usize) -> *mut *mut JSArrayBuffer {
    let tagged = unchecked_cast::<Tagged<JSArrayBuffer>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ARRAY_BUFFER_RESULT_GUARD.begin() {
        *AS_JS_ARRAY_BUFFER_RESULT.p() = tagged.arrow();
        AS_JS_ARRAY_BUFFER_RESULT_GUARD.end();
    }
    *AS_JS_ARRAY_BUFFER_RESULT.p() = tagged.arrow();
    AS_JS_ARRAY_BUFFER_RESULT.p()
}

pub unsafe fn _as_js_array_buffer_view_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSArrayBufferView {
    _as_js_array_buffer_view((*obj).base.ptr())
}

pub unsafe fn _as_js_array_buffer_view(ptr: usize) -> *mut *mut JSArrayBufferView {
    let tagged = unchecked_cast::<Tagged<JSArrayBufferView>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ARRAY_BUFFER_VIEW_RESULT_GUARD.begin() {
        *AS_JS_ARRAY_BUFFER_VIEW_RESULT.p() = tagged.arrow();
        AS_JS_ARRAY_BUFFER_VIEW_RESULT_GUARD.end();
    }
    *AS_JS_ARRAY_BUFFER_VIEW_RESULT.p() = tagged.arrow();
    AS_JS_ARRAY_BUFFER_VIEW_RESULT.p()
}

pub unsafe fn _as_js_array_iterator_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSArrayIterator {
    _as_js_array_iterator((*obj).base.ptr())
}

pub unsafe fn _as_js_array_iterator(ptr: usize) -> *mut *mut JSArrayIterator {
    let tagged = unchecked_cast::<Tagged<JSArrayIterator>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ARRAY_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_ARRAY_ITERATOR_RESULT.p() = tagged.arrow();
        AS_JS_ARRAY_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_ARRAY_ITERATOR_RESULT.p() = tagged.arrow();
    AS_JS_ARRAY_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_async_disposable_stack_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSAsyncDisposableStack {
    _as_js_async_disposable_stack((*obj).base.ptr())
}

pub unsafe fn _as_js_async_disposable_stack(ptr: usize) -> *mut *mut JSAsyncDisposableStack {
    let tagged = unchecked_cast::<Tagged<JSAsyncDisposableStack>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ASYNC_DISPOSABLE_STACK_RESULT_GUARD.begin() {
        *AS_JS_ASYNC_DISPOSABLE_STACK_RESULT.p() = tagged.arrow();
        AS_JS_ASYNC_DISPOSABLE_STACK_RESULT_GUARD.end();
    }
    *AS_JS_ASYNC_DISPOSABLE_STACK_RESULT.p() = tagged.arrow();
    AS_JS_ASYNC_DISPOSABLE_STACK_RESULT.p()
}

pub unsafe fn _as_js_async_from_sync_iterator_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSAsyncFromSyncIterator {
    _as_js_async_from_sync_iterator((*obj).base.ptr())
}

pub unsafe fn _as_js_async_from_sync_iterator(ptr: usize) -> *mut *mut JSAsyncFromSyncIterator {
    let tagged = unchecked_cast::<Tagged<JSAsyncFromSyncIterator>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT.p() = tagged.arrow();
        AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT.p() = tagged.arrow();
    AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_async_function_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSAsyncFunctionObject {
    _as_js_async_function_object((*obj).base.ptr())
}

pub unsafe fn _as_js_async_function_object(ptr: usize) -> *mut *mut JSAsyncFunctionObject {
    let tagged = unchecked_cast::<Tagged<JSAsyncFunctionObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ASYNC_FUNCTION_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_ASYNC_FUNCTION_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_ASYNC_FUNCTION_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_ASYNC_FUNCTION_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_ASYNC_FUNCTION_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_async_generator_object_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSAsyncGeneratorObject {
    _as_js_async_generator_object((*obj).base.ptr())
}

pub unsafe fn _as_js_async_generator_object(ptr: usize) -> *mut *mut JSAsyncGeneratorObject {
    let tagged = unchecked_cast::<Tagged<JSAsyncGeneratorObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ASYNC_GENERATOR_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_ASYNC_GENERATOR_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_ASYNC_GENERATOR_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_ASYNC_GENERATOR_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_ASYNC_GENERATOR_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_bound_function_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSBoundFunction {
    _as_js_bound_function((*obj).base.ptr())
}

pub unsafe fn _as_js_bound_function(ptr: usize) -> *mut *mut JSBoundFunction {
    let tagged = unchecked_cast::<Tagged<JSBoundFunction>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_BOUND_FUNCTION_RESULT_GUARD.begin() {
        *AS_JS_BOUND_FUNCTION_RESULT.p() = tagged.arrow();
        AS_JS_BOUND_FUNCTION_RESULT_GUARD.end();
    }
    *AS_JS_BOUND_FUNCTION_RESULT.p() = tagged.arrow();
    AS_JS_BOUND_FUNCTION_RESULT.p()
}

pub unsafe fn _as_js_collator_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSCollator {
    _as_js_collator((*obj).base.ptr())
}

pub unsafe fn _as_js_collator(ptr: usize) -> *mut *mut JSCollator {
    let tagged = unchecked_cast::<Tagged<JSCollator>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_COLLATOR_RESULT_GUARD.begin() {
        *AS_JS_COLLATOR_RESULT.p() = tagged.arrow();
        AS_JS_COLLATOR_RESULT_GUARD.end();
    }
    *AS_JS_COLLATOR_RESULT.p() = tagged.arrow();
    AS_JS_COLLATOR_RESULT.p()
}

pub unsafe fn _as_js_collection_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSCollection {
    _as_js_collection((*obj).base.ptr())
}

pub unsafe fn _as_js_collection(ptr: usize) -> *mut *mut JSCollection {
    let tagged = unchecked_cast::<Tagged<JSCollection>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_COLLECTION_RESULT_GUARD.begin() {
        *AS_JS_COLLECTION_RESULT.p() = tagged.arrow();
        AS_JS_COLLECTION_RESULT_GUARD.end();
    }
    *AS_JS_COLLECTION_RESULT.p() = tagged.arrow();
    AS_JS_COLLECTION_RESULT.p()
}

pub unsafe fn _as_js_collection_iterator_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSCollectionIterator {
    _as_js_collection_iterator((*obj).base.ptr())
}

pub unsafe fn _as_js_collection_iterator(ptr: usize) -> *mut *mut JSCollectionIterator {
    let tagged = unchecked_cast::<Tagged<JSCollectionIterator>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_COLLECTION_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_COLLECTION_ITERATOR_RESULT.p() = tagged.arrow();
        AS_JS_COLLECTION_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_COLLECTION_ITERATOR_RESULT.p() = tagged.arrow();
    AS_JS_COLLECTION_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_custom_elements_object_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSCustomElementsObject {
    _as_js_custom_elements_object((*obj).base.ptr())
}

pub unsafe fn _as_js_custom_elements_object(ptr: usize) -> *mut *mut JSCustomElementsObject {
    let tagged = unchecked_cast::<Tagged<JSCustomElementsObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_data_view_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSDataView {
    _as_js_data_view((*obj).base.ptr())
}

pub unsafe fn _as_js_data_view(ptr: usize) -> *mut *mut JSDataView {
    let tagged = unchecked_cast::<Tagged<JSDataView>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_DATA_VIEW_RESULT_GUARD.begin() {
        *AS_JS_DATA_VIEW_RESULT.p() = tagged.arrow();
        AS_JS_DATA_VIEW_RESULT_GUARD.end();
    }
    *AS_JS_DATA_VIEW_RESULT.p() = tagged.arrow();
    AS_JS_DATA_VIEW_RESULT.p()
}

pub unsafe fn _as_js_data_view_or_rab_gsab_data_view_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSDataViewOrRabGsabDataView {
    _as_js_data_view_or_rab_gsab_data_view((*obj).base.ptr())
}

pub unsafe fn _as_js_data_view_or_rab_gsab_data_view(ptr: usize) -> *mut *mut JSDataViewOrRabGsabDataView {
    let tagged = unchecked_cast::<Tagged<JSDataViewOrRabGsabDataView>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT_GUARD.begin() {
        *AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT.p() = tagged.arrow();
        AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT_GUARD.end();
    }
    *AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT.p() = tagged.arrow();
    AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT.p()
}

pub unsafe fn _as_js_date_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSDate { _as_js_date((*obj).base.ptr()) }

pub unsafe fn _as_js_date(ptr: usize) -> *mut *mut JSDate {
    let tagged = unchecked_cast::<Tagged<JSDate>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_DATE_RESULT_GUARD.begin() {
        *AS_JS_DATE_RESULT.p() = tagged.arrow();
        AS_JS_DATE_RESULT_GUARD.end();
    }
    *AS_JS_DATE_RESULT.p() = tagged.arrow();
    AS_JS_DATE_RESULT.p()
}

pub unsafe fn _as_js_date_time_format_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSDateTimeFormat {
    _as_js_date_time_format((*obj).base.ptr())
}

pub unsafe fn _as_js_date_time_format(ptr: usize) -> *mut *mut JSDateTimeFormat {
    let tagged = unchecked_cast::<Tagged<JSDateTimeFormat>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_DATE_TIME_FORMAT_RESULT_GUARD.begin() {
        *AS_JS_DATE_TIME_FORMAT_RESULT.p() = tagged.arrow();
        AS_JS_DATE_TIME_FORMAT_RESULT_GUARD.end();
    }
    *AS_JS_DATE_TIME_FORMAT_RESULT.p() = tagged.arrow();
    AS_JS_DATE_TIME_FORMAT_RESULT.p()
}

pub unsafe fn _as_js_deferred_module_namespace_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSDeferredModuleNamespace {
    _as_js_deferred_module_namespace((*obj).base.ptr())
}

pub unsafe fn _as_js_deferred_module_namespace(ptr: usize) -> *mut *mut JSDeferredModuleNamespace {
    let tagged = unchecked_cast::<Tagged<JSDeferredModuleNamespace>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT_GUARD.begin() {
        *AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT.p() = tagged.arrow();
        AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT_GUARD.end();
    }
    *AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT.p() = tagged.arrow();
    AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT.p()
}

pub unsafe fn _as_js_detached_typed_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSDetachedTypedArray {
    _as_js_detached_typed_array((*obj).base.ptr())
}

pub unsafe fn _as_js_detached_typed_array(ptr: usize) -> *mut *mut JSDetachedTypedArray {
    let tagged = unchecked_cast::<Tagged<JSDetachedTypedArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_DETACHED_TYPED_ARRAY_RESULT_GUARD.begin() {
        *AS_JS_DETACHED_TYPED_ARRAY_RESULT.p() = tagged.arrow();
        AS_JS_DETACHED_TYPED_ARRAY_RESULT_GUARD.end();
    }
    *AS_JS_DETACHED_TYPED_ARRAY_RESULT.p() = tagged.arrow();
    AS_JS_DETACHED_TYPED_ARRAY_RESULT.p()
}

pub unsafe fn _as_js_display_names_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSDisplayNames {
    _as_js_display_names((*obj).base.ptr())
}

pub unsafe fn _as_js_display_names(ptr: usize) -> *mut *mut JSDisplayNames {
    let tagged = unchecked_cast::<Tagged<JSDisplayNames>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_DISPLAY_NAMES_RESULT_GUARD.begin() {
        *AS_JS_DISPLAY_NAMES_RESULT.p() = tagged.arrow();
        AS_JS_DISPLAY_NAMES_RESULT_GUARD.end();
    }
    *AS_JS_DISPLAY_NAMES_RESULT.p() = tagged.arrow();
    AS_JS_DISPLAY_NAMES_RESULT.p()
}

pub unsafe fn _as_js_disposable_stack_base_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSDisposableStackBase {
    _as_js_disposable_stack_base((*obj).base.ptr())
}

pub unsafe fn _as_js_disposable_stack_base(ptr: usize) -> *mut *mut JSDisposableStackBase {
    let tagged = unchecked_cast::<Tagged<JSDisposableStackBase>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_DISPOSABLE_STACK_BASE_RESULT_GUARD.begin() {
        *AS_JS_DISPOSABLE_STACK_BASE_RESULT.p() = tagged.arrow();
        AS_JS_DISPOSABLE_STACK_BASE_RESULT_GUARD.end();
    }
    *AS_JS_DISPOSABLE_STACK_BASE_RESULT.p() = tagged.arrow();
    AS_JS_DISPOSABLE_STACK_BASE_RESULT.p()
}

pub unsafe fn _as_js_duration_format_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSDurationFormat {
    _as_js_duration_format((*obj).base.ptr())
}

pub unsafe fn _as_js_duration_format(ptr: usize) -> *mut *mut JSDurationFormat {
    let tagged = unchecked_cast::<Tagged<JSDurationFormat>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_DURATION_FORMAT_RESULT_GUARD.begin() {
        *AS_JS_DURATION_FORMAT_RESULT.p() = tagged.arrow();
        AS_JS_DURATION_FORMAT_RESULT_GUARD.end();
    }
    *AS_JS_DURATION_FORMAT_RESULT.p() = tagged.arrow();
    AS_JS_DURATION_FORMAT_RESULT.p()
}

pub unsafe fn _as_js_external_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSExternalObject {
    _as_js_external_object((*obj).base.ptr())
}

pub unsafe fn _as_js_external_object(ptr: usize) -> *mut *mut JSExternalObject {
    let tagged = unchecked_cast::<Tagged<JSExternalObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_EXTERNAL_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_EXTERNAL_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_EXTERNAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_EXTERNAL_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_EXTERNAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_finalization_registry_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSFinalizationRegistry {
    _as_js_finalization_registry((*obj).base.ptr())
}

pub unsafe fn _as_js_finalization_registry(ptr: usize) -> *mut *mut JSFinalizationRegistry {
    let tagged = unchecked_cast::<Tagged<JSFinalizationRegistry>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_FINALIZATION_REGISTRY_RESULT_GUARD.begin() {
        *AS_JS_FINALIZATION_REGISTRY_RESULT.p() = tagged.arrow();
        AS_JS_FINALIZATION_REGISTRY_RESULT_GUARD.end();
    }
    *AS_JS_FINALIZATION_REGISTRY_RESULT.p() = tagged.arrow();
    AS_JS_FINALIZATION_REGISTRY_RESULT.p()
}

pub unsafe fn _as_js_function_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSFunction {
    _as_js_function((*obj).base.ptr())
}

pub unsafe fn _as_js_function(ptr: usize) -> *mut *mut JSFunction {
    let tagged = unchecked_cast::<Tagged<JSFunction>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_FUNCTION_RESULT_GUARD.begin() {
        *AS_JS_FUNCTION_RESULT.p() = tagged.arrow();
        AS_JS_FUNCTION_RESULT_GUARD.end();
    }
    *AS_JS_FUNCTION_RESULT.p() = tagged.arrow();
    AS_JS_FUNCTION_RESULT.p()
}

pub unsafe fn _as_js_function_or_bound_function_or_wrapped_function_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSFunctionOrBoundFunctionOrWrappedFunction {
    _as_js_function_or_bound_function_or_wrapped_function((*obj).base.ptr())
}

pub unsafe fn _as_js_function_or_bound_function_or_wrapped_function(
    ptr: usize,
) -> *mut *mut JSFunctionOrBoundFunctionOrWrappedFunction {
    let tagged = unchecked_cast::<Tagged<JSFunctionOrBoundFunctionOrWrappedFunction>>(get_object_from_raw(
        ptr as *mut rt::c_void,
    ));
    if AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT_GUARD.begin() {
        *AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT.p() = tagged.arrow();
        AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT_GUARD.end();
    }
    *AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT.p() = tagged.arrow();
    AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT.p()
}

pub unsafe fn _as_js_function_with_prototype_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSFunctionWithPrototype {
    _as_js_function_with_prototype((*obj).base.ptr())
}

pub unsafe fn _as_js_function_with_prototype(ptr: usize) -> *mut *mut JSFunctionWithPrototype {
    let tagged = unchecked_cast::<Tagged<JSFunctionWithPrototype>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT_GUARD.begin() {
        *AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT.p() = tagged.arrow();
        AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT_GUARD.end();
    }
    *AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT.p() = tagged.arrow();
    AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT.p()
}

pub unsafe fn _as_js_function_without_prototype_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSFunctionWithoutPrototype {
    _as_js_function_without_prototype((*obj).base.ptr())
}

pub unsafe fn _as_js_function_without_prototype(ptr: usize) -> *mut *mut JSFunctionWithoutPrototype {
    let tagged = unchecked_cast::<Tagged<JSFunctionWithoutPrototype>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT_GUARD.begin() {
        *AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT.p() = tagged.arrow();
        AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT_GUARD.end();
    }
    *AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT.p() = tagged.arrow();
    AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT.p()
}

pub unsafe fn _as_js_generator_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSGeneratorObject {
    _as_js_generator_object((*obj).base.ptr())
}

pub unsafe fn _as_js_generator_object(ptr: usize) -> *mut *mut JSGeneratorObject {
    let tagged = unchecked_cast::<Tagged<JSGeneratorObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_GENERATOR_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_GENERATOR_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_GENERATOR_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_GENERATOR_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_GENERATOR_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_global_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSGlobalObject {
    _as_js_global_object((*obj).base.ptr())
}

pub unsafe fn _as_js_global_object(ptr: usize) -> *mut *mut JSGlobalObject {
    let tagged = unchecked_cast::<Tagged<JSGlobalObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_GLOBAL_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_GLOBAL_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_GLOBAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_GLOBAL_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_GLOBAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_global_proxy_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSGlobalProxy {
    _as_js_global_proxy((*obj).base.ptr())
}

pub unsafe fn _as_js_global_proxy(ptr: usize) -> *mut *mut JSGlobalProxy {
    let tagged = unchecked_cast::<Tagged<JSGlobalProxy>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_GLOBAL_PROXY_RESULT_GUARD.begin() {
        *AS_JS_GLOBAL_PROXY_RESULT.p() = tagged.arrow();
        AS_JS_GLOBAL_PROXY_RESULT_GUARD.end();
    }
    *AS_JS_GLOBAL_PROXY_RESULT.p() = tagged.arrow();
    AS_JS_GLOBAL_PROXY_RESULT.p()
}

pub unsafe fn _as_js_iterator_concat_helper_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSIteratorConcatHelper {
    _as_js_iterator_concat_helper((*obj).base.ptr())
}

pub unsafe fn _as_js_iterator_concat_helper(ptr: usize) -> *mut *mut JSIteratorConcatHelper {
    let tagged = unchecked_cast::<Tagged<JSIteratorConcatHelper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ITERATOR_CONCAT_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_CONCAT_HELPER_RESULT.p() = tagged.arrow();
        AS_JS_ITERATOR_CONCAT_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_CONCAT_HELPER_RESULT.p() = tagged.arrow();
    AS_JS_ITERATOR_CONCAT_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_drop_helper_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSIteratorDropHelper {
    _as_js_iterator_drop_helper((*obj).base.ptr())
}

pub unsafe fn _as_js_iterator_drop_helper(ptr: usize) -> *mut *mut JSIteratorDropHelper {
    let tagged = unchecked_cast::<Tagged<JSIteratorDropHelper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ITERATOR_DROP_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_DROP_HELPER_RESULT.p() = tagged.arrow();
        AS_JS_ITERATOR_DROP_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_DROP_HELPER_RESULT.p() = tagged.arrow();
    AS_JS_ITERATOR_DROP_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_filter_helper_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSIteratorFilterHelper {
    _as_js_iterator_filter_helper((*obj).base.ptr())
}

pub unsafe fn _as_js_iterator_filter_helper(ptr: usize) -> *mut *mut JSIteratorFilterHelper {
    let tagged = unchecked_cast::<Tagged<JSIteratorFilterHelper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ITERATOR_FILTER_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_FILTER_HELPER_RESULT.p() = tagged.arrow();
        AS_JS_ITERATOR_FILTER_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_FILTER_HELPER_RESULT.p() = tagged.arrow();
    AS_JS_ITERATOR_FILTER_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_flat_map_helper_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSIteratorFlatMapHelper {
    _as_js_iterator_flat_map_helper((*obj).base.ptr())
}

pub unsafe fn _as_js_iterator_flat_map_helper(ptr: usize) -> *mut *mut JSIteratorFlatMapHelper {
    let tagged = unchecked_cast::<Tagged<JSIteratorFlatMapHelper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT.p() = tagged.arrow();
        AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT.p() = tagged.arrow();
    AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_helper_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSIteratorHelper {
    _as_js_iterator_helper((*obj).base.ptr())
}

pub unsafe fn _as_js_iterator_helper(ptr: usize) -> *mut *mut JSIteratorHelper {
    let tagged = unchecked_cast::<Tagged<JSIteratorHelper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ITERATOR_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_HELPER_RESULT.p() = tagged.arrow();
        AS_JS_ITERATOR_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_HELPER_RESULT.p() = tagged.arrow();
    AS_JS_ITERATOR_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_helper_simple_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSIteratorHelperSimple {
    _as_js_iterator_helper_simple((*obj).base.ptr())
}

pub unsafe fn _as_js_iterator_helper_simple(ptr: usize) -> *mut *mut JSIteratorHelperSimple {
    let tagged = unchecked_cast::<Tagged<JSIteratorHelperSimple>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ITERATOR_HELPER_SIMPLE_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_HELPER_SIMPLE_RESULT.p() = tagged.arrow();
        AS_JS_ITERATOR_HELPER_SIMPLE_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_HELPER_SIMPLE_RESULT.p() = tagged.arrow();
    AS_JS_ITERATOR_HELPER_SIMPLE_RESULT.p()
}

pub unsafe fn _as_js_iterator_map_helper_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSIteratorMapHelper {
    _as_js_iterator_map_helper((*obj).base.ptr())
}

pub unsafe fn _as_js_iterator_map_helper(ptr: usize) -> *mut *mut JSIteratorMapHelper {
    let tagged = unchecked_cast::<Tagged<JSIteratorMapHelper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ITERATOR_MAP_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_MAP_HELPER_RESULT.p() = tagged.arrow();
        AS_JS_ITERATOR_MAP_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_MAP_HELPER_RESULT.p() = tagged.arrow();
    AS_JS_ITERATOR_MAP_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_take_helper_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSIteratorTakeHelper {
    _as_js_iterator_take_helper((*obj).base.ptr())
}

pub unsafe fn _as_js_iterator_take_helper(ptr: usize) -> *mut *mut JSIteratorTakeHelper {
    let tagged = unchecked_cast::<Tagged<JSIteratorTakeHelper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ITERATOR_TAKE_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_TAKE_HELPER_RESULT.p() = tagged.arrow();
        AS_JS_ITERATOR_TAKE_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_TAKE_HELPER_RESULT.p() = tagged.arrow();
    AS_JS_ITERATOR_TAKE_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_zip_helper_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSIteratorZipHelper {
    _as_js_iterator_zip_helper((*obj).base.ptr())
}

pub unsafe fn _as_js_iterator_zip_helper(ptr: usize) -> *mut *mut JSIteratorZipHelper {
    let tagged = unchecked_cast::<Tagged<JSIteratorZipHelper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ITERATOR_ZIP_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_ZIP_HELPER_RESULT.p() = tagged.arrow();
        AS_JS_ITERATOR_ZIP_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_ZIP_HELPER_RESULT.p() = tagged.arrow();
    AS_JS_ITERATOR_ZIP_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_zip_keyed_helper_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSIteratorZipKeyedHelper {
    _as_js_iterator_zip_keyed_helper((*obj).base.ptr())
}

pub unsafe fn _as_js_iterator_zip_keyed_helper(ptr: usize) -> *mut *mut JSIteratorZipKeyedHelper {
    let tagged = unchecked_cast::<Tagged<JSIteratorZipKeyedHelper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT.p() = tagged.arrow();
        AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT.p() = tagged.arrow();
    AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT.p()
}

pub unsafe fn _as_js_list_format_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSListFormat {
    _as_js_list_format((*obj).base.ptr())
}

pub unsafe fn _as_js_list_format(ptr: usize) -> *mut *mut JSListFormat {
    let tagged = unchecked_cast::<Tagged<JSListFormat>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_LIST_FORMAT_RESULT_GUARD.begin() {
        *AS_JS_LIST_FORMAT_RESULT.p() = tagged.arrow();
        AS_JS_LIST_FORMAT_RESULT_GUARD.end();
    }
    *AS_JS_LIST_FORMAT_RESULT.p() = tagged.arrow();
    AS_JS_LIST_FORMAT_RESULT.p()
}

pub unsafe fn _as_js_locale_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSLocale {
    _as_js_locale((*obj).base.ptr())
}

pub unsafe fn _as_js_locale(ptr: usize) -> *mut *mut JSLocale {
    let tagged = unchecked_cast::<Tagged<JSLocale>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_LOCALE_RESULT_GUARD.begin() {
        *AS_JS_LOCALE_RESULT.p() = tagged.arrow();
        AS_JS_LOCALE_RESULT_GUARD.end();
    }
    *AS_JS_LOCALE_RESULT.p() = tagged.arrow();
    AS_JS_LOCALE_RESULT.p()
}

pub unsafe fn _as_js_map_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSMap { _as_js_map((*obj).base.ptr()) }

pub unsafe fn _as_js_map(ptr: usize) -> *mut *mut JSMap {
    let tagged = unchecked_cast::<Tagged<JSMap>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_MAP_RESULT_GUARD.begin() {
        *AS_JS_MAP_RESULT.p() = tagged.arrow();
        AS_JS_MAP_RESULT_GUARD.end();
    }
    *AS_JS_MAP_RESULT.p() = tagged.arrow();
    AS_JS_MAP_RESULT.p()
}

pub unsafe fn _as_js_map_iterator_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSMapIterator {
    _as_js_map_iterator((*obj).base.ptr())
}

pub unsafe fn _as_js_map_iterator(ptr: usize) -> *mut *mut JSMapIterator {
    let tagged = unchecked_cast::<Tagged<JSMapIterator>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_MAP_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_MAP_ITERATOR_RESULT.p() = tagged.arrow();
        AS_JS_MAP_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_MAP_ITERATOR_RESULT.p() = tagged.arrow();
    AS_JS_MAP_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_message_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSMessageObject {
    _as_js_message_object((*obj).base.ptr())
}

pub unsafe fn _as_js_message_object(ptr: usize) -> *mut *mut JSMessageObject {
    let tagged = unchecked_cast::<Tagged<JSMessageObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_MESSAGE_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_MESSAGE_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_MESSAGE_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_MESSAGE_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_MESSAGE_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_module_namespace_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSModuleNamespace {
    _as_js_module_namespace((*obj).base.ptr())
}

pub unsafe fn _as_js_module_namespace(ptr: usize) -> *mut *mut JSModuleNamespace {
    let tagged = unchecked_cast::<Tagged<JSModuleNamespace>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_MODULE_NAMESPACE_RESULT_GUARD.begin() {
        *AS_JS_MODULE_NAMESPACE_RESULT.p() = tagged.arrow();
        AS_JS_MODULE_NAMESPACE_RESULT_GUARD.end();
    }
    *AS_JS_MODULE_NAMESPACE_RESULT.p() = tagged.arrow();
    AS_JS_MODULE_NAMESPACE_RESULT.p()
}

pub unsafe fn _as_js_number_format_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSNumberFormat {
    _as_js_number_format((*obj).base.ptr())
}

pub unsafe fn _as_js_number_format(ptr: usize) -> *mut *mut JSNumberFormat {
    let tagged = unchecked_cast::<Tagged<JSNumberFormat>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_NUMBER_FORMAT_RESULT_GUARD.begin() {
        *AS_JS_NUMBER_FORMAT_RESULT.p() = tagged.arrow();
        AS_JS_NUMBER_FORMAT_RESULT_GUARD.end();
    }
    *AS_JS_NUMBER_FORMAT_RESULT.p() = tagged.arrow();
    AS_JS_NUMBER_FORMAT_RESULT.p()
}

pub unsafe fn _as_js_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSObject {
    _as_js_object((*obj).base.ptr())
}

pub unsafe fn _as_js_object(ptr: usize) -> *mut *mut JSObject {
    let tagged = unchecked_cast::<Tagged<JSObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_object_with_embedder_slots_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSObjectWithEmbedderSlots {
    _as_js_object_with_embedder_slots((*obj).base.ptr())
}

pub unsafe fn _as_js_object_with_embedder_slots(ptr: usize) -> *mut *mut JSObjectWithEmbedderSlots {
    let tagged = unchecked_cast::<Tagged<JSObjectWithEmbedderSlots>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD.begin() {
        *AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p() = tagged.arrow();
        AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD.end();
    }
    *AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p() = tagged.arrow();
    AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p()
}

pub unsafe fn _as_js_plural_rules_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSPluralRules {
    _as_js_plural_rules((*obj).base.ptr())
}

pub unsafe fn _as_js_plural_rules(ptr: usize) -> *mut *mut JSPluralRules {
    let tagged = unchecked_cast::<Tagged<JSPluralRules>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_PLURAL_RULES_RESULT_GUARD.begin() {
        *AS_JS_PLURAL_RULES_RESULT.p() = tagged.arrow();
        AS_JS_PLURAL_RULES_RESULT_GUARD.end();
    }
    *AS_JS_PLURAL_RULES_RESULT.p() = tagged.arrow();
    AS_JS_PLURAL_RULES_RESULT.p()
}

pub unsafe fn _as_js_primitive_wrapper_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSPrimitiveWrapper {
    _as_js_primitive_wrapper((*obj).base.ptr())
}

pub unsafe fn _as_js_primitive_wrapper(ptr: usize) -> *mut *mut JSPrimitiveWrapper {
    let tagged = unchecked_cast::<Tagged<JSPrimitiveWrapper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_PRIMITIVE_WRAPPER_RESULT_GUARD.begin() {
        *AS_JS_PRIMITIVE_WRAPPER_RESULT.p() = tagged.arrow();
        AS_JS_PRIMITIVE_WRAPPER_RESULT_GUARD.end();
    }
    *AS_JS_PRIMITIVE_WRAPPER_RESULT.p() = tagged.arrow();
    AS_JS_PRIMITIVE_WRAPPER_RESULT.p()
}

pub unsafe fn _as_js_promise_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSPromise {
    _as_js_promise((*obj).base.ptr())
}

pub unsafe fn _as_js_promise(ptr: usize) -> *mut *mut JSPromise {
    let tagged = unchecked_cast::<Tagged<JSPromise>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_PROMISE_RESULT_GUARD.begin() {
        *AS_JS_PROMISE_RESULT.p() = tagged.arrow();
        AS_JS_PROMISE_RESULT_GUARD.end();
    }
    *AS_JS_PROMISE_RESULT.p() = tagged.arrow();
    AS_JS_PROMISE_RESULT.p()
}

pub unsafe fn _as_js_proxy_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSProxy {
    _as_js_proxy((*obj).base.ptr())
}

pub unsafe fn _as_js_proxy(ptr: usize) -> *mut *mut JSProxy {
    let tagged = unchecked_cast::<Tagged<JSProxy>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_PROXY_RESULT_GUARD.begin() {
        *AS_JS_PROXY_RESULT.p() = tagged.arrow();
        AS_JS_PROXY_RESULT_GUARD.end();
    }
    *AS_JS_PROXY_RESULT.p() = tagged.arrow();
    AS_JS_PROXY_RESULT.p()
}

pub unsafe fn _as_js_rab_gsab_data_view_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSRabGsabDataView {
    _as_js_rab_gsab_data_view((*obj).base.ptr())
}

pub unsafe fn _as_js_rab_gsab_data_view(ptr: usize) -> *mut *mut JSRabGsabDataView {
    let tagged = unchecked_cast::<Tagged<JSRabGsabDataView>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_RAB_GSAB_DATA_VIEW_RESULT_GUARD.begin() {
        *AS_JS_RAB_GSAB_DATA_VIEW_RESULT.p() = tagged.arrow();
        AS_JS_RAB_GSAB_DATA_VIEW_RESULT_GUARD.end();
    }
    *AS_JS_RAB_GSAB_DATA_VIEW_RESULT.p() = tagged.arrow();
    AS_JS_RAB_GSAB_DATA_VIEW_RESULT.p()
}

pub unsafe fn _as_js_raw_json_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSRawJson {
    _as_js_raw_json((*obj).base.ptr())
}

pub unsafe fn _as_js_raw_json(ptr: usize) -> *mut *mut JSRawJson {
    let tagged = unchecked_cast::<Tagged<JSRawJson>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_RAW_JSON_RESULT_GUARD.begin() {
        *AS_JS_RAW_JSON_RESULT.p() = tagged.arrow();
        AS_JS_RAW_JSON_RESULT_GUARD.end();
    }
    *AS_JS_RAW_JSON_RESULT.p() = tagged.arrow();
    AS_JS_RAW_JSON_RESULT.p()
}

pub unsafe fn _as_js_receiver_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSReceiver {
    _as_js_receiver((*obj).base.ptr())
}

pub unsafe fn _as_js_receiver(ptr: usize) -> *mut *mut JSReceiver {
    let tagged = unchecked_cast::<Tagged<JSReceiver>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_RECEIVER_RESULT_GUARD.begin() {
        *AS_JS_RECEIVER_RESULT.p() = tagged.arrow();
        AS_JS_RECEIVER_RESULT_GUARD.end();
    }
    *AS_JS_RECEIVER_RESULT.p() = tagged.arrow();
    AS_JS_RECEIVER_RESULT.p()
}

pub unsafe fn _as_js_regexp_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSRegExp {
    _as_js_regexp((*obj).base.ptr())
}

pub unsafe fn _as_js_regexp(ptr: usize) -> *mut *mut JSRegExp {
    let tagged = unchecked_cast::<Tagged<JSRegExp>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_REGEXP_RESULT_GUARD.begin() {
        *AS_JS_REGEXP_RESULT.p() = tagged.arrow();
        AS_JS_REGEXP_RESULT_GUARD.end();
    }
    *AS_JS_REGEXP_RESULT.p() = tagged.arrow();
    AS_JS_REGEXP_RESULT.p()
}

pub unsafe fn _as_js_regexp_string_iterator_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSRegExpStringIterator {
    _as_js_regexp_string_iterator((*obj).base.ptr())
}

pub unsafe fn _as_js_regexp_string_iterator(ptr: usize) -> *mut *mut JSRegExpStringIterator {
    let tagged = unchecked_cast::<Tagged<JSRegExpStringIterator>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_REGEXP_STRING_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_REGEXP_STRING_ITERATOR_RESULT.p() = tagged.arrow();
        AS_JS_REGEXP_STRING_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_REGEXP_STRING_ITERATOR_RESULT.p() = tagged.arrow();
    AS_JS_REGEXP_STRING_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_relative_time_format_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSRelativeTimeFormat {
    _as_js_relative_time_format((*obj).base.ptr())
}

pub unsafe fn _as_js_relative_time_format(ptr: usize) -> *mut *mut JSRelativeTimeFormat {
    let tagged = unchecked_cast::<Tagged<JSRelativeTimeFormat>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_RELATIVE_TIME_FORMAT_RESULT_GUARD.begin() {
        *AS_JS_RELATIVE_TIME_FORMAT_RESULT.p() = tagged.arrow();
        AS_JS_RELATIVE_TIME_FORMAT_RESULT_GUARD.end();
    }
    *AS_JS_RELATIVE_TIME_FORMAT_RESULT.p() = tagged.arrow();
    AS_JS_RELATIVE_TIME_FORMAT_RESULT.p()
}

pub unsafe fn _as_js_segment_data_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSSegmentDataObject {
    _as_js_segment_data_object((*obj).base.ptr())
}

pub unsafe fn _as_js_segment_data_object(ptr: usize) -> *mut *mut JSSegmentDataObject {
    let tagged = unchecked_cast::<Tagged<JSSegmentDataObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_SEGMENT_DATA_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_SEGMENT_DATA_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_SEGMENT_DATA_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_SEGMENT_DATA_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_SEGMENT_DATA_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_segment_data_object_with_is_word_like_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSSegmentDataObjectWithIsWordLike {
    _as_js_segment_data_object_with_is_word_like((*obj).base.ptr())
}

pub unsafe fn _as_js_segment_data_object_with_is_word_like(ptr: usize) -> *mut *mut JSSegmentDataObjectWithIsWordLike {
    let tagged =
        unchecked_cast::<Tagged<JSSegmentDataObjectWithIsWordLike>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT_GUARD.begin() {
        *AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT.p() = tagged.arrow();
        AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT_GUARD.end();
    }
    *AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT.p() = tagged.arrow();
    AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT.p()
}

pub unsafe fn _as_js_segment_iterator_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSSegmentIterator {
    _as_js_segment_iterator((*obj).base.ptr())
}

pub unsafe fn _as_js_segment_iterator(ptr: usize) -> *mut *mut JSSegmentIterator {
    let tagged = unchecked_cast::<Tagged<JSSegmentIterator>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_SEGMENT_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_SEGMENT_ITERATOR_RESULT.p() = tagged.arrow();
        AS_JS_SEGMENT_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_SEGMENT_ITERATOR_RESULT.p() = tagged.arrow();
    AS_JS_SEGMENT_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_segmenter_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSSegmenter {
    _as_js_segmenter((*obj).base.ptr())
}

pub unsafe fn _as_js_segmenter(ptr: usize) -> *mut *mut JSSegmenter {
    let tagged = unchecked_cast::<Tagged<JSSegmenter>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_SEGMENTER_RESULT_GUARD.begin() {
        *AS_JS_SEGMENTER_RESULT.p() = tagged.arrow();
        AS_JS_SEGMENTER_RESULT_GUARD.end();
    }
    *AS_JS_SEGMENTER_RESULT.p() = tagged.arrow();
    AS_JS_SEGMENTER_RESULT.p()
}

pub unsafe fn _as_js_segments_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSSegments {
    _as_js_segments((*obj).base.ptr())
}

pub unsafe fn _as_js_segments(ptr: usize) -> *mut *mut JSSegments {
    let tagged = unchecked_cast::<Tagged<JSSegments>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_SEGMENTS_RESULT_GUARD.begin() {
        *AS_JS_SEGMENTS_RESULT.p() = tagged.arrow();
        AS_JS_SEGMENTS_RESULT_GUARD.end();
    }
    *AS_JS_SEGMENTS_RESULT.p() = tagged.arrow();
    AS_JS_SEGMENTS_RESULT.p()
}

pub unsafe fn _as_js_set_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSSet { _as_js_set((*obj).base.ptr()) }

pub unsafe fn _as_js_set(ptr: usize) -> *mut *mut JSSet {
    let tagged = unchecked_cast::<Tagged<JSSet>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_SET_RESULT_GUARD.begin() {
        *AS_JS_SET_RESULT.p() = tagged.arrow();
        AS_JS_SET_RESULT_GUARD.end();
    }
    *AS_JS_SET_RESULT.p() = tagged.arrow();
    AS_JS_SET_RESULT.p()
}

pub unsafe fn _as_js_set_iterator_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSSetIterator {
    _as_js_set_iterator((*obj).base.ptr())
}

pub unsafe fn _as_js_set_iterator(ptr: usize) -> *mut *mut JSSetIterator {
    let tagged = unchecked_cast::<Tagged<JSSetIterator>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_SET_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_SET_ITERATOR_RESULT.p() = tagged.arrow();
        AS_JS_SET_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_SET_ITERATOR_RESULT.p() = tagged.arrow();
    AS_JS_SET_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_shadow_realm_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSShadowRealm {
    _as_js_shadow_realm((*obj).base.ptr())
}

pub unsafe fn _as_js_shadow_realm(ptr: usize) -> *mut *mut JSShadowRealm {
    let tagged = unchecked_cast::<Tagged<JSShadowRealm>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_SHADOW_REALM_RESULT_GUARD.begin() {
        *AS_JS_SHADOW_REALM_RESULT.p() = tagged.arrow();
        AS_JS_SHADOW_REALM_RESULT_GUARD.end();
    }
    *AS_JS_SHADOW_REALM_RESULT.p() = tagged.arrow();
    AS_JS_SHADOW_REALM_RESULT.p()
}

pub unsafe fn _as_js_special_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSSpecialObject {
    _as_js_special_object((*obj).base.ptr())
}

pub unsafe fn _as_js_special_object(ptr: usize) -> *mut *mut JSSpecialObject {
    let tagged = unchecked_cast::<Tagged<JSSpecialObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_SPECIAL_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_SPECIAL_OBJECT_RESULT.p() = tagged.arrow();
        AS_JS_SPECIAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_SPECIAL_OBJECT_RESULT.p() = tagged.arrow();
    AS_JS_SPECIAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_string_iterator_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSStringIterator {
    _as_js_string_iterator((*obj).base.ptr())
}

pub unsafe fn _as_js_string_iterator(ptr: usize) -> *mut *mut JSStringIterator {
    let tagged = unchecked_cast::<Tagged<JSStringIterator>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_STRING_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_STRING_ITERATOR_RESULT.p() = tagged.arrow();
        AS_JS_STRING_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_STRING_ITERATOR_RESULT.p() = tagged.arrow();
    AS_JS_STRING_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_sync_disposable_stack_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSSyncDisposableStack {
    _as_js_sync_disposable_stack((*obj).base.ptr())
}

pub unsafe fn _as_js_sync_disposable_stack(ptr: usize) -> *mut *mut JSSyncDisposableStack {
    let tagged = unchecked_cast::<Tagged<JSSyncDisposableStack>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_SYNC_DISPOSABLE_STACK_RESULT_GUARD.begin() {
        *AS_JS_SYNC_DISPOSABLE_STACK_RESULT.p() = tagged.arrow();
        AS_JS_SYNC_DISPOSABLE_STACK_RESULT_GUARD.end();
    }
    *AS_JS_SYNC_DISPOSABLE_STACK_RESULT.p() = tagged.arrow();
    AS_JS_SYNC_DISPOSABLE_STACK_RESULT.p()
}

pub unsafe fn _as_js_temporal_duration_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSTemporalDuration {
    _as_js_temporal_duration((*obj).base.ptr())
}

pub unsafe fn _as_js_temporal_duration(ptr: usize) -> *mut *mut JSTemporalDuration {
    let tagged = unchecked_cast::<Tagged<JSTemporalDuration>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_TEMPORAL_DURATION_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_DURATION_RESULT.p() = tagged.arrow();
        AS_JS_TEMPORAL_DURATION_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_DURATION_RESULT.p() = tagged.arrow();
    AS_JS_TEMPORAL_DURATION_RESULT.p()
}

pub unsafe fn _as_js_temporal_instant_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSTemporalInstant {
    _as_js_temporal_instant((*obj).base.ptr())
}

pub unsafe fn _as_js_temporal_instant(ptr: usize) -> *mut *mut JSTemporalInstant {
    let tagged = unchecked_cast::<Tagged<JSTemporalInstant>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_TEMPORAL_INSTANT_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_INSTANT_RESULT.p() = tagged.arrow();
        AS_JS_TEMPORAL_INSTANT_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_INSTANT_RESULT.p() = tagged.arrow();
    AS_JS_TEMPORAL_INSTANT_RESULT.p()
}

pub unsafe fn _as_js_temporal_plain_date_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSTemporalPlainDate {
    _as_js_temporal_plain_date((*obj).base.ptr())
}

pub unsafe fn _as_js_temporal_plain_date(ptr: usize) -> *mut *mut JSTemporalPlainDate {
    let tagged = unchecked_cast::<Tagged<JSTemporalPlainDate>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_TEMPORAL_PLAIN_DATE_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_PLAIN_DATE_RESULT.p() = tagged.arrow();
        AS_JS_TEMPORAL_PLAIN_DATE_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_PLAIN_DATE_RESULT.p() = tagged.arrow();
    AS_JS_TEMPORAL_PLAIN_DATE_RESULT.p()
}

pub unsafe fn _as_js_temporal_plain_date_time_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSTemporalPlainDateTime {
    _as_js_temporal_plain_date_time((*obj).base.ptr())
}

pub unsafe fn _as_js_temporal_plain_date_time(ptr: usize) -> *mut *mut JSTemporalPlainDateTime {
    let tagged = unchecked_cast::<Tagged<JSTemporalPlainDateTime>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT.p() = tagged.arrow();
        AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT.p() = tagged.arrow();
    AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT.p()
}

pub unsafe fn _as_js_temporal_plain_month_day_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSTemporalPlainMonthDay {
    _as_js_temporal_plain_month_day((*obj).base.ptr())
}

pub unsafe fn _as_js_temporal_plain_month_day(ptr: usize) -> *mut *mut JSTemporalPlainMonthDay {
    let tagged = unchecked_cast::<Tagged<JSTemporalPlainMonthDay>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT.p() = tagged.arrow();
        AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT.p() = tagged.arrow();
    AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT.p()
}

pub unsafe fn _as_js_temporal_plain_time_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSTemporalPlainTime {
    _as_js_temporal_plain_time((*obj).base.ptr())
}

pub unsafe fn _as_js_temporal_plain_time(ptr: usize) -> *mut *mut JSTemporalPlainTime {
    let tagged = unchecked_cast::<Tagged<JSTemporalPlainTime>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_TEMPORAL_PLAIN_TIME_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_PLAIN_TIME_RESULT.p() = tagged.arrow();
        AS_JS_TEMPORAL_PLAIN_TIME_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_PLAIN_TIME_RESULT.p() = tagged.arrow();
    AS_JS_TEMPORAL_PLAIN_TIME_RESULT.p()
}

pub unsafe fn _as_js_temporal_plain_year_month_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSTemporalPlainYearMonth {
    _as_js_temporal_plain_year_month((*obj).base.ptr())
}

pub unsafe fn _as_js_temporal_plain_year_month(ptr: usize) -> *mut *mut JSTemporalPlainYearMonth {
    let tagged = unchecked_cast::<Tagged<JSTemporalPlainYearMonth>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT.p() = tagged.arrow();
        AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT.p() = tagged.arrow();
    AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT.p()
}

pub unsafe fn _as_js_temporal_zoned_date_time_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSTemporalZonedDateTime {
    _as_js_temporal_zoned_date_time((*obj).base.ptr())
}

pub unsafe fn _as_js_temporal_zoned_date_time(ptr: usize) -> *mut *mut JSTemporalZonedDateTime {
    let tagged = unchecked_cast::<Tagged<JSTemporalZonedDateTime>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT.p() = tagged.arrow();
        AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT.p() = tagged.arrow();
    AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT.p()
}

pub unsafe fn _as_js_typed_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSTypedArray {
    _as_js_typed_array((*obj).base.ptr())
}

pub unsafe fn _as_js_typed_array(ptr: usize) -> *mut *mut JSTypedArray {
    let tagged = unchecked_cast::<Tagged<JSTypedArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_TYPED_ARRAY_RESULT_GUARD.begin() {
        *AS_JS_TYPED_ARRAY_RESULT.p() = tagged.arrow();
        AS_JS_TYPED_ARRAY_RESULT_GUARD.end();
    }
    *AS_JS_TYPED_ARRAY_RESULT.p() = tagged.arrow();
    AS_JS_TYPED_ARRAY_RESULT.p()
}

pub unsafe fn _as_jsv8_break_iterator_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSV8BreakIterator {
    _as_jsv8_break_iterator((*obj).base.ptr())
}

pub unsafe fn _as_jsv8_break_iterator(ptr: usize) -> *mut *mut JSV8BreakIterator {
    let tagged = unchecked_cast::<Tagged<JSV8BreakIterator>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JSV8_BREAK_ITERATOR_RESULT_GUARD.begin() {
        *AS_JSV8_BREAK_ITERATOR_RESULT.p() = tagged.arrow();
        AS_JSV8_BREAK_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JSV8_BREAK_ITERATOR_RESULT.p() = tagged.arrow();
    AS_JSV8_BREAK_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_valid_iterator_wrapper_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut JSValidIteratorWrapper {
    _as_js_valid_iterator_wrapper((*obj).base.ptr())
}

pub unsafe fn _as_js_valid_iterator_wrapper(ptr: usize) -> *mut *mut JSValidIteratorWrapper {
    let tagged = unchecked_cast::<Tagged<JSValidIteratorWrapper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_VALID_ITERATOR_WRAPPER_RESULT_GUARD.begin() {
        *AS_JS_VALID_ITERATOR_WRAPPER_RESULT.p() = tagged.arrow();
        AS_JS_VALID_ITERATOR_WRAPPER_RESULT_GUARD.end();
    }
    *AS_JS_VALID_ITERATOR_WRAPPER_RESULT.p() = tagged.arrow();
    AS_JS_VALID_ITERATOR_WRAPPER_RESULT.p()
}

pub unsafe fn _as_js_weak_collection_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSWeakCollection {
    _as_js_weak_collection((*obj).base.ptr())
}

pub unsafe fn _as_js_weak_collection(ptr: usize) -> *mut *mut JSWeakCollection {
    let tagged = unchecked_cast::<Tagged<JSWeakCollection>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_WEAK_COLLECTION_RESULT_GUARD.begin() {
        *AS_JS_WEAK_COLLECTION_RESULT.p() = tagged.arrow();
        AS_JS_WEAK_COLLECTION_RESULT_GUARD.end();
    }
    *AS_JS_WEAK_COLLECTION_RESULT.p() = tagged.arrow();
    AS_JS_WEAK_COLLECTION_RESULT.p()
}

pub unsafe fn _as_js_weak_map_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSWeakMap {
    _as_js_weak_map((*obj).base.ptr())
}

pub unsafe fn _as_js_weak_map(ptr: usize) -> *mut *mut JSWeakMap {
    let tagged = unchecked_cast::<Tagged<JSWeakMap>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_WEAK_MAP_RESULT_GUARD.begin() {
        *AS_JS_WEAK_MAP_RESULT.p() = tagged.arrow();
        AS_JS_WEAK_MAP_RESULT_GUARD.end();
    }
    *AS_JS_WEAK_MAP_RESULT.p() = tagged.arrow();
    AS_JS_WEAK_MAP_RESULT.p()
}

pub unsafe fn _as_js_weak_ref_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSWeakRef {
    _as_js_weak_ref((*obj).base.ptr())
}

pub unsafe fn _as_js_weak_ref(ptr: usize) -> *mut *mut JSWeakRef {
    let tagged = unchecked_cast::<Tagged<JSWeakRef>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_WEAK_REF_RESULT_GUARD.begin() {
        *AS_JS_WEAK_REF_RESULT.p() = tagged.arrow();
        AS_JS_WEAK_REF_RESULT_GUARD.end();
    }
    *AS_JS_WEAK_REF_RESULT.p() = tagged.arrow();
    AS_JS_WEAK_REF_RESULT.p()
}

pub unsafe fn _as_js_weak_set_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSWeakSet {
    _as_js_weak_set((*obj).base.ptr())
}

pub unsafe fn _as_js_weak_set(ptr: usize) -> *mut *mut JSWeakSet {
    let tagged = unchecked_cast::<Tagged<JSWeakSet>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_WEAK_SET_RESULT_GUARD.begin() {
        *AS_JS_WEAK_SET_RESULT.p() = tagged.arrow();
        AS_JS_WEAK_SET_RESULT_GUARD.end();
    }
    *AS_JS_WEAK_SET_RESULT.p() = tagged.arrow();
    AS_JS_WEAK_SET_RESULT.p()
}

pub unsafe fn _as_js_wrapped_function_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut JSWrappedFunction {
    _as_js_wrapped_function((*obj).base.ptr())
}

pub unsafe fn _as_js_wrapped_function(ptr: usize) -> *mut *mut JSWrappedFunction {
    let tagged = unchecked_cast::<Tagged<JSWrappedFunction>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_JS_WRAPPED_FUNCTION_RESULT_GUARD.begin() {
        *AS_JS_WRAPPED_FUNCTION_RESULT.p() = tagged.arrow();
        AS_JS_WRAPPED_FUNCTION_RESULT_GUARD.end();
    }
    *AS_JS_WRAPPED_FUNCTION_RESULT.p() = tagged.arrow();
    AS_JS_WRAPPED_FUNCTION_RESULT.p()
}

pub unsafe fn _as_load_handler_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut LoadHandler {
    _as_load_handler((*obj).base.ptr())
}

pub unsafe fn _as_load_handler(ptr: usize) -> *mut *mut LoadHandler {
    let tagged = unchecked_cast::<Tagged<LoadHandler>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_LOAD_HANDLER_RESULT_GUARD.begin() {
        *AS_LOAD_HANDLER_RESULT.p() = tagged.arrow();
        AS_LOAD_HANDLER_RESULT_GUARD.end();
    }
    *AS_LOAD_HANDLER_RESULT.p() = tagged.arrow();
    AS_LOAD_HANDLER_RESULT.p()
}

pub unsafe fn _as_map_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Map { _as_map((*obj).base.ptr()) }

pub unsafe fn _as_map(ptr: usize) -> *mut *mut Map {
    let tagged = unchecked_cast::<Tagged<Map>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_MAP_RESULT_GUARD.begin() {
        *AS_MAP_RESULT.p() = tagged.arrow();
        AS_MAP_RESULT_GUARD.end();
    }
    *AS_MAP_RESULT.p() = tagged.arrow();
    AS_MAP_RESULT.p()
}

pub unsafe fn _as_mega_dom_handler_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut MegaDomHandler {
    _as_mega_dom_handler((*obj).base.ptr())
}

pub unsafe fn _as_mega_dom_handler(ptr: usize) -> *mut *mut MegaDomHandler {
    let tagged = unchecked_cast::<Tagged<MegaDomHandler>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_MEGA_DOM_HANDLER_RESULT_GUARD.begin() {
        *AS_MEGA_DOM_HANDLER_RESULT.p() = tagged.arrow();
        AS_MEGA_DOM_HANDLER_RESULT_GUARD.end();
    }
    *AS_MEGA_DOM_HANDLER_RESULT.p() = tagged.arrow();
    AS_MEGA_DOM_HANDLER_RESULT.p()
}

pub unsafe fn _as_microtask_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Microtask {
    _as_microtask((*obj).base.ptr())
}

pub unsafe fn _as_microtask(ptr: usize) -> *mut *mut Microtask {
    let tagged = unchecked_cast::<Tagged<Microtask>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_MICROTASK_RESULT_GUARD.begin() {
        *AS_MICROTASK_RESULT.p() = tagged.arrow();
        AS_MICROTASK_RESULT_GUARD.end();
    }
    *AS_MICROTASK_RESULT.p() = tagged.arrow();
    AS_MICROTASK_RESULT.p()
}

pub unsafe fn _as_module_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Module { _as_module((*obj).base.ptr()) }

pub unsafe fn _as_module(ptr: usize) -> *mut *mut Module {
    let tagged = unchecked_cast::<Tagged<Module>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_MODULE_RESULT_GUARD.begin() {
        *AS_MODULE_RESULT.p() = tagged.arrow();
        AS_MODULE_RESULT_GUARD.end();
    }
    *AS_MODULE_RESULT.p() = tagged.arrow();
    AS_MODULE_RESULT.p()
}

pub unsafe fn _as_name_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Name { _as_name((*obj).base.ptr()) }

pub unsafe fn _as_name(ptr: usize) -> *mut *mut Name {
    let tagged = unchecked_cast::<Tagged<Name>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_NAME_RESULT_GUARD.begin() {
        *AS_NAME_RESULT.p() = tagged.arrow();
        AS_NAME_RESULT_GUARD.end();
    }
    *AS_NAME_RESULT.p() = tagged.arrow();
    AS_NAME_RESULT.p()
}

pub unsafe fn _as_name_dictionary_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut NameDictionary {
    _as_name_dictionary((*obj).base.ptr())
}

pub unsafe fn _as_name_dictionary(ptr: usize) -> *mut *mut NameDictionary {
    let tagged = unchecked_cast::<Tagged<NameDictionary>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_NAME_DICTIONARY_RESULT_GUARD.begin() {
        *AS_NAME_DICTIONARY_RESULT.p() = tagged.arrow();
        AS_NAME_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_NAME_DICTIONARY_RESULT.p() = tagged.arrow();
    AS_NAME_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_name_to_index_hash_table_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut NameToIndexHashTable {
    _as_name_to_index_hash_table((*obj).base.ptr())
}

pub unsafe fn _as_name_to_index_hash_table(ptr: usize) -> *mut *mut NameToIndexHashTable {
    let tagged = unchecked_cast::<Tagged<NameToIndexHashTable>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_NAME_TO_INDEX_HASH_TABLE_RESULT_GUARD.begin() {
        *AS_NAME_TO_INDEX_HASH_TABLE_RESULT.p() = tagged.arrow();
        AS_NAME_TO_INDEX_HASH_TABLE_RESULT_GUARD.end();
    }
    *AS_NAME_TO_INDEX_HASH_TABLE_RESULT.p() = tagged.arrow();
    AS_NAME_TO_INDEX_HASH_TABLE_RESULT.p()
}

pub unsafe fn _as_native_context_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut NativeContext {
    _as_native_context((*obj).base.ptr())
}

pub unsafe fn _as_native_context(ptr: usize) -> *mut *mut NativeContext {
    let tagged = unchecked_cast::<Tagged<NativeContext>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_NATIVE_CONTEXT_RESULT_GUARD.begin() {
        *AS_NATIVE_CONTEXT_RESULT.p() = tagged.arrow();
        AS_NATIVE_CONTEXT_RESULT_GUARD.end();
    }
    *AS_NATIVE_CONTEXT_RESULT.p() = tagged.arrow();
    AS_NATIVE_CONTEXT_RESULT.p()
}

pub unsafe fn _as_normalized_map_cache_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut NormalizedMapCache {
    _as_normalized_map_cache((*obj).base.ptr())
}

pub unsafe fn _as_normalized_map_cache(ptr: usize) -> *mut *mut NormalizedMapCache {
    let tagged = unchecked_cast::<Tagged<NormalizedMapCache>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_NORMALIZED_MAP_CACHE_RESULT_GUARD.begin() {
        *AS_NORMALIZED_MAP_CACHE_RESULT.p() = tagged.arrow();
        AS_NORMALIZED_MAP_CACHE_RESULT_GUARD.end();
    }
    *AS_NORMALIZED_MAP_CACHE_RESULT.p() = tagged.arrow();
    AS_NORMALIZED_MAP_CACHE_RESULT.p()
}

pub unsafe fn _as_number_dictionary_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut NumberDictionary {
    _as_number_dictionary((*obj).base.ptr())
}

pub unsafe fn _as_number_dictionary(ptr: usize) -> *mut *mut NumberDictionary {
    let tagged = unchecked_cast::<Tagged<NumberDictionary>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_NUMBER_DICTIONARY_RESULT_GUARD.begin() {
        *AS_NUMBER_DICTIONARY_RESULT.p() = tagged.arrow();
        AS_NUMBER_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_NUMBER_DICTIONARY_RESULT.p() = tagged.arrow();
    AS_NUMBER_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_object_boilerplate_description_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut ObjectBoilerplateDescription {
    _as_object_boilerplate_description((*obj).base.ptr())
}

pub unsafe fn _as_object_boilerplate_description(ptr: usize) -> *mut *mut ObjectBoilerplateDescription {
    let tagged = unchecked_cast::<Tagged<ObjectBoilerplateDescription>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT_GUARD.begin() {
        *AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT.p() = tagged.arrow();
        AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT_GUARD.end();
    }
    *AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT.p() = tagged.arrow();
    AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT.p()
}

pub unsafe fn _as_object_hash_set_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ObjectHashSet {
    _as_object_hash_set((*obj).base.ptr())
}

pub unsafe fn _as_object_hash_set(ptr: usize) -> *mut *mut ObjectHashSet {
    let tagged = unchecked_cast::<Tagged<ObjectHashSet>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_OBJECT_HASH_SET_RESULT_GUARD.begin() {
        *AS_OBJECT_HASH_SET_RESULT.p() = tagged.arrow();
        AS_OBJECT_HASH_SET_RESULT_GUARD.end();
    }
    *AS_OBJECT_HASH_SET_RESULT.p() = tagged.arrow();
    AS_OBJECT_HASH_SET_RESULT.p()
}

pub unsafe fn _as_object_hash_table_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ObjectHashTable {
    _as_object_hash_table((*obj).base.ptr())
}

pub unsafe fn _as_object_hash_table(ptr: usize) -> *mut *mut ObjectHashTable {
    let tagged = unchecked_cast::<Tagged<ObjectHashTable>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_OBJECT_HASH_TABLE_RESULT_GUARD.begin() {
        *AS_OBJECT_HASH_TABLE_RESULT.p() = tagged.arrow();
        AS_OBJECT_HASH_TABLE_RESULT_GUARD.end();
    }
    *AS_OBJECT_HASH_TABLE_RESULT.p() = tagged.arrow();
    AS_OBJECT_HASH_TABLE_RESULT.p()
}

pub unsafe fn _as_object_template_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ObjectTemplateInfo {
    _as_object_template_info((*obj).base.ptr())
}

pub unsafe fn _as_object_template_info(ptr: usize) -> *mut *mut ObjectTemplateInfo {
    let tagged = unchecked_cast::<Tagged<ObjectTemplateInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_OBJECT_TEMPLATE_INFO_RESULT_GUARD.begin() {
        *AS_OBJECT_TEMPLATE_INFO_RESULT.p() = tagged.arrow();
        AS_OBJECT_TEMPLATE_INFO_RESULT_GUARD.end();
    }
    *AS_OBJECT_TEMPLATE_INFO_RESULT.p() = tagged.arrow();
    AS_OBJECT_TEMPLATE_INFO_RESULT.p()
}

pub unsafe fn _as_object_two_hash_table_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ObjectTwoHashTable {
    _as_object_two_hash_table((*obj).base.ptr())
}

pub unsafe fn _as_object_two_hash_table(ptr: usize) -> *mut *mut ObjectTwoHashTable {
    let tagged = unchecked_cast::<Tagged<ObjectTwoHashTable>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_OBJECT_TWO_HASH_TABLE_RESULT_GUARD.begin() {
        *AS_OBJECT_TWO_HASH_TABLE_RESULT.p() = tagged.arrow();
        AS_OBJECT_TWO_HASH_TABLE_RESULT_GUARD.end();
    }
    *AS_OBJECT_TWO_HASH_TABLE_RESULT.p() = tagged.arrow();
    AS_OBJECT_TWO_HASH_TABLE_RESULT.p()
}

pub unsafe fn _as_oddball_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Oddball {
    _as_oddball((*obj).base.ptr())
}

pub unsafe fn _as_oddball(ptr: usize) -> *mut *mut Oddball {
    let tagged = unchecked_cast::<Tagged<Oddball>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_ODDBALL_RESULT_GUARD.begin() {
        *AS_ODDBALL_RESULT.p() = tagged.arrow();
        AS_ODDBALL_RESULT_GUARD.end();
    }
    *AS_ODDBALL_RESULT.p() = tagged.arrow();
    AS_ODDBALL_RESULT.p()
}

pub unsafe fn _as_on_heap_basic_block_profiler_data_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut OnHeapBasicBlockProfilerData {
    _as_on_heap_basic_block_profiler_data((*obj).base.ptr())
}

pub unsafe fn _as_on_heap_basic_block_profiler_data(ptr: usize) -> *mut *mut OnHeapBasicBlockProfilerData {
    let tagged = unchecked_cast::<Tagged<OnHeapBasicBlockProfilerData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT_GUARD.begin() {
        *AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT.p() = tagged.arrow();
        AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT_GUARD.end();
    }
    *AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT.p() = tagged.arrow();
    AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT.p()
}

pub unsafe fn _as_ordered_hash_map_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut OrderedHashMap {
    _as_ordered_hash_map((*obj).base.ptr())
}

pub unsafe fn _as_ordered_hash_map(ptr: usize) -> *mut *mut OrderedHashMap {
    let tagged = unchecked_cast::<Tagged<OrderedHashMap>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_ORDERED_HASH_MAP_RESULT_GUARD.begin() {
        *AS_ORDERED_HASH_MAP_RESULT.p() = tagged.arrow();
        AS_ORDERED_HASH_MAP_RESULT_GUARD.end();
    }
    *AS_ORDERED_HASH_MAP_RESULT.p() = tagged.arrow();
    AS_ORDERED_HASH_MAP_RESULT.p()
}

pub unsafe fn _as_ordered_hash_set_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut OrderedHashSet {
    _as_ordered_hash_set((*obj).base.ptr())
}

pub unsafe fn _as_ordered_hash_set(ptr: usize) -> *mut *mut OrderedHashSet {
    let tagged = unchecked_cast::<Tagged<OrderedHashSet>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_ORDERED_HASH_SET_RESULT_GUARD.begin() {
        *AS_ORDERED_HASH_SET_RESULT.p() = tagged.arrow();
        AS_ORDERED_HASH_SET_RESULT_GUARD.end();
    }
    *AS_ORDERED_HASH_SET_RESULT.p() = tagged.arrow();
    AS_ORDERED_HASH_SET_RESULT.p()
}

pub unsafe fn _as_ordered_name_dictionary_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut OrderedNameDictionary {
    _as_ordered_name_dictionary((*obj).base.ptr())
}

pub unsafe fn _as_ordered_name_dictionary(ptr: usize) -> *mut *mut OrderedNameDictionary {
    let tagged = unchecked_cast::<Tagged<OrderedNameDictionary>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_ORDERED_NAME_DICTIONARY_RESULT_GUARD.begin() {
        *AS_ORDERED_NAME_DICTIONARY_RESULT.p() = tagged.arrow();
        AS_ORDERED_NAME_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_ORDERED_NAME_DICTIONARY_RESULT.p() = tagged.arrow();
    AS_ORDERED_NAME_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_preparse_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut PreparseData {
    _as_preparse_data((*obj).base.ptr())
}

pub unsafe fn _as_preparse_data(ptr: usize) -> *mut *mut PreparseData {
    let tagged = unchecked_cast::<Tagged<PreparseData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_PREPARSE_DATA_RESULT_GUARD.begin() {
        *AS_PREPARSE_DATA_RESULT.p() = tagged.arrow();
        AS_PREPARSE_DATA_RESULT_GUARD.end();
    }
    *AS_PREPARSE_DATA_RESULT.p() = tagged.arrow();
    AS_PREPARSE_DATA_RESULT.p()
}

pub unsafe fn _as_primitive_heap_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut PrimitiveHeapObject {
    _as_primitive_heap_object((*obj).base.ptr())
}

pub unsafe fn _as_primitive_heap_object(ptr: usize) -> *mut *mut PrimitiveHeapObject {
    let tagged = unchecked_cast::<Tagged<PrimitiveHeapObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_PRIMITIVE_HEAP_OBJECT_RESULT_GUARD.begin() {
        *AS_PRIMITIVE_HEAP_OBJECT_RESULT.p() = tagged.arrow();
        AS_PRIMITIVE_HEAP_OBJECT_RESULT_GUARD.end();
    }
    *AS_PRIMITIVE_HEAP_OBJECT_RESULT.p() = tagged.arrow();
    AS_PRIMITIVE_HEAP_OBJECT_RESULT.p()
}

pub unsafe fn _as_promise_reaction_job_task_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut PromiseReactionJobTask {
    _as_promise_reaction_job_task((*obj).base.ptr())
}

pub unsafe fn _as_promise_reaction_job_task(ptr: usize) -> *mut *mut PromiseReactionJobTask {
    let tagged = unchecked_cast::<Tagged<PromiseReactionJobTask>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_PROMISE_REACTION_JOB_TASK_RESULT_GUARD.begin() {
        *AS_PROMISE_REACTION_JOB_TASK_RESULT.p() = tagged.arrow();
        AS_PROMISE_REACTION_JOB_TASK_RESULT_GUARD.end();
    }
    *AS_PROMISE_REACTION_JOB_TASK_RESULT.p() = tagged.arrow();
    AS_PROMISE_REACTION_JOB_TASK_RESULT.p()
}

pub unsafe fn _as_property_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut PropertyArray {
    _as_property_array((*obj).base.ptr())
}

pub unsafe fn _as_property_array(ptr: usize) -> *mut *mut PropertyArray {
    let tagged = unchecked_cast::<Tagged<PropertyArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_PROPERTY_ARRAY_RESULT_GUARD.begin() {
        *AS_PROPERTY_ARRAY_RESULT.p() = tagged.arrow();
        AS_PROPERTY_ARRAY_RESULT_GUARD.end();
    }
    *AS_PROPERTY_ARRAY_RESULT.p() = tagged.arrow();
    AS_PROPERTY_ARRAY_RESULT.p()
}

pub unsafe fn _as_property_cell_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut PropertyCell {
    _as_property_cell((*obj).base.ptr())
}

pub unsafe fn _as_property_cell(ptr: usize) -> *mut *mut PropertyCell {
    let tagged = unchecked_cast::<Tagged<PropertyCell>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_PROPERTY_CELL_RESULT_GUARD.begin() {
        *AS_PROPERTY_CELL_RESULT.p() = tagged.arrow();
        AS_PROPERTY_CELL_RESULT_GUARD.end();
    }
    *AS_PROPERTY_CELL_RESULT.p() = tagged.arrow();
    AS_PROPERTY_CELL_RESULT.p()
}

pub unsafe fn _as_regexp_match_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut RegExpMatchInfo {
    _as_regexp_match_info((*obj).base.ptr())
}

pub unsafe fn _as_regexp_match_info(ptr: usize) -> *mut *mut RegExpMatchInfo {
    let tagged = unchecked_cast::<Tagged<RegExpMatchInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_REGEXP_MATCH_INFO_RESULT_GUARD.begin() {
        *AS_REGEXP_MATCH_INFO_RESULT.p() = tagged.arrow();
        AS_REGEXP_MATCH_INFO_RESULT_GUARD.end();
    }
    *AS_REGEXP_MATCH_INFO_RESULT.p() = tagged.arrow();
    AS_REGEXP_MATCH_INFO_RESULT.p()
}

pub unsafe fn _as_registered_symbol_table_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut RegisteredSymbolTable {
    _as_registered_symbol_table((*obj).base.ptr())
}

pub unsafe fn _as_registered_symbol_table(ptr: usize) -> *mut *mut RegisteredSymbolTable {
    let tagged = unchecked_cast::<Tagged<RegisteredSymbolTable>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_REGISTERED_SYMBOL_TABLE_RESULT_GUARD.begin() {
        *AS_REGISTERED_SYMBOL_TABLE_RESULT.p() = tagged.arrow();
        AS_REGISTERED_SYMBOL_TABLE_RESULT_GUARD.end();
    }
    *AS_REGISTERED_SYMBOL_TABLE_RESULT.p() = tagged.arrow();
    AS_REGISTERED_SYMBOL_TABLE_RESULT.p()
}

pub unsafe fn _as_scope_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ScopeInfo {
    _as_scope_info((*obj).base.ptr())
}

pub unsafe fn _as_scope_info(ptr: usize) -> *mut *mut ScopeInfo {
    let tagged = unchecked_cast::<Tagged<ScopeInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SCOPE_INFO_RESULT_GUARD.begin() {
        *AS_SCOPE_INFO_RESULT.p() = tagged.arrow();
        AS_SCOPE_INFO_RESULT_GUARD.end();
    }
    *AS_SCOPE_INFO_RESULT.p() = tagged.arrow();
    AS_SCOPE_INFO_RESULT.p()
}

pub unsafe fn _as_script_context_table_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ScriptContextTable {
    _as_script_context_table((*obj).base.ptr())
}

pub unsafe fn _as_script_context_table(ptr: usize) -> *mut *mut ScriptContextTable {
    let tagged = unchecked_cast::<Tagged<ScriptContextTable>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SCRIPT_CONTEXT_TABLE_RESULT_GUARD.begin() {
        *AS_SCRIPT_CONTEXT_TABLE_RESULT.p() = tagged.arrow();
        AS_SCRIPT_CONTEXT_TABLE_RESULT_GUARD.end();
    }
    *AS_SCRIPT_CONTEXT_TABLE_RESULT.p() = tagged.arrow();
    AS_SCRIPT_CONTEXT_TABLE_RESULT.p()
}

pub unsafe fn _as_seq_one_byte_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SeqOneByteString {
    _as_seq_one_byte_string((*obj).base.ptr())
}

pub unsafe fn _as_seq_one_byte_string(ptr: usize) -> *mut *mut SeqOneByteString {
    let tagged = unchecked_cast::<Tagged<SeqOneByteString>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SEQ_ONE_BYTE_STRING_RESULT_GUARD.begin() {
        *AS_SEQ_ONE_BYTE_STRING_RESULT.p() = tagged.arrow();
        AS_SEQ_ONE_BYTE_STRING_RESULT_GUARD.end();
    }
    *AS_SEQ_ONE_BYTE_STRING_RESULT.p() = tagged.arrow();
    AS_SEQ_ONE_BYTE_STRING_RESULT.p()
}

pub unsafe fn _as_seq_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SeqString {
    _as_seq_string((*obj).base.ptr())
}

pub unsafe fn _as_seq_string(ptr: usize) -> *mut *mut SeqString {
    let tagged = unchecked_cast::<Tagged<SeqString>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SEQ_STRING_RESULT_GUARD.begin() {
        *AS_SEQ_STRING_RESULT.p() = tagged.arrow();
        AS_SEQ_STRING_RESULT_GUARD.end();
    }
    *AS_SEQ_STRING_RESULT.p() = tagged.arrow();
    AS_SEQ_STRING_RESULT.p()
}

pub unsafe fn _as_seq_two_byte_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SeqTwoByteString {
    _as_seq_two_byte_string((*obj).base.ptr())
}

pub unsafe fn _as_seq_two_byte_string(ptr: usize) -> *mut *mut SeqTwoByteString {
    let tagged = unchecked_cast::<Tagged<SeqTwoByteString>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SEQ_TWO_BYTE_STRING_RESULT_GUARD.begin() {
        *AS_SEQ_TWO_BYTE_STRING_RESULT.p() = tagged.arrow();
        AS_SEQ_TWO_BYTE_STRING_RESULT_GUARD.end();
    }
    *AS_SEQ_TWO_BYTE_STRING_RESULT.p() = tagged.arrow();
    AS_SEQ_TWO_BYTE_STRING_RESULT.p()
}

pub unsafe fn _as_shared_function_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SharedFunctionInfo {
    _as_shared_function_info((*obj).base.ptr())
}

pub unsafe fn _as_shared_function_info(ptr: usize) -> *mut *mut SharedFunctionInfo {
    let tagged = unchecked_cast::<Tagged<SharedFunctionInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SHARED_FUNCTION_INFO_RESULT_GUARD.begin() {
        *AS_SHARED_FUNCTION_INFO_RESULT.p() = tagged.arrow();
        AS_SHARED_FUNCTION_INFO_RESULT_GUARD.end();
    }
    *AS_SHARED_FUNCTION_INFO_RESULT.p() = tagged.arrow();
    AS_SHARED_FUNCTION_INFO_RESULT.p()
}

pub unsafe fn _as_simple_name_dictionary_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SimpleNameDictionary {
    _as_simple_name_dictionary((*obj).base.ptr())
}

pub unsafe fn _as_simple_name_dictionary(ptr: usize) -> *mut *mut SimpleNameDictionary {
    let tagged = unchecked_cast::<Tagged<SimpleNameDictionary>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SIMPLE_NAME_DICTIONARY_RESULT_GUARD.begin() {
        *AS_SIMPLE_NAME_DICTIONARY_RESULT.p() = tagged.arrow();
        AS_SIMPLE_NAME_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_SIMPLE_NAME_DICTIONARY_RESULT.p() = tagged.arrow();
    AS_SIMPLE_NAME_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_simple_number_dictionary_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SimpleNumberDictionary {
    _as_simple_number_dictionary((*obj).base.ptr())
}

pub unsafe fn _as_simple_number_dictionary(ptr: usize) -> *mut *mut SimpleNumberDictionary {
    let tagged = unchecked_cast::<Tagged<SimpleNumberDictionary>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SIMPLE_NUMBER_DICTIONARY_RESULT_GUARD.begin() {
        *AS_SIMPLE_NUMBER_DICTIONARY_RESULT.p() = tagged.arrow();
        AS_SIMPLE_NUMBER_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_SIMPLE_NUMBER_DICTIONARY_RESULT.p() = tagged.arrow();
    AS_SIMPLE_NUMBER_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_sliced_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SlicedString {
    _as_sliced_string((*obj).base.ptr())
}

pub unsafe fn _as_sliced_string(ptr: usize) -> *mut *mut SlicedString {
    let tagged = unchecked_cast::<Tagged<SlicedString>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SLICED_STRING_RESULT_GUARD.begin() {
        *AS_SLICED_STRING_RESULT.p() = tagged.arrow();
        AS_SLICED_STRING_RESULT_GUARD.end();
    }
    *AS_SLICED_STRING_RESULT.p() = tagged.arrow();
    AS_SLICED_STRING_RESULT.p()
}

pub unsafe fn _as_sloppy_arguments_elements_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut SloppyArgumentsElements {
    _as_sloppy_arguments_elements((*obj).base.ptr())
}

pub unsafe fn _as_sloppy_arguments_elements(ptr: usize) -> *mut *mut SloppyArgumentsElements {
    let tagged = unchecked_cast::<Tagged<SloppyArgumentsElements>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT_GUARD.begin() {
        *AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT.p() = tagged.arrow();
        AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT_GUARD.end();
    }
    *AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT.p() = tagged.arrow();
    AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT.p()
}

pub unsafe fn _as_small_ordered_hash_map_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SmallOrderedHashMap {
    _as_small_ordered_hash_map((*obj).base.ptr())
}

pub unsafe fn _as_small_ordered_hash_map(ptr: usize) -> *mut *mut SmallOrderedHashMap {
    let tagged = unchecked_cast::<Tagged<SmallOrderedHashMap>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SMALL_ORDERED_HASH_MAP_RESULT_GUARD.begin() {
        *AS_SMALL_ORDERED_HASH_MAP_RESULT.p() = tagged.arrow();
        AS_SMALL_ORDERED_HASH_MAP_RESULT_GUARD.end();
    }
    *AS_SMALL_ORDERED_HASH_MAP_RESULT.p() = tagged.arrow();
    AS_SMALL_ORDERED_HASH_MAP_RESULT.p()
}

pub unsafe fn _as_small_ordered_hash_set_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SmallOrderedHashSet {
    _as_small_ordered_hash_set((*obj).base.ptr())
}

pub unsafe fn _as_small_ordered_hash_set(ptr: usize) -> *mut *mut SmallOrderedHashSet {
    let tagged = unchecked_cast::<Tagged<SmallOrderedHashSet>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SMALL_ORDERED_HASH_SET_RESULT_GUARD.begin() {
        *AS_SMALL_ORDERED_HASH_SET_RESULT.p() = tagged.arrow();
        AS_SMALL_ORDERED_HASH_SET_RESULT_GUARD.end();
    }
    *AS_SMALL_ORDERED_HASH_SET_RESULT.p() = tagged.arrow();
    AS_SMALL_ORDERED_HASH_SET_RESULT.p()
}

pub unsafe fn _as_small_ordered_name_dictionary_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut SmallOrderedNameDictionary {
    _as_small_ordered_name_dictionary((*obj).base.ptr())
}

pub unsafe fn _as_small_ordered_name_dictionary(ptr: usize) -> *mut *mut SmallOrderedNameDictionary {
    let tagged = unchecked_cast::<Tagged<SmallOrderedNameDictionary>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT_GUARD.begin() {
        *AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT.p() = tagged.arrow();
        AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT.p() = tagged.arrow();
    AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_sort_state_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SortState {
    _as_sort_state((*obj).base.ptr())
}

pub unsafe fn _as_sort_state(ptr: usize) -> *mut *mut SortState {
    let tagged = unchecked_cast::<Tagged<SortState>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SORT_STATE_RESULT_GUARD.begin() {
        *AS_SORT_STATE_RESULT.p() = tagged.arrow();
        AS_SORT_STATE_RESULT_GUARD.end();
    }
    *AS_SORT_STATE_RESULT.p() = tagged.arrow();
    AS_SORT_STATE_RESULT.p()
}

pub unsafe fn _as_source_text_module_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SourceTextModule {
    _as_source_text_module((*obj).base.ptr())
}

pub unsafe fn _as_source_text_module(ptr: usize) -> *mut *mut SourceTextModule {
    let tagged = unchecked_cast::<Tagged<SourceTextModule>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SOURCE_TEXT_MODULE_RESULT_GUARD.begin() {
        *AS_SOURCE_TEXT_MODULE_RESULT.p() = tagged.arrow();
        AS_SOURCE_TEXT_MODULE_RESULT_GUARD.end();
    }
    *AS_SOURCE_TEXT_MODULE_RESULT.p() = tagged.arrow();
    AS_SOURCE_TEXT_MODULE_RESULT.p()
}

pub unsafe fn _as_source_text_module_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SourceTextModuleInfo {
    _as_source_text_module_info((*obj).base.ptr())
}

pub unsafe fn _as_source_text_module_info(ptr: usize) -> *mut *mut SourceTextModuleInfo {
    let tagged = unchecked_cast::<Tagged<SourceTextModuleInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SOURCE_TEXT_MODULE_INFO_RESULT_GUARD.begin() {
        *AS_SOURCE_TEXT_MODULE_INFO_RESULT.p() = tagged.arrow();
        AS_SOURCE_TEXT_MODULE_INFO_RESULT_GUARD.end();
    }
    *AS_SOURCE_TEXT_MODULE_INFO_RESULT.p() = tagged.arrow();
    AS_SOURCE_TEXT_MODULE_INFO_RESULT.p()
}

pub unsafe fn _as_store_handler_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut StoreHandler {
    _as_store_handler((*obj).base.ptr())
}

pub unsafe fn _as_store_handler(ptr: usize) -> *mut *mut StoreHandler {
    let tagged = unchecked_cast::<Tagged<StoreHandler>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_STORE_HANDLER_RESULT_GUARD.begin() {
        *AS_STORE_HANDLER_RESULT.p() = tagged.arrow();
        AS_STORE_HANDLER_RESULT_GUARD.end();
    }
    *AS_STORE_HANDLER_RESULT.p() = tagged.arrow();
    AS_STORE_HANDLER_RESULT.p()
}

pub unsafe fn _as_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut String { _as_string((*obj).base.ptr()) }

pub unsafe fn _as_string(ptr: usize) -> *mut *mut String {
    let tagged = unchecked_cast::<Tagged<String>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_STRING_RESULT_GUARD.begin() {
        *AS_STRING_RESULT.p() = tagged.arrow();
        AS_STRING_RESULT_GUARD.end();
    }
    *AS_STRING_RESULT.p() = tagged.arrow();
    AS_STRING_RESULT.p()
}

pub unsafe fn _as_string_set_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut StringSet {
    _as_string_set((*obj).base.ptr())
}

pub unsafe fn _as_string_set(ptr: usize) -> *mut *mut StringSet {
    let tagged = unchecked_cast::<Tagged<StringSet>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_STRING_SET_RESULT_GUARD.begin() {
        *AS_STRING_SET_RESULT.p() = tagged.arrow();
        AS_STRING_SET_RESULT_GUARD.end();
    }
    *AS_STRING_SET_RESULT.p() = tagged.arrow();
    AS_STRING_SET_RESULT.p()
}

pub unsafe fn _as_struct_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Struct { _as_struct((*obj).base.ptr()) }

pub unsafe fn _as_struct(ptr: usize) -> *mut *mut Struct {
    let tagged = unchecked_cast::<Tagged<Struct>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_STRUCT_RESULT_GUARD.begin() {
        *AS_STRUCT_RESULT.p() = tagged.arrow();
        AS_STRUCT_RESULT_GUARD.end();
    }
    *AS_STRUCT_RESULT.p() = tagged.arrow();
    AS_STRUCT_RESULT.p()
}

pub unsafe fn _as_swiss_name_dictionary_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SwissNameDictionary {
    _as_swiss_name_dictionary((*obj).base.ptr())
}

pub unsafe fn _as_swiss_name_dictionary(ptr: usize) -> *mut *mut SwissNameDictionary {
    let tagged = unchecked_cast::<Tagged<SwissNameDictionary>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SWISS_NAME_DICTIONARY_RESULT_GUARD.begin() {
        *AS_SWISS_NAME_DICTIONARY_RESULT.p() = tagged.arrow();
        AS_SWISS_NAME_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_SWISS_NAME_DICTIONARY_RESULT.p() = tagged.arrow();
    AS_SWISS_NAME_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_symbol_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Symbol { _as_symbol((*obj).base.ptr()) }

pub unsafe fn _as_symbol(ptr: usize) -> *mut *mut Symbol {
    let tagged = unchecked_cast::<Tagged<Symbol>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SYMBOL_RESULT_GUARD.begin() {
        *AS_SYMBOL_RESULT.p() = tagged.arrow();
        AS_SYMBOL_RESULT_GUARD.end();
    }
    *AS_SYMBOL_RESULT.p() = tagged.arrow();
    AS_SYMBOL_RESULT.p()
}

pub unsafe fn _as_synthetic_module_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut SyntheticModule {
    _as_synthetic_module((*obj).base.ptr())
}

pub unsafe fn _as_synthetic_module(ptr: usize) -> *mut *mut SyntheticModule {
    let tagged = unchecked_cast::<Tagged<SyntheticModule>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SYNTHETIC_MODULE_RESULT_GUARD.begin() {
        *AS_SYNTHETIC_MODULE_RESULT.p() = tagged.arrow();
        AS_SYNTHETIC_MODULE_RESULT_GUARD.end();
    }
    *AS_SYNTHETIC_MODULE_RESULT.p() = tagged.arrow();
    AS_SYNTHETIC_MODULE_RESULT.p()
}

pub unsafe fn _as_template_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TemplateInfo {
    _as_template_info((*obj).base.ptr())
}

pub unsafe fn _as_template_info(ptr: usize) -> *mut *mut TemplateInfo {
    let tagged = unchecked_cast::<Tagged<TemplateInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TEMPLATE_INFO_RESULT_GUARD.begin() {
        *AS_TEMPLATE_INFO_RESULT.p() = tagged.arrow();
        AS_TEMPLATE_INFO_RESULT_GUARD.end();
    }
    *AS_TEMPLATE_INFO_RESULT.p() = tagged.arrow();
    AS_TEMPLATE_INFO_RESULT.p()
}

pub unsafe fn _as_template_info_with_properties_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut TemplateInfoWithProperties {
    _as_template_info_with_properties((*obj).base.ptr())
}

pub unsafe fn _as_template_info_with_properties(ptr: usize) -> *mut *mut TemplateInfoWithProperties {
    let tagged = unchecked_cast::<Tagged<TemplateInfoWithProperties>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT_GUARD.begin() {
        *AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT.p() = tagged.arrow();
        AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT_GUARD.end();
    }
    *AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT.p() = tagged.arrow();
    AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT.p()
}

pub unsafe fn _as_template_literal_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TemplateLiteralObject {
    _as_template_literal_object((*obj).base.ptr())
}

pub unsafe fn _as_template_literal_object(ptr: usize) -> *mut *mut TemplateLiteralObject {
    let tagged = unchecked_cast::<Tagged<TemplateLiteralObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TEMPLATE_LITERAL_OBJECT_RESULT_GUARD.begin() {
        *AS_TEMPLATE_LITERAL_OBJECT_RESULT.p() = tagged.arrow();
        AS_TEMPLATE_LITERAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_TEMPLATE_LITERAL_OBJECT_RESULT.p() = tagged.arrow();
    AS_TEMPLATE_LITERAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_thin_string_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ThinString {
    _as_thin_string((*obj).base.ptr())
}

pub unsafe fn _as_thin_string(ptr: usize) -> *mut *mut ThinString {
    let tagged = unchecked_cast::<Tagged<ThinString>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_THIN_STRING_RESULT_GUARD.begin() {
        *AS_THIN_STRING_RESULT.p() = tagged.arrow();
        AS_THIN_STRING_RESULT_GUARD.end();
    }
    *AS_THIN_STRING_RESULT.p() = tagged.arrow();
    AS_THIN_STRING_RESULT.p()
}

pub unsafe fn _as_transition_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TransitionArray {
    _as_transition_array((*obj).base.ptr())
}

pub unsafe fn _as_transition_array(ptr: usize) -> *mut *mut TransitionArray {
    let tagged = unchecked_cast::<Tagged<TransitionArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TRANSITION_ARRAY_RESULT_GUARD.begin() {
        *AS_TRANSITION_ARRAY_RESULT.p() = tagged.arrow();
        AS_TRANSITION_ARRAY_RESULT_GUARD.end();
    }
    *AS_TRANSITION_ARRAY_RESULT.p() = tagged.arrow();
    AS_TRANSITION_ARRAY_RESULT.p()
}

pub unsafe fn _as_turbofan_bitset_type_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TurbofanBitsetType {
    _as_turbofan_bitset_type((*obj).base.ptr())
}

pub unsafe fn _as_turbofan_bitset_type(ptr: usize) -> *mut *mut TurbofanBitsetType {
    let tagged = unchecked_cast::<Tagged<TurbofanBitsetType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOFAN_BITSET_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_BITSET_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOFAN_BITSET_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_BITSET_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOFAN_BITSET_TYPE_RESULT.p()
}

pub unsafe fn _as_turbofan_heap_constant_type_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut TurbofanHeapConstantType {
    _as_turbofan_heap_constant_type((*obj).base.ptr())
}

pub unsafe fn _as_turbofan_heap_constant_type(ptr: usize) -> *mut *mut TurbofanHeapConstantType {
    let tagged = unchecked_cast::<Tagged<TurbofanHeapConstantType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT.p()
}

pub unsafe fn _as_turbofan_other_number_constant_type_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut TurbofanOtherNumberConstantType {
    _as_turbofan_other_number_constant_type((*obj).base.ptr())
}

pub unsafe fn _as_turbofan_other_number_constant_type(ptr: usize) -> *mut *mut TurbofanOtherNumberConstantType {
    let tagged = unchecked_cast::<Tagged<TurbofanOtherNumberConstantType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT.p()
}

pub unsafe fn _as_turbofan_range_type_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TurbofanRangeType {
    _as_turbofan_range_type((*obj).base.ptr())
}

pub unsafe fn _as_turbofan_range_type(ptr: usize) -> *mut *mut TurbofanRangeType {
    let tagged = unchecked_cast::<Tagged<TurbofanRangeType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOFAN_RANGE_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_RANGE_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOFAN_RANGE_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_RANGE_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOFAN_RANGE_TYPE_RESULT.p()
}

pub unsafe fn _as_turbofan_type_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TurbofanType {
    _as_turbofan_type((*obj).base.ptr())
}

pub unsafe fn _as_turbofan_type(ptr: usize) -> *mut *mut TurbofanType {
    let tagged = unchecked_cast::<Tagged<TurbofanType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOFAN_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOFAN_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOFAN_TYPE_RESULT.p()
}

pub unsafe fn _as_turbofan_union_type_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TurbofanUnionType {
    _as_turbofan_union_type((*obj).base.ptr())
}

pub unsafe fn _as_turbofan_union_type(ptr: usize) -> *mut *mut TurbofanUnionType {
    let tagged = unchecked_cast::<Tagged<TurbofanUnionType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOFAN_UNION_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_UNION_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOFAN_UNION_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_UNION_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOFAN_UNION_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_float64_range_type_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut TurboshaftFloat64RangeType {
    _as_turboshaft_float64_range_type((*obj).base.ptr())
}

pub unsafe fn _as_turboshaft_float64_range_type(ptr: usize) -> *mut *mut TurboshaftFloat64RangeType {
    let tagged = unchecked_cast::<Tagged<TurboshaftFloat64RangeType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_float64_set_type_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut TurboshaftFloat64SetType {
    _as_turboshaft_float64_set_type((*obj).base.ptr())
}

pub unsafe fn _as_turboshaft_float64_set_type(ptr: usize) -> *mut *mut TurboshaftFloat64SetType {
    let tagged = unchecked_cast::<Tagged<TurboshaftFloat64SetType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_float64_type_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TurboshaftFloat64Type {
    _as_turboshaft_float64_type((*obj).base.ptr())
}

pub unsafe fn _as_turboshaft_float64_type(ptr: usize) -> *mut *mut TurboshaftFloat64Type {
    let tagged = unchecked_cast::<Tagged<TurboshaftFloat64Type>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOSHAFT_FLOAT64_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_FLOAT64_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOSHAFT_FLOAT64_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_FLOAT64_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOSHAFT_FLOAT64_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_type_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TurboshaftType {
    _as_turboshaft_type((*obj).base.ptr())
}

pub unsafe fn _as_turboshaft_type(ptr: usize) -> *mut *mut TurboshaftType {
    let tagged = unchecked_cast::<Tagged<TurboshaftType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOSHAFT_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOSHAFT_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOSHAFT_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word32_range_type_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut TurboshaftWord32RangeType {
    _as_turboshaft_word32_range_type((*obj).base.ptr())
}

pub unsafe fn _as_turboshaft_word32_range_type(ptr: usize) -> *mut *mut TurboshaftWord32RangeType {
    let tagged = unchecked_cast::<Tagged<TurboshaftWord32RangeType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word32_set_type_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut TurboshaftWord32SetType {
    _as_turboshaft_word32_set_type((*obj).base.ptr())
}

pub unsafe fn _as_turboshaft_word32_set_type(ptr: usize) -> *mut *mut TurboshaftWord32SetType {
    let tagged = unchecked_cast::<Tagged<TurboshaftWord32SetType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word32_type_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TurboshaftWord32Type {
    _as_turboshaft_word32_type((*obj).base.ptr())
}

pub unsafe fn _as_turboshaft_word32_type(ptr: usize) -> *mut *mut TurboshaftWord32Type {
    let tagged = unchecked_cast::<Tagged<TurboshaftWord32Type>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOSHAFT_WORD32_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD32_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOSHAFT_WORD32_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD32_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOSHAFT_WORD32_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word64_range_type_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut TurboshaftWord64RangeType {
    _as_turboshaft_word64_range_type((*obj).base.ptr())
}

pub unsafe fn _as_turboshaft_word64_range_type(ptr: usize) -> *mut *mut TurboshaftWord64RangeType {
    let tagged = unchecked_cast::<Tagged<TurboshaftWord64RangeType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word64_set_type_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut TurboshaftWord64SetType {
    _as_turboshaft_word64_set_type((*obj).base.ptr())
}

pub unsafe fn _as_turboshaft_word64_set_type(ptr: usize) -> *mut *mut TurboshaftWord64SetType {
    let tagged = unchecked_cast::<Tagged<TurboshaftWord64SetType>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word64_type_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TurboshaftWord64Type {
    _as_turboshaft_word64_type((*obj).base.ptr())
}

pub unsafe fn _as_turboshaft_word64_type(ptr: usize) -> *mut *mut TurboshaftWord64Type {
    let tagged = unchecked_cast::<Tagged<TurboshaftWord64Type>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TURBOSHAFT_WORD64_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD64_TYPE_RESULT.p() = tagged.arrow();
        AS_TURBOSHAFT_WORD64_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD64_TYPE_RESULT.p() = tagged.arrow();
    AS_TURBOSHAFT_WORD64_TYPE_RESULT.p()
}

pub unsafe fn _as_uninitialized_heap_number_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut UninitializedHeapNumber {
    _as_uninitialized_heap_number((*obj).base.ptr())
}

pub unsafe fn _as_uninitialized_heap_number(ptr: usize) -> *mut *mut UninitializedHeapNumber {
    let tagged = unchecked_cast::<Tagged<UninitializedHeapNumber>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_UNINITIALIZED_HEAP_NUMBER_RESULT_GUARD.begin() {
        *AS_UNINITIALIZED_HEAP_NUMBER_RESULT.p() = tagged.arrow();
        AS_UNINITIALIZED_HEAP_NUMBER_RESULT_GUARD.end();
    }
    *AS_UNINITIALIZED_HEAP_NUMBER_RESULT.p() = tagged.arrow();
    AS_UNINITIALIZED_HEAP_NUMBER_RESULT.p()
}

pub unsafe fn _as_wasm_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmArray {
    _as_wasm_array((*obj).base.ptr())
}

pub unsafe fn _as_wasm_array(ptr: usize) -> *mut *mut WasmArray {
    let tagged = unchecked_cast::<Tagged<WasmArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_ARRAY_RESULT_GUARD.begin() {
        *AS_WASM_ARRAY_RESULT.p() = tagged.arrow();
        AS_WASM_ARRAY_RESULT_GUARD.end();
    }
    *AS_WASM_ARRAY_RESULT.p() = tagged.arrow();
    AS_WASM_ARRAY_RESULT.p()
}

pub unsafe fn _as_wasm_continuation_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmContinuationObject {
    _as_wasm_continuation_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_continuation_object(ptr: usize) -> *mut *mut WasmContinuationObject {
    let tagged = unchecked_cast::<Tagged<WasmContinuationObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_CONTINUATION_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_CONTINUATION_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_CONTINUATION_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_CONTINUATION_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_CONTINUATION_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_custom_map_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmCustomMap {
    _as_wasm_custom_map((*obj).base.ptr())
}

pub unsafe fn _as_wasm_custom_map(ptr: usize) -> *mut *mut WasmCustomMap {
    let tagged = unchecked_cast::<Tagged<WasmCustomMap>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_CUSTOM_MAP_RESULT_GUARD.begin() {
        *AS_WASM_CUSTOM_MAP_RESULT.p() = tagged.arrow();
        AS_WASM_CUSTOM_MAP_RESULT_GUARD.end();
    }
    *AS_WASM_CUSTOM_MAP_RESULT.p() = tagged.arrow();
    AS_WASM_CUSTOM_MAP_RESULT.p()
}

pub unsafe fn _as_wasm_custom_map_wrapper_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmCustomMapWrapper {
    _as_wasm_custom_map_wrapper((*obj).base.ptr())
}

pub unsafe fn _as_wasm_custom_map_wrapper(ptr: usize) -> *mut *mut WasmCustomMapWrapper {
    let tagged = unchecked_cast::<Tagged<WasmCustomMapWrapper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_CUSTOM_MAP_WRAPPER_RESULT_GUARD.begin() {
        *AS_WASM_CUSTOM_MAP_WRAPPER_RESULT.p() = tagged.arrow();
        AS_WASM_CUSTOM_MAP_WRAPPER_RESULT_GUARD.end();
    }
    *AS_WASM_CUSTOM_MAP_WRAPPER_RESULT.p() = tagged.arrow();
    AS_WASM_CUSTOM_MAP_WRAPPER_RESULT.p()
}

pub unsafe fn _as_wasm_exception_package_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmExceptionPackage {
    _as_wasm_exception_package((*obj).base.ptr())
}

pub unsafe fn _as_wasm_exception_package(ptr: usize) -> *mut *mut WasmExceptionPackage {
    let tagged = unchecked_cast::<Tagged<WasmExceptionPackage>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_EXCEPTION_PACKAGE_RESULT_GUARD.begin() {
        *AS_WASM_EXCEPTION_PACKAGE_RESULT.p() = tagged.arrow();
        AS_WASM_EXCEPTION_PACKAGE_RESULT_GUARD.end();
    }
    *AS_WASM_EXCEPTION_PACKAGE_RESULT.p() = tagged.arrow();
    AS_WASM_EXCEPTION_PACKAGE_RESULT.p()
}

pub unsafe fn _as_wasm_fast_api_call_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmFastApiCallData {
    _as_wasm_fast_api_call_data((*obj).base.ptr())
}

pub unsafe fn _as_wasm_fast_api_call_data(ptr: usize) -> *mut *mut WasmFastApiCallData {
    let tagged = unchecked_cast::<Tagged<WasmFastApiCallData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_FAST_API_CALL_DATA_RESULT_GUARD.begin() {
        *AS_WASM_FAST_API_CALL_DATA_RESULT.p() = tagged.arrow();
        AS_WASM_FAST_API_CALL_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_FAST_API_CALL_DATA_RESULT.p() = tagged.arrow();
    AS_WASM_FAST_API_CALL_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_func_ref_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmFuncRef {
    _as_wasm_func_ref((*obj).base.ptr())
}

pub unsafe fn _as_wasm_func_ref(ptr: usize) -> *mut *mut WasmFuncRef {
    let tagged = unchecked_cast::<Tagged<WasmFuncRef>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_FUNC_REF_RESULT_GUARD.begin() {
        *AS_WASM_FUNC_REF_RESULT.p() = tagged.arrow();
        AS_WASM_FUNC_REF_RESULT_GUARD.end();
    }
    *AS_WASM_FUNC_REF_RESULT.p() = tagged.arrow();
    AS_WASM_FUNC_REF_RESULT.p()
}

pub unsafe fn _as_wasm_global_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmGlobalObject {
    _as_wasm_global_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_global_object(ptr: usize) -> *mut *mut WasmGlobalObject {
    let tagged = unchecked_cast::<Tagged<WasmGlobalObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_GLOBAL_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_GLOBAL_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_GLOBAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_GLOBAL_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_GLOBAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_instance_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmInstanceObject {
    _as_wasm_instance_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_instance_object(ptr: usize) -> *mut *mut WasmInstanceObject {
    let tagged = unchecked_cast::<Tagged<WasmInstanceObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_INSTANCE_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_INSTANCE_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_INSTANCE_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_INSTANCE_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_INSTANCE_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_memory_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmMemoryObject {
    _as_wasm_memory_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_memory_object(ptr: usize) -> *mut *mut WasmMemoryObject {
    let tagged = unchecked_cast::<Tagged<WasmMemoryObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_MEMORY_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_MEMORY_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_MEMORY_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_MEMORY_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_MEMORY_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_module_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmModuleObject {
    _as_wasm_module_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_module_object(ptr: usize) -> *mut *mut WasmModuleObject {
    let tagged = unchecked_cast::<Tagged<WasmModuleObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_MODULE_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_MODULE_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_MODULE_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_MODULE_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_MODULE_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_null_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmNull {
    _as_wasm_null((*obj).base.ptr())
}

pub unsafe fn _as_wasm_null(ptr: usize) -> *mut *mut WasmNull {
    let tagged = unchecked_cast::<Tagged<WasmNull>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_NULL_RESULT_GUARD.begin() {
        *AS_WASM_NULL_RESULT.p() = tagged.arrow();
        AS_WASM_NULL_RESULT_GUARD.end();
    }
    *AS_WASM_NULL_RESULT.p() = tagged.arrow();
    AS_WASM_NULL_RESULT.p()
}

pub unsafe fn _as_wasm_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmObject {
    _as_wasm_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_object(ptr: usize) -> *mut *mut WasmObject {
    let tagged = unchecked_cast::<Tagged<WasmObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_resume_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmResumeData {
    _as_wasm_resume_data((*obj).base.ptr())
}

pub unsafe fn _as_wasm_resume_data(ptr: usize) -> *mut *mut WasmResumeData {
    let tagged = unchecked_cast::<Tagged<WasmResumeData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_RESUME_DATA_RESULT_GUARD.begin() {
        *AS_WASM_RESUME_DATA_RESULT.p() = tagged.arrow();
        AS_WASM_RESUME_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_RESUME_DATA_RESULT.p() = tagged.arrow();
    AS_WASM_RESUME_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_stack_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmStackObject {
    _as_wasm_stack_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_stack_object(ptr: usize) -> *mut *mut WasmStackObject {
    let tagged = unchecked_cast::<Tagged<WasmStackObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_STACK_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_STACK_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_STACK_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_STACK_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_STACK_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_string_view_iter_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmStringViewIter {
    _as_wasm_string_view_iter((*obj).base.ptr())
}

pub unsafe fn _as_wasm_string_view_iter(ptr: usize) -> *mut *mut WasmStringViewIter {
    let tagged = unchecked_cast::<Tagged<WasmStringViewIter>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_STRING_VIEW_ITER_RESULT_GUARD.begin() {
        *AS_WASM_STRING_VIEW_ITER_RESULT.p() = tagged.arrow();
        AS_WASM_STRING_VIEW_ITER_RESULT_GUARD.end();
    }
    *AS_WASM_STRING_VIEW_ITER_RESULT.p() = tagged.arrow();
    AS_WASM_STRING_VIEW_ITER_RESULT.p()
}

pub unsafe fn _as_wasm_struct_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmStruct {
    _as_wasm_struct((*obj).base.ptr())
}

pub unsafe fn _as_wasm_struct(ptr: usize) -> *mut *mut WasmStruct {
    let tagged = unchecked_cast::<Tagged<WasmStruct>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_STRUCT_RESULT_GUARD.begin() {
        *AS_WASM_STRUCT_RESULT.p() = tagged.arrow();
        AS_WASM_STRUCT_RESULT_GUARD.end();
    }
    *AS_WASM_STRUCT_RESULT.p() = tagged.arrow();
    AS_WASM_STRUCT_RESULT.p()
}

pub unsafe fn _as_wasm_suspending_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmSuspendingObject {
    _as_wasm_suspending_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_suspending_object(ptr: usize) -> *mut *mut WasmSuspendingObject {
    let tagged = unchecked_cast::<Tagged<WasmSuspendingObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_SUSPENDING_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_SUSPENDING_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_SUSPENDING_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_SUSPENDING_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_SUSPENDING_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_table_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmTableObject {
    _as_wasm_table_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_table_object(ptr: usize) -> *mut *mut WasmTableObject {
    let tagged = unchecked_cast::<Tagged<WasmTableObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_TABLE_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_TABLE_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_TABLE_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_TABLE_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_TABLE_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_tag_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmTagObject {
    _as_wasm_tag_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_tag_object(ptr: usize) -> *mut *mut WasmTagObject {
    let tagged = unchecked_cast::<Tagged<WasmTagObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_TAG_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_TAG_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_TAG_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_TAG_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_TAG_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_type_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmTypeInfo {
    _as_wasm_type_info((*obj).base.ptr())
}

pub unsafe fn _as_wasm_type_info(ptr: usize) -> *mut *mut WasmTypeInfo {
    let tagged = unchecked_cast::<Tagged<WasmTypeInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_TYPE_INFO_RESULT_GUARD.begin() {
        *AS_WASM_TYPE_INFO_RESULT.p() = tagged.arrow();
        AS_WASM_TYPE_INFO_RESULT_GUARD.end();
    }
    *AS_WASM_TYPE_INFO_RESULT.p() = tagged.arrow();
    AS_WASM_TYPE_INFO_RESULT.p()
}

pub unsafe fn _as_wasm_value_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmValueObject {
    _as_wasm_value_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_value_object(ptr: usize) -> *mut *mut WasmValueObject {
    let tagged = unchecked_cast::<Tagged<WasmValueObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_VALUE_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_VALUE_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_VALUE_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_VALUE_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_VALUE_OBJECT_RESULT.p()
}

pub unsafe fn _as_weak_array_list_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WeakArrayList {
    _as_weak_array_list((*obj).base.ptr())
}

pub unsafe fn _as_weak_array_list(ptr: usize) -> *mut *mut WeakArrayList {
    let tagged = unchecked_cast::<Tagged<WeakArrayList>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WEAK_ARRAY_LIST_RESULT_GUARD.begin() {
        *AS_WEAK_ARRAY_LIST_RESULT.p() = tagged.arrow();
        AS_WEAK_ARRAY_LIST_RESULT_GUARD.end();
    }
    *AS_WEAK_ARRAY_LIST_RESULT.p() = tagged.arrow();
    AS_WEAK_ARRAY_LIST_RESULT.p()
}

pub unsafe fn _as_weak_cell_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WeakCell {
    _as_weak_cell((*obj).base.ptr())
}

pub unsafe fn _as_weak_cell(ptr: usize) -> *mut *mut WeakCell {
    let tagged = unchecked_cast::<Tagged<WeakCell>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WEAK_CELL_RESULT_GUARD.begin() {
        *AS_WEAK_CELL_RESULT.p() = tagged.arrow();
        AS_WEAK_CELL_RESULT_GUARD.end();
    }
    *AS_WEAK_CELL_RESULT.p() = tagged.arrow();
    AS_WEAK_CELL_RESULT.p()
}

pub unsafe fn _as_weak_fixed_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WeakFixedArray {
    _as_weak_fixed_array((*obj).base.ptr())
}

pub unsafe fn _as_weak_fixed_array(ptr: usize) -> *mut *mut WeakFixedArray {
    let tagged = unchecked_cast::<Tagged<WeakFixedArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WEAK_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_WEAK_FIXED_ARRAY_RESULT.p() = tagged.arrow();
        AS_WEAK_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_WEAK_FIXED_ARRAY_RESULT.p() = tagged.arrow();
    AS_WEAK_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_weak_homomorphic_fixed_array_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut WeakHomomorphicFixedArray {
    _as_weak_homomorphic_fixed_array((*obj).base.ptr())
}

pub unsafe fn _as_weak_homomorphic_fixed_array(ptr: usize) -> *mut *mut WeakHomomorphicFixedArray {
    let tagged = unchecked_cast::<Tagged<WeakHomomorphicFixedArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT.p() = tagged.arrow();
        AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT.p() = tagged.arrow();
    AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT.p()
}

pub static AS_SEQ_ONE_BYTE_STRING_RESULT: rt::Global<*mut SeqOneByteString> = rt::Global::zeroed();

pub static AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT: rt::Global<*mut ClosureFeedbackCellArray> = rt::Global::zeroed();

pub static AS_JS_SYNC_DISPOSABLE_STACK_RESULT: rt::Global<*mut JSSyncDisposableStack> = rt::Global::zeroed();

pub static AS_ODDBALL_RESULT: rt::Global<*mut Oddball> = rt::Global::zeroed();

pub static AS_JS_WEAK_MAP_RESULT: rt::Global<*mut JSWeakMap> = rt::Global::zeroed();

pub static AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT: rt::Global<*mut JSSegmentDataObjectWithIsWordLike> =
    rt::Global::zeroed();

pub static AS_TEMPLATE_LITERAL_OBJECT_RESULT: rt::Global<*mut TemplateLiteralObject> = rt::Global::zeroed();

pub static AS_SEQ_TWO_BYTE_STRING_RESULT: rt::Global<*mut SeqTwoByteString> = rt::Global::zeroed();

pub static AS_BOOLEAN_RESULT: rt::Global<*mut Boolean> = rt::Global::zeroed();

pub static AS_JS_EXTERNAL_OBJECT_RESULT: rt::Global<*mut JSExternalObject> = rt::Global::zeroed();

pub static AS_FUNCTION_TEMPLATE_INFO_RESULT: rt::Global<*mut FunctionTemplateInfo> = rt::Global::zeroed();

pub static AS_SLICED_STRING_RESULT: rt::Global<*mut SlicedString> = rt::Global::zeroed();

pub static AS_COMPILATION_CACHE_TABLE_RESULT: rt::Global<*mut CompilationCacheTable> = rt::Global::zeroed();

pub static AS_PREPARSE_DATA_RESULT: rt::Global<*mut PreparseData> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT: rt::Global<*mut TurboshaftWord32SetType> = rt::Global::zeroed();

pub static AS_ARRAY_LIST_RESULT: rt::Global<*mut ArrayList> = rt::Global::zeroed();

pub static AS_CELL_RESULT: rt::Global<*mut Cell> = rt::Global::zeroed();

pub static AS_WASM_TABLE_OBJECT_RESULT: rt::Global<*mut WasmTableObject> = rt::Global::zeroed();

pub static AS_WASM_TAG_OBJECT_RESULT: rt::Global<*mut WasmTagObject> = rt::Global::zeroed();

pub static AS_WEAK_CELL_RESULT: rt::Global<*mut WeakCell> = rt::Global::zeroed();

pub static AS_EXTERNAL_STRING_RESULT: rt::Global<*mut ExternalString> = rt::Global::zeroed();

pub static AS_JS_WRAPPED_FUNCTION_RESULT: rt::Global<*mut JSWrappedFunction> = rt::Global::zeroed();

pub static AS_JS_PRIMITIVE_WRAPPER_RESULT: rt::Global<*mut JSPrimitiveWrapper> = rt::Global::zeroed();

pub static AS_HEAP_NUMBER_RESULT: rt::Global<*mut HeapNumber> = rt::Global::zeroed();

pub static AS_JS_OBJECT_RESULT: rt::Global<*mut JSObject> = rt::Global::zeroed();

pub static AS_JS_LOCALE_RESULT: rt::Global<*mut JSLocale> = rt::Global::zeroed();

pub static AS_JS_PROXY_RESULT: rt::Global<*mut JSProxy> = rt::Global::zeroed();

pub static AS_JS_GENERATOR_OBJECT_RESULT: rt::Global<*mut JSGeneratorObject> = rt::Global::zeroed();

pub static AS_JS_SHADOW_REALM_RESULT: rt::Global<*mut JSShadowRealm> = rt::Global::zeroed();

pub static AS_JS_ARRAY_ITERATOR_RESULT: rt::Global<*mut JSArrayIterator> = rt::Global::zeroed();

pub static AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT: rt::Global<*mut JSCustomElementsObject> = rt::Global::zeroed();

pub static AS_JS_MODULE_NAMESPACE_RESULT: rt::Global<*mut JSModuleNamespace> = rt::Global::zeroed();

pub static AS_EXTERNAL_ONE_BYTE_STRING_RESULT: rt::Global<*mut ExternalOneByteString> = rt::Global::zeroed();

pub static AS_JS_ARRAY_BUFFER_VIEW_RESULT: rt::Global<*mut JSArrayBufferView> = rt::Global::zeroed();

pub static AS_MAP_RESULT: rt::Global<*mut Map> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT: rt::Global<*mut JSIteratorZipKeyedHelper> = rt::Global::zeroed();

pub static AS_STRING_RESULT: rt::Global<*mut String> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_HELPER_RESULT: rt::Global<*mut JSIteratorHelper> = rt::Global::zeroed();

pub static AS_JS_DATE_TIME_FORMAT_RESULT: rt::Global<*mut JSDateTimeFormat> = rt::Global::zeroed();

pub static AS_TURBOFAN_RANGE_TYPE_RESULT: rt::Global<*mut TurbofanRangeType> = rt::Global::zeroed();

pub static AS_JS_SEGMENTER_RESULT: rt::Global<*mut JSSegmenter> = rt::Global::zeroed();

pub static AS_SMALL_ORDERED_HASH_SET_RESULT: rt::Global<*mut SmallOrderedHashSet> = rt::Global::zeroed();

pub static AS_DEPENDENT_CODE_RESULT: rt::Global<*mut DependentCode> = rt::Global::zeroed();

pub static AS_NATIVE_CONTEXT_RESULT: rt::Global<*mut NativeContext> = rt::Global::zeroed();

pub static AS_WASM_STRING_VIEW_ITER_RESULT: rt::Global<*mut WasmStringViewIter> = rt::Global::zeroed();

pub static AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT: rt::Global<
    *mut JSFunctionOrBoundFunctionOrWrappedFunction,
> = rt::Global::zeroed();

pub static AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT: rt::Global<*mut SmallOrderedNameDictionary> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT: rt::Global<*mut JSTemporalPlainYearMonth> = rt::Global::zeroed();

pub static AS_SORT_STATE_RESULT: rt::Global<*mut SortState> = rt::Global::zeroed();

pub static AS_DICTIONARY_TEMPLATE_INFO_RESULT: rt::Global<*mut DictionaryTemplateInfo> = rt::Global::zeroed();

pub static AS_JS_MAP_RESULT: rt::Global<*mut JSMap> = rt::Global::zeroed();

pub static AS_JS_BOUND_FUNCTION_RESULT: rt::Global<*mut JSBoundFunction> = rt::Global::zeroed();

pub static AS_JS_RAW_JSON_RESULT: rt::Global<*mut JSRawJson> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_TAKE_HELPER_RESULT: rt::Global<*mut JSIteratorTakeHelper> = rt::Global::zeroed();

pub static AS_PROPERTY_ARRAY_RESULT: rt::Global<*mut PropertyArray> = rt::Global::zeroed();

pub static AS_JS_SEGMENT_DATA_OBJECT_RESULT: rt::Global<*mut JSSegmentDataObject> = rt::Global::zeroed();

pub static AS_UNINITIALIZED_HEAP_NUMBER_RESULT: rt::Global<*mut UninitializedHeapNumber> = rt::Global::zeroed();

pub static AS_JS_DATE_RESULT: rt::Global<*mut JSDate> = rt::Global::zeroed();

pub static AS_DEOPTIMIZATION_DATA_RESULT: rt::Global<*mut DeoptimizationData> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_INSTANT_RESULT: rt::Global<*mut JSTemporalInstant> = rt::Global::zeroed();

pub static AS_NUMBER_DICTIONARY_RESULT: rt::Global<*mut NumberDictionary> = rt::Global::zeroed();

pub static AS_WASM_CONTINUATION_OBJECT_RESULT: rt::Global<*mut WasmContinuationObject> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_DROP_HELPER_RESULT: rt::Global<*mut JSIteratorDropHelper> = rt::Global::zeroed();

pub static AS_SEQ_STRING_RESULT: rt::Global<*mut SeqString> = rt::Global::zeroed();

pub static AS_CONS_STRING_RESULT: rt::Global<*mut ConsString> = rt::Global::zeroed();

pub static AS_STRUCT_RESULT: rt::Global<*mut Struct> = rt::Global::zeroed();

pub static AS_SOURCE_TEXT_MODULE_INFO_RESULT: rt::Global<*mut SourceTextModuleInfo> = rt::Global::zeroed();

pub static AS_STRING_SET_RESULT: rt::Global<*mut StringSet> = rt::Global::zeroed();

pub static AS_PROMISE_REACTION_JOB_TASK_RESULT: rt::Global<*mut PromiseReactionJobTask> = rt::Global::zeroed();

pub static AS_JS_COLLECTION_ITERATOR_RESULT: rt::Global<*mut JSCollectionIterator> = rt::Global::zeroed();

pub static AS_INTERCEPTOR_INFO_RESULT: rt::Global<*mut InterceptorInfo> = rt::Global::zeroed();

pub static AS_SMALL_ORDERED_HASH_MAP_RESULT: rt::Global<*mut SmallOrderedHashMap> = rt::Global::zeroed();

pub static AS_TURBOFAN_TYPE_RESULT: rt::Global<*mut TurbofanType> = rt::Global::zeroed();

pub static AS_JS_ARGUMENTS_OBJECT_RESULT: rt::Global<*mut JSArgumentsObject> = rt::Global::zeroed();

pub static AS_THIN_STRING_RESULT: rt::Global<*mut ThinString> = rt::Global::zeroed();

pub static AS_NAME_DICTIONARY_RESULT: rt::Global<*mut NameDictionary> = rt::Global::zeroed();

pub static AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT: rt::Global<*mut TemplateInfoWithProperties> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT: rt::Global<*mut JSIteratorFlatMapHelper> = rt::Global::zeroed();

pub static AS_FEEDBACK_VECTOR_RESULT: rt::Global<*mut FeedbackVector> = rt::Global::zeroed();

pub static AS_JS_ASYNC_DISPOSABLE_STACK_RESULT: rt::Global<*mut JSAsyncDisposableStack> = rt::Global::zeroed();

pub static AS_JS_PLURAL_RULES_RESULT: rt::Global<*mut JSPluralRules> = rt::Global::zeroed();

pub static AS_JS_GLOBAL_OBJECT_RESULT: rt::Global<*mut JSGlobalObject> = rt::Global::zeroed();

pub static AS_JS_FUNCTION_RESULT: rt::Global<*mut JSFunction> = rt::Global::zeroed();

pub static AS_JS_MESSAGE_OBJECT_RESULT: rt::Global<*mut JSMessageObject> = rt::Global::zeroed();

pub static AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT: rt::Global<*mut SloppyArgumentsElements> = rt::Global::zeroed();

pub static AS_JS_MAP_ITERATOR_RESULT: rt::Global<*mut JSMapIterator> = rt::Global::zeroed();

pub static AS_DESCRIPTOR_ARRAY_RESULT: rt::Global<*mut DescriptorArray> = rt::Global::zeroed();

pub static AS_JS_PROMISE_RESULT: rt::Global<*mut JSPromise> = rt::Global::zeroed();

pub static AS_SCRIPT_CONTEXT_TABLE_RESULT: rt::Global<*mut ScriptContextTable> = rt::Global::zeroed();

pub static AS_EXTERNAL_TWO_BYTE_STRING_RESULT: rt::Global<*mut ExternalTwoByteString> = rt::Global::zeroed();

pub static AS_JS_RAB_GSAB_DATA_VIEW_RESULT: rt::Global<*mut JSRabGsabDataView> = rt::Global::zeroed();

pub static AS_EMBEDDER_DATA_ARRAY_RESULT: rt::Global<*mut EmbedderDataArray> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_MAP_HELPER_RESULT: rt::Global<*mut JSIteratorMapHelper> = rt::Global::zeroed();

pub static AS_JS_DETACHED_TYPED_ARRAY_RESULT: rt::Global<*mut JSDetachedTypedArray> = rt::Global::zeroed();

pub static AS_ABSTRACT_CODE_RESULT: rt::Global<*mut AbstractCode> = rt::Global::zeroed();

pub static AS_WASM_EXCEPTION_PACKAGE_RESULT: rt::Global<*mut WasmExceptionPackage> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_FLOAT64_TYPE_RESULT: rt::Global<*mut TurboshaftFloat64Type> = rt::Global::zeroed();

pub static AS_WASM_ARRAY_RESULT: rt::Global<*mut WasmArray> = rt::Global::zeroed();

pub static AS_SCOPE_INFO_RESULT: rt::Global<*mut ScopeInfo> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT: rt::Global<*mut JSTemporalPlainMonthDay> = rt::Global::zeroed();

pub static AS_BIGINT_BASE_RESULT: rt::Global<*mut BigIntBase> = rt::Global::zeroed();

pub static AS_TEMPLATE_INFO_RESULT: rt::Global<*mut TemplateInfo> = rt::Global::zeroed();

pub static AS_WASM_MODULE_OBJECT_RESULT: rt::Global<*mut WasmModuleObject> = rt::Global::zeroed();

pub static AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT: rt::Global<*mut JSFunctionWithPrototype> = rt::Global::zeroed();

pub static AS_BIGINT_RESULT: rt::Global<*mut BigInt> = rt::Global::zeroed();

pub static AS_STORE_HANDLER_RESULT: rt::Global<*mut StoreHandler> = rt::Global::zeroed();

pub static AS_JS_REGEXP_RESULT: rt::Global<*mut JSRegExp> = rt::Global::zeroed();

pub static AS_OBJECT_HASH_SET_RESULT: rt::Global<*mut ObjectHashSet> = rt::Global::zeroed();

pub static AS_EPHEMERON_HASH_TABLE_RESULT: rt::Global<*mut EphemeronHashTable> = rt::Global::zeroed();

pub static AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT: rt::Global<*mut JSFunctionWithoutPrototype> = rt::Global::zeroed();

pub static AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT: rt::Global<*mut OnHeapBasicBlockProfilerData> =
    rt::Global::zeroed();

pub static AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT: rt::Global<*mut TurboshaftFloat64SetType> = rt::Global::zeroed();

pub static AS_ORDERED_NAME_DICTIONARY_RESULT: rt::Global<*mut OrderedNameDictionary> = rt::Global::zeroed();

pub static AS_ORDERED_HASH_SET_RESULT: rt::Global<*mut OrderedHashSet> = rt::Global::zeroed();

pub static AS_WASM_CUSTOM_MAP_RESULT: rt::Global<*mut WasmCustomMap> = rt::Global::zeroed();

pub static AS_OBJECT_TWO_HASH_TABLE_RESULT: rt::Global<*mut ObjectTwoHashTable> = rt::Global::zeroed();

pub static AS_FIXED_ARRAY_BASE_RESULT: rt::Global<*mut FixedArrayBase> = rt::Global::zeroed();

pub static AS_CPP_GC_MANAGED_BASE_RESULT: rt::Global<*mut CppGCManagedBase> = rt::Global::zeroed();

pub static AS_JS_WEAK_SET_RESULT: rt::Global<*mut JSWeakSet> = rt::Global::zeroed();

pub static AS_TURBOFAN_UNION_TYPE_RESULT: rt::Global<*mut TurbofanUnionType> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_FILTER_HELPER_RESULT: rt::Global<*mut JSIteratorFilterHelper> = rt::Global::zeroed();

pub static AS_JS_SET_RESULT: rt::Global<*mut JSSet> = rt::Global::zeroed();

pub static AS_NORMALIZED_MAP_CACHE_RESULT: rt::Global<*mut NormalizedMapCache> = rt::Global::zeroed();

pub static AS_WASM_FAST_API_CALL_DATA_RESULT: rt::Global<*mut WasmFastApiCallData> = rt::Global::zeroed();

pub static AS_JS_DISPLAY_NAMES_RESULT: rt::Global<*mut JSDisplayNames> = rt::Global::zeroed();

pub static AS_CONTEXT_CELL_RESULT: rt::Global<*mut ContextCell> = rt::Global::zeroed();

pub static AS_JS_VALID_ITERATOR_WRAPPER_RESULT: rt::Global<*mut JSValidIteratorWrapper> = rt::Global::zeroed();

pub static AS_JS_NUMBER_FORMAT_RESULT: rt::Global<*mut JSNumberFormat> = rt::Global::zeroed();

pub static AS_FREE_SPACE_RESULT: rt::Global<*mut FreeSpace> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT: rt::Global<*mut TurboshaftWord32RangeType> = rt::Global::zeroed();

pub static AS_NAME_RESULT: rt::Global<*mut Name> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_PLAIN_DATE_RESULT: rt::Global<*mut JSTemporalPlainDate> = rt::Global::zeroed();

pub static AS_JS_GLOBAL_PROXY_RESULT: rt::Global<*mut JSGlobalProxy> = rt::Global::zeroed();

pub static AS_JS_LIST_FORMAT_RESULT: rt::Global<*mut JSListFormat> = rt::Global::zeroed();

pub static AS_TURBOFAN_BITSET_TYPE_RESULT: rt::Global<*mut TurbofanBitsetType> = rt::Global::zeroed();

pub static AS_SYMBOL_RESULT: rt::Global<*mut Symbol> = rt::Global::zeroed();

pub static AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT: rt::Global<*mut JSDataViewOrRabGsabDataView> =
    rt::Global::zeroed();

pub static AS_OBJECT_HASH_TABLE_RESULT: rt::Global<*mut ObjectHashTable> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT: rt::Global<*mut TurboshaftWord64RangeType> = rt::Global::zeroed();

pub static AS_FOREIGN_RESULT: rt::Global<*mut Foreign> = rt::Global::zeroed();

pub static AS_TRANSITION_ARRAY_RESULT: rt::Global<*mut TransitionArray> = rt::Global::zeroed();

pub static AS_JS_SEGMENTS_RESULT: rt::Global<*mut JSSegments> = rt::Global::zeroed();

pub static AS_CONTEXT_RESULT: rt::Global<*mut Context> = rt::Global::zeroed();

pub static AS_GC_SAFE_CODE_RESULT: rt::Global<*mut GcSafeCode> = rt::Global::zeroed();

pub static AS_DOUBLE_STRING_CACHE_RESULT: rt::Global<*mut DoubleStringCache> = rt::Global::zeroed();

pub static AS_PRIMITIVE_HEAP_OBJECT_RESULT: rt::Global<*mut PrimitiveHeapObject> = rt::Global::zeroed();

pub static AS_SYNTHETIC_MODULE_RESULT: rt::Global<*mut SyntheticModule> = rt::Global::zeroed();

pub static AS_JS_FINALIZATION_REGISTRY_RESULT: rt::Global<*mut JSFinalizationRegistry> = rt::Global::zeroed();

pub static AS_DATA_HANDLER_RESULT: rt::Global<*mut DataHandler> = rt::Global::zeroed();

pub static AS_WASM_OBJECT_RESULT: rt::Global<*mut WasmObject> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT: rt::Global<*mut JSTemporalZonedDateTime> = rt::Global::zeroed();

pub static AS_LOAD_HANDLER_RESULT: rt::Global<*mut LoadHandler> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_HELPER_SIMPLE_RESULT: rt::Global<*mut JSIteratorHelperSimple> = rt::Global::zeroed();

pub static AS_SWISS_NAME_DICTIONARY_RESULT: rt::Global<*mut SwissNameDictionary> = rt::Global::zeroed();

pub static AS_WASM_TYPE_INFO_RESULT: rt::Global<*mut WasmTypeInfo> = rt::Global::zeroed();

pub static AS_REGEXP_MATCH_INFO_RESULT: rt::Global<*mut RegExpMatchInfo> = rt::Global::zeroed();

pub static AS_SIMPLE_NAME_DICTIONARY_RESULT: rt::Global<*mut SimpleNameDictionary> = rt::Global::zeroed();

pub static AS_PROPERTY_CELL_RESULT: rt::Global<*mut PropertyCell> = rt::Global::zeroed();

pub static AS_SOURCE_TEXT_MODULE_RESULT: rt::Global<*mut SourceTextModule> = rt::Global::zeroed();

pub static AS_FEEDBACK_CELL_RESULT: rt::Global<*mut FeedbackCell> = rt::Global::zeroed();

pub static AS_MODULE_RESULT: rt::Global<*mut Module> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD64_TYPE_RESULT: rt::Global<*mut TurboshaftWord64Type> = rt::Global::zeroed();

pub static AS_JS_RECEIVER_RESULT: rt::Global<*mut JSReceiver> = rt::Global::zeroed();

pub static AS_JS_WEAK_REF_RESULT: rt::Global<*mut JSWeakRef> = rt::Global::zeroed();

pub static AS_JS_ARRAY_BUFFER_RESULT: rt::Global<*mut JSArrayBuffer> = rt::Global::zeroed();

pub static AS_FEEDBACK_METADATA_RESULT: rt::Global<*mut FeedbackMetadata> = rt::Global::zeroed();

pub static AS_JS_DISPOSABLE_STACK_BASE_RESULT: rt::Global<*mut JSDisposableStackBase> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD32_TYPE_RESULT: rt::Global<*mut TurboshaftWord32Type> = rt::Global::zeroed();

pub static AS_ACCESSOR_INFO_RESULT: rt::Global<*mut AccessorInfo> = rt::Global::zeroed();

pub static AS_WASM_VALUE_OBJECT_RESULT: rt::Global<*mut WasmValueObject> = rt::Global::zeroed();

pub static AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT: rt::Global<*mut ObjectBoilerplateDescription> =
    rt::Global::zeroed();

pub static AS_FIXED_ARRAY_RESULT: rt::Global<*mut FixedArray> = rt::Global::zeroed();

pub static AS_ORDERED_HASH_MAP_RESULT: rt::Global<*mut OrderedHashMap> = rt::Global::zeroed();

pub static AS_HOLE_RESULT: rt::Global<*mut Hole> = rt::Global::zeroed();

pub static AS_JS_ASYNC_FUNCTION_OBJECT_RESULT: rt::Global<*mut JSAsyncFunctionObject> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT: rt::Global<*mut JSTemporalPlainDateTime> = rt::Global::zeroed();

pub static AS_WEAK_ARRAY_LIST_RESULT: rt::Global<*mut WeakArrayList> = rt::Global::zeroed();

pub static AS_JS_WEAK_COLLECTION_RESULT: rt::Global<*mut JSWeakCollection> = rt::Global::zeroed();

pub static AS_MEGA_DOM_HANDLER_RESULT: rt::Global<*mut MegaDomHandler> = rt::Global::zeroed();

pub static AS_JS_ARRAY_RESULT: rt::Global<*mut JSArray> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_ZIP_HELPER_RESULT: rt::Global<*mut JSIteratorZipHelper> = rt::Global::zeroed();

pub static AS_WASM_NULL_RESULT: rt::Global<*mut WasmNull> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_DURATION_RESULT: rt::Global<*mut JSTemporalDuration> = rt::Global::zeroed();

pub static AS_ALLOCATION_SITE_RESULT: rt::Global<*mut AllocationSite> = rt::Global::zeroed();

pub static AS_WASM_GLOBAL_OBJECT_RESULT: rt::Global<*mut WasmGlobalObject> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT: rt::Global<*mut TurboshaftFloat64RangeType> = rt::Global::zeroed();

pub static AS_COVERAGE_INFO_RESULT: rt::Global<*mut CoverageInfo> = rt::Global::zeroed();

pub static AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT: rt::Global<*mut TurbofanHeapConstantType> = rt::Global::zeroed();

pub static AS_JS_ASYNC_GENERATOR_OBJECT_RESULT: rt::Global<*mut JSAsyncGeneratorObject> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_PLAIN_TIME_RESULT: rt::Global<*mut JSTemporalPlainTime> = rt::Global::zeroed();

pub static AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT: rt::Global<*mut CppHeapExternalObject> = rt::Global::zeroed();

pub static AS_WASM_MEMORY_OBJECT_RESULT: rt::Global<*mut WasmMemoryObject> = rt::Global::zeroed();

pub static AS_WASM_CUSTOM_MAP_WRAPPER_RESULT: rt::Global<*mut WasmCustomMapWrapper> = rt::Global::zeroed();

pub static AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT: rt::Global<*mut JSAsyncFromSyncIterator> = rt::Global::zeroed();

pub static AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT: rt::Global<*mut TurbofanOtherNumberConstantType> =
    rt::Global::zeroed();

pub static AS_REGISTERED_SYMBOL_TABLE_RESULT: rt::Global<*mut RegisteredSymbolTable> = rt::Global::zeroed();

pub static AS_JS_SEGMENT_ITERATOR_RESULT: rt::Global<*mut JSSegmentIterator> = rt::Global::zeroed();

pub static AS_WASM_FUNC_REF_RESULT: rt::Global<*mut WasmFuncRef> = rt::Global::zeroed();

pub static AS_JS_DATA_VIEW_RESULT: rt::Global<*mut JSDataView> = rt::Global::zeroed();

pub static AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT: rt::Global<*mut JSObjectWithEmbedderSlots> = rt::Global::zeroed();

pub static AS_JS_REGEXP_STRING_ITERATOR_RESULT: rt::Global<*mut JSRegExpStringIterator> = rt::Global::zeroed();

pub static AS_WASM_INSTANCE_OBJECT_RESULT: rt::Global<*mut WasmInstanceObject> = rt::Global::zeroed();

pub static AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT: rt::Global<*mut JSDeferredModuleNamespace> = rt::Global::zeroed();

pub static AS_HASH_SEED_WRAPPER_RESULT: rt::Global<*mut HashSeedWrapper> = rt::Global::zeroed();

pub static AS_WASM_STRUCT_RESULT: rt::Global<*mut WasmStruct> = rt::Global::zeroed();

pub static AS_JS_COLLATOR_RESULT: rt::Global<*mut JSCollator> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_TYPE_RESULT: rt::Global<*mut TurboshaftType> = rt::Global::zeroed();

pub static AS_JS_RELATIVE_TIME_FORMAT_RESULT: rt::Global<*mut JSRelativeTimeFormat> = rt::Global::zeroed();

pub static AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT: rt::Global<*mut JSAPIObjectWithEmbedderSlots> =
    rt::Global::zeroed();

pub static AS_SHARED_FUNCTION_INFO_RESULT: rt::Global<*mut SharedFunctionInfo> = rt::Global::zeroed();

pub static AS_JS_COLLECTION_RESULT: rt::Global<*mut JSCollection> = rt::Global::zeroed();

pub static AS_JS_STRING_ITERATOR_RESULT: rt::Global<*mut JSStringIterator> = rt::Global::zeroed();

pub static AS_JS_SPECIAL_OBJECT_RESULT: rt::Global<*mut JSSpecialObject> = rt::Global::zeroed();

pub static AS_INTERNALIZED_STRING_RESULT: rt::Global<*mut InternalizedString> = rt::Global::zeroed();

pub static AS_MICROTASK_RESULT: rt::Global<*mut Microtask> = rt::Global::zeroed();

pub static AS_NAME_TO_INDEX_HASH_TABLE_RESULT: rt::Global<*mut NameToIndexHashTable> = rt::Global::zeroed();

pub static AS_WEAK_FIXED_ARRAY_RESULT: rt::Global<*mut WeakFixedArray> = rt::Global::zeroed();

pub static AS_JSV8_BREAK_ITERATOR_RESULT: rt::Global<*mut JSV8BreakIterator> = rt::Global::zeroed();

pub static AS_BYTE_ARRAY_RESULT: rt::Global<*mut ByteArray> = rt::Global::zeroed();

pub static AS_FIXED_DOUBLE_ARRAY_RESULT: rt::Global<*mut FixedDoubleArray> = rt::Global::zeroed();

pub static AS_FIXED_ARRAY_EXACT_RESULT: rt::Global<*mut FixedArrayExact> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT: rt::Global<*mut TurboshaftWord64SetType> = rt::Global::zeroed();

pub static AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT: rt::Global<*mut WeakHomomorphicFixedArray> = rt::Global::zeroed();

pub static AS_JS_TYPED_ARRAY_RESULT: rt::Global<*mut JSTypedArray> = rt::Global::zeroed();

pub static AS_JS_SET_ITERATOR_RESULT: rt::Global<*mut JSSetIterator> = rt::Global::zeroed();

pub static AS_SIMPLE_NUMBER_DICTIONARY_RESULT: rt::Global<*mut SimpleNumberDictionary> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_CONCAT_HELPER_RESULT: rt::Global<*mut JSIteratorConcatHelper> = rt::Global::zeroed();

pub static AS_WASM_RESUME_DATA_RESULT: rt::Global<*mut WasmResumeData> = rt::Global::zeroed();

pub static AS_WASM_STACK_OBJECT_RESULT: rt::Global<*mut WasmStackObject> = rt::Global::zeroed();

pub static AS_OBJECT_TEMPLATE_INFO_RESULT: rt::Global<*mut ObjectTemplateInfo> = rt::Global::zeroed();

pub static AS_WASM_SUSPENDING_OBJECT_RESULT: rt::Global<*mut WasmSuspendingObject> = rt::Global::zeroed();

pub static AS_GLOBAL_DICTIONARY_RESULT: rt::Global<*mut GlobalDictionary> = rt::Global::zeroed();

pub static AS_JS_DURATION_FORMAT_RESULT: rt::Global<*mut JSDurationFormat> = rt::Global::zeroed();

pub static AS_TEMPLATE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_FAST_API_CALL_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNINITIALIZED_HEAP_NUMBER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_CONCAT_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NUMBER_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NAME_TO_INDEX_HASH_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SEQ_ONE_BYTE_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DEOPTIMIZATION_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_WRAPPED_FUNCTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_PROMISE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_WEAK_REF_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_INTERCEPTOR_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_MAP_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FOREIGN_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_MICROTASK_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_BOUND_FUNCTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_GLOBAL_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SORT_STATE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_DURATION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DISPOSABLE_STACK_BASE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SCOPE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NATIVE_CONTEXT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_CUSTOM_MAP_WRAPPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_FLOAT64_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SYMBOL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FIXED_DOUBLE_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_REGEXP_STRING_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_CUSTOM_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CPP_GC_MANAGED_BASE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_TAG_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_GLOBAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DURATION_FORMAT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_OBJECT_HASH_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_PLAIN_DATE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SEQ_TWO_BYTE_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SYNC_DISPOSABLE_STACK_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FIXED_ARRAY_BASE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_BIGINT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_VALID_ITERATOR_WRAPPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DICTIONARY_TEMPLATE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FEEDBACK_METADATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_FILTER_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DATA_HANDLER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SEQ_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EXTERNAL_TWO_BYTE_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PREPARSE_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CONTEXT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ORDERED_HASH_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_BYTE_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SPECIAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRANSITION_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CELL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SIMPLE_NAME_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_BOOLEAN_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SLICED_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_EXCEPTION_PACKAGE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_STACK_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ABSTRACT_CODE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_GLOBAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ODDBALL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FIXED_ARRAY_EXACT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_STRUCT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_STORE_HANDLER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NAME_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_MODULE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_COVERAGE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_GC_SAFE_CODE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_STRUCT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PROPERTY_CELL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NORMALIZED_MAP_CACHE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_STRING_VIEW_ITER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_INTERNALIZED_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_COLLECTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EXTERNAL_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SMALL_ORDERED_HASH_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_MAP_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_BIGINT_BASE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_MODULE_NAMESPACE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SHARED_FUNCTION_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ARRAY_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ORDERED_NAME_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_STRING_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_RELATIVE_TIME_FORMAT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_NULL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_PROXY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TEMPLATE_LITERAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_TYPE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ARRAY_BUFFER_VIEW_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JSV8_BREAK_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD64_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_STRING_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_LIST_FORMAT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_PLURAL_RULES_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SEGMENT_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_CONTINUATION_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DATE_TIME_FORMAT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EXTERNAL_ONE_BYTE_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ASYNC_GENERATOR_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ARRAY_LIST_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DOUBLE_STRING_CACHE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FREE_SPACE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_LOAD_HANDLER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DATE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_NUMBER_FORMAT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_OBJECT_TEMPLATE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_VALUE_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_HOLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NAME_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SIMPLE_NUMBER_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_UNION_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_TABLE_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FEEDBACK_VECTOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WEAK_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DETACHED_TYPED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_RECEIVER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_INSTANT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_OBJECT_TWO_HASH_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DESCRIPTOR_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_COLLECTION_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_WEAK_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ASYNC_FUNCTION_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SOURCE_TEXT_MODULE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PROMISE_REACTION_JOB_TASK_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_FUNCTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FUNCTION_TEMPLATE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SHADOW_REALM_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_PLAIN_TIME_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_MEGA_DOM_HANDLER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SMALL_ORDERED_HASH_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_WEAK_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EPHEMERON_HASH_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ORDERED_HASH_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_MODULE_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_WEAK_COLLECTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ASYNC_DISPOSABLE_STACK_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_DROP_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_REGEXP_MATCH_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_HASH_SEED_WRAPPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ACCESSOR_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ARRAY_BUFFER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PRIMITIVE_HEAP_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SWISS_NAME_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD32_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_RESUME_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SEGMENTER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_SUSPENDING_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_RAW_JSON_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ARGUMENTS_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_MESSAGE_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SOURCE_TEXT_MODULE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DISPLAY_NAMES_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DEPENDENT_CODE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_FUNC_REF_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_HELPER_SIMPLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SYNTHETIC_MODULE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WEAK_ARRAY_LIST_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_RANGE_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SCRIPT_CONTEXT_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_THIN_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_EXTERNAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_RAB_GSAB_DATA_VIEW_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_INSTANCE_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SET_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_REGEXP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_FINALIZATION_REGISTRY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CONTEXT_CELL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_TAKE_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ALLOCATION_SITE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_REGISTERED_SYMBOL_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DATA_VIEW_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SEGMENT_DATA_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_MEMORY_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_HEAP_NUMBER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_COLLATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TYPED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_LOCALE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PROPERTY_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WEAK_CELL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FEEDBACK_CELL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_COMPILATION_CACHE_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_ZIP_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CONS_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_PRIMITIVE_WRAPPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EMBEDDER_DATA_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_OBJECT_HASH_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SEGMENTS_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_GENERATOR_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_BITSET_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_GLOBAL_PROXY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn _as_atom_regexp_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut AtomRegExpData {
    _as_atom_regexp_data((*obj).base.ptr())
}

pub unsafe fn _as_atom_regexp_data(ptr: usize) -> *mut *mut AtomRegExpData {
    let tagged = unchecked_cast::<Tagged<AtomRegExpData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_ATOM_REGEXP_DATA_RESULT_GUARD.begin() {
        *AS_ATOM_REGEXP_DATA_RESULT.p() = tagged.arrow();
        AS_ATOM_REGEXP_DATA_RESULT_GUARD.end();
    }
    *AS_ATOM_REGEXP_DATA_RESULT.p() = tagged.arrow();
    AS_ATOM_REGEXP_DATA_RESULT.p()
}

pub unsafe fn _as_bytecode_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut BytecodeArray {
    _as_bytecode_array((*obj).base.ptr())
}

pub unsafe fn _as_bytecode_array(ptr: usize) -> *mut *mut BytecodeArray {
    let tagged = unchecked_cast::<Tagged<BytecodeArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_BYTECODE_ARRAY_RESULT_GUARD.begin() {
        *AS_BYTECODE_ARRAY_RESULT.p() = tagged.arrow();
        AS_BYTECODE_ARRAY_RESULT_GUARD.end();
    }
    *AS_BYTECODE_ARRAY_RESULT.p() = tagged.arrow();
    AS_BYTECODE_ARRAY_RESULT.p()
}

pub unsafe fn _as_code_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Code { _as_code((*obj).base.ptr()) }

pub unsafe fn _as_code(ptr: usize) -> *mut *mut Code {
    let tagged = unchecked_cast::<Tagged<Code>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_CODE_RESULT_GUARD.begin() {
        *AS_CODE_RESULT.p() = tagged.arrow();
        AS_CODE_RESULT_GUARD.end();
    }
    *AS_CODE_RESULT.p() = tagged.arrow();
    AS_CODE_RESULT.p()
}

pub unsafe fn _as_debug_info_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut DebugInfo {
    _as_debug_info((*obj).base.ptr())
}

pub unsafe fn _as_debug_info(ptr: usize) -> *mut *mut DebugInfo {
    let tagged = unchecked_cast::<Tagged<DebugInfo>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_DEBUG_INFO_RESULT_GUARD.begin() {
        *AS_DEBUG_INFO_RESULT.p() = tagged.arrow();
        AS_DEBUG_INFO_RESULT_GUARD.end();
    }
    *AS_DEBUG_INFO_RESULT.p() = tagged.arrow();
    AS_DEBUG_INFO_RESULT.p()
}

pub unsafe fn _as_exposed_trusted_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ExposedTrustedObject {
    _as_exposed_trusted_object((*obj).base.ptr())
}

pub unsafe fn _as_exposed_trusted_object(ptr: usize) -> *mut *mut ExposedTrustedObject {
    let tagged = unchecked_cast::<Tagged<ExposedTrustedObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_EXPOSED_TRUSTED_OBJECT_RESULT_GUARD.begin() {
        *AS_EXPOSED_TRUSTED_OBJECT_RESULT.p() = tagged.arrow();
        AS_EXPOSED_TRUSTED_OBJECT_RESULT_GUARD.end();
    }
    *AS_EXPOSED_TRUSTED_OBJECT_RESULT.p() = tagged.arrow();
    AS_EXPOSED_TRUSTED_OBJECT_RESULT.p()
}

pub unsafe fn _as_instruction_stream_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut InstructionStream {
    _as_instruction_stream((*obj).base.ptr())
}

pub unsafe fn _as_instruction_stream(ptr: usize) -> *mut *mut InstructionStream {
    let tagged = unchecked_cast::<Tagged<InstructionStream>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_INSTRUCTION_STREAM_RESULT_GUARD.begin() {
        *AS_INSTRUCTION_STREAM_RESULT.p() = tagged.arrow();
        AS_INSTRUCTION_STREAM_RESULT_GUARD.end();
    }
    *AS_INSTRUCTION_STREAM_RESULT.p() = tagged.arrow();
    AS_INSTRUCTION_STREAM_RESULT.p()
}

pub unsafe fn _as_interpreter_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut InterpreterData {
    _as_interpreter_data((*obj).base.ptr())
}

pub unsafe fn _as_interpreter_data(ptr: usize) -> *mut *mut InterpreterData {
    let tagged = unchecked_cast::<Tagged<InterpreterData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_INTERPRETER_DATA_RESULT_GUARD.begin() {
        *AS_INTERPRETER_DATA_RESULT.p() = tagged.arrow();
        AS_INTERPRETER_DATA_RESULT_GUARD.end();
    }
    *AS_INTERPRETER_DATA_RESULT.p() = tagged.arrow();
    AS_INTERPRETER_DATA_RESULT.p()
}

pub unsafe fn _as_ir_regexp_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut IrRegExpData {
    _as_ir_regexp_data((*obj).base.ptr())
}

pub unsafe fn _as_ir_regexp_data(ptr: usize) -> *mut *mut IrRegExpData {
    let tagged = unchecked_cast::<Tagged<IrRegExpData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_IR_REGEXP_DATA_RESULT_GUARD.begin() {
        *AS_IR_REGEXP_DATA_RESULT.p() = tagged.arrow();
        AS_IR_REGEXP_DATA_RESULT_GUARD.end();
    }
    *AS_IR_REGEXP_DATA_RESULT.p() = tagged.arrow();
    AS_IR_REGEXP_DATA_RESULT.p()
}

pub unsafe fn _as_protected_fixed_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut ProtectedFixedArray {
    _as_protected_fixed_array((*obj).base.ptr())
}

pub unsafe fn _as_protected_fixed_array(ptr: usize) -> *mut *mut ProtectedFixedArray {
    let tagged = unchecked_cast::<Tagged<ProtectedFixedArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_PROTECTED_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_PROTECTED_FIXED_ARRAY_RESULT.p() = tagged.arrow();
        AS_PROTECTED_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_PROTECTED_FIXED_ARRAY_RESULT.p() = tagged.arrow();
    AS_PROTECTED_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_protected_weak_fixed_array_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut ProtectedWeakFixedArray {
    _as_protected_weak_fixed_array((*obj).base.ptr())
}

pub unsafe fn _as_protected_weak_fixed_array(ptr: usize) -> *mut *mut ProtectedWeakFixedArray {
    let tagged = unchecked_cast::<Tagged<ProtectedWeakFixedArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT.p() = tagged.arrow();
        AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT.p() = tagged.arrow();
    AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_regexp_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut RegExpData {
    _as_regexp_data((*obj).base.ptr())
}

pub unsafe fn _as_regexp_data(ptr: usize) -> *mut *mut RegExpData {
    let tagged = unchecked_cast::<Tagged<RegExpData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_REGEXP_DATA_RESULT_GUARD.begin() {
        *AS_REGEXP_DATA_RESULT.p() = tagged.arrow();
        AS_REGEXP_DATA_RESULT_GUARD.end();
    }
    *AS_REGEXP_DATA_RESULT.p() = tagged.arrow();
    AS_REGEXP_DATA_RESULT.p()
}

pub unsafe fn _as_shared_function_info_wrapper_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut SharedFunctionInfoWrapper {
    _as_shared_function_info_wrapper((*obj).base.ptr())
}

pub unsafe fn _as_shared_function_info_wrapper(ptr: usize) -> *mut *mut SharedFunctionInfoWrapper {
    let tagged = unchecked_cast::<Tagged<SharedFunctionInfoWrapper>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT_GUARD.begin() {
        *AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT.p() = tagged.arrow();
        AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT_GUARD.end();
    }
    *AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT.p() = tagged.arrow();
    AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT.p()
}

pub unsafe fn _as_trusted_byte_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TrustedByteArray {
    _as_trusted_byte_array((*obj).base.ptr())
}

pub unsafe fn _as_trusted_byte_array(ptr: usize) -> *mut *mut TrustedByteArray {
    let tagged = unchecked_cast::<Tagged<TrustedByteArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TRUSTED_BYTE_ARRAY_RESULT_GUARD.begin() {
        *AS_TRUSTED_BYTE_ARRAY_RESULT.p() = tagged.arrow();
        AS_TRUSTED_BYTE_ARRAY_RESULT_GUARD.end();
    }
    *AS_TRUSTED_BYTE_ARRAY_RESULT.p() = tagged.arrow();
    AS_TRUSTED_BYTE_ARRAY_RESULT.p()
}

pub unsafe fn _as_trusted_fixed_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TrustedFixedArray {
    _as_trusted_fixed_array((*obj).base.ptr())
}

pub unsafe fn _as_trusted_fixed_array(ptr: usize) -> *mut *mut TrustedFixedArray {
    let tagged = unchecked_cast::<Tagged<TrustedFixedArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TRUSTED_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_TRUSTED_FIXED_ARRAY_RESULT.p() = tagged.arrow();
        AS_TRUSTED_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_TRUSTED_FIXED_ARRAY_RESULT.p() = tagged.arrow();
    AS_TRUSTED_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_trusted_fixed_array_base_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TrustedFixedArrayBase {
    _as_trusted_fixed_array_base((*obj).base.ptr())
}

pub unsafe fn _as_trusted_fixed_array_base(ptr: usize) -> *mut *mut TrustedFixedArrayBase {
    let tagged = unchecked_cast::<Tagged<TrustedFixedArrayBase>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TRUSTED_FIXED_ARRAY_BASE_RESULT_GUARD.begin() {
        *AS_TRUSTED_FIXED_ARRAY_BASE_RESULT.p() = tagged.arrow();
        AS_TRUSTED_FIXED_ARRAY_BASE_RESULT_GUARD.end();
    }
    *AS_TRUSTED_FIXED_ARRAY_BASE_RESULT.p() = tagged.arrow();
    AS_TRUSTED_FIXED_ARRAY_BASE_RESULT.p()
}

pub unsafe fn _as_trusted_foreign_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TrustedForeign {
    _as_trusted_foreign((*obj).base.ptr())
}

pub unsafe fn _as_trusted_foreign(ptr: usize) -> *mut *mut TrustedForeign {
    let tagged = unchecked_cast::<Tagged<TrustedForeign>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TRUSTED_FOREIGN_RESULT_GUARD.begin() {
        *AS_TRUSTED_FOREIGN_RESULT.p() = tagged.arrow();
        AS_TRUSTED_FOREIGN_RESULT_GUARD.end();
    }
    *AS_TRUSTED_FOREIGN_RESULT.p() = tagged.arrow();
    AS_TRUSTED_FOREIGN_RESULT.p()
}

pub unsafe fn _as_trusted_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TrustedObject {
    _as_trusted_object((*obj).base.ptr())
}

pub unsafe fn _as_trusted_object(ptr: usize) -> *mut *mut TrustedObject {
    let tagged = unchecked_cast::<Tagged<TrustedObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TRUSTED_OBJECT_RESULT_GUARD.begin() {
        *AS_TRUSTED_OBJECT_RESULT.p() = tagged.arrow();
        AS_TRUSTED_OBJECT_RESULT_GUARD.end();
    }
    *AS_TRUSTED_OBJECT_RESULT.p() = tagged.arrow();
    AS_TRUSTED_OBJECT_RESULT.p()
}

pub unsafe fn _as_trusted_weak_fixed_array_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut TrustedWeakFixedArray {
    _as_trusted_weak_fixed_array((*obj).base.ptr())
}

pub unsafe fn _as_trusted_weak_fixed_array(ptr: usize) -> *mut *mut TrustedWeakFixedArray {
    let tagged = unchecked_cast::<Tagged<TrustedWeakFixedArray>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT.p() = tagged.arrow();
        AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT.p() = tagged.arrow();
    AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_uncompiled_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut UncompiledData {
    _as_uncompiled_data((*obj).base.ptr())
}

pub unsafe fn _as_uncompiled_data(ptr: usize) -> *mut *mut UncompiledData {
    let tagged = unchecked_cast::<Tagged<UncompiledData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_UNCOMPILED_DATA_RESULT_GUARD.begin() {
        *AS_UNCOMPILED_DATA_RESULT.p() = tagged.arrow();
        AS_UNCOMPILED_DATA_RESULT_GUARD.end();
    }
    *AS_UNCOMPILED_DATA_RESULT.p() = tagged.arrow();
    AS_UNCOMPILED_DATA_RESULT.p()
}

pub unsafe fn _as_uncompiled_data_with_preparse_data_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut UncompiledDataWithPreparseData {
    _as_uncompiled_data_with_preparse_data((*obj).base.ptr())
}

pub unsafe fn _as_uncompiled_data_with_preparse_data(ptr: usize) -> *mut *mut UncompiledDataWithPreparseData {
    let tagged = unchecked_cast::<Tagged<UncompiledDataWithPreparseData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT_GUARD.begin() {
        *AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT.p() = tagged.arrow();
        AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT_GUARD.end();
    }
    *AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT.p() = tagged.arrow();
    AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT.p()
}

pub unsafe fn _as_uncompiled_data_with_preparse_data_and_job_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut UncompiledDataWithPreparseDataAndJob {
    _as_uncompiled_data_with_preparse_data_and_job((*obj).base.ptr())
}

pub unsafe fn _as_uncompiled_data_with_preparse_data_and_job(
    ptr: usize,
) -> *mut *mut UncompiledDataWithPreparseDataAndJob {
    let tagged =
        unchecked_cast::<Tagged<UncompiledDataWithPreparseDataAndJob>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT_GUARD.begin() {
        *AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT.p() = tagged.arrow();
        AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT_GUARD.end();
    }
    *AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT.p() = tagged.arrow();
    AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT.p()
}

pub unsafe fn _as_uncompiled_data_without_preparse_data_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut UncompiledDataWithoutPreparseData {
    _as_uncompiled_data_without_preparse_data((*obj).base.ptr())
}

pub unsafe fn _as_uncompiled_data_without_preparse_data(ptr: usize) -> *mut *mut UncompiledDataWithoutPreparseData {
    let tagged =
        unchecked_cast::<Tagged<UncompiledDataWithoutPreparseData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT_GUARD.begin() {
        *AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT.p() = tagged.arrow();
        AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT_GUARD.end();
    }
    *AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT.p() = tagged.arrow();
    AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT.p()
}

pub unsafe fn _as_uncompiled_data_without_preparse_data_with_job_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut UncompiledDataWithoutPreparseDataWithJob {
    _as_uncompiled_data_without_preparse_data_with_job((*obj).base.ptr())
}

pub unsafe fn _as_uncompiled_data_without_preparse_data_with_job(
    ptr: usize,
) -> *mut *mut UncompiledDataWithoutPreparseDataWithJob {
    let tagged =
        unchecked_cast::<Tagged<UncompiledDataWithoutPreparseDataWithJob>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT_GUARD.begin() {
        *AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT.p() = tagged.arrow();
        AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT_GUARD.end();
    }
    *AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT.p() = tagged.arrow();
    AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT.p()
}

pub unsafe fn _as_wasm_capi_function_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmCapiFunctionData {
    _as_wasm_capi_function_data((*obj).base.ptr())
}

pub unsafe fn _as_wasm_capi_function_data(ptr: usize) -> *mut *mut WasmCapiFunctionData {
    let tagged = unchecked_cast::<Tagged<WasmCapiFunctionData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_CAPI_FUNCTION_DATA_RESULT_GUARD.begin() {
        *AS_WASM_CAPI_FUNCTION_DATA_RESULT.p() = tagged.arrow();
        AS_WASM_CAPI_FUNCTION_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_CAPI_FUNCTION_DATA_RESULT.p() = tagged.arrow();
    AS_WASM_CAPI_FUNCTION_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_dispatch_table_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmDispatchTable {
    _as_wasm_dispatch_table((*obj).base.ptr())
}

pub unsafe fn _as_wasm_dispatch_table(ptr: usize) -> *mut *mut WasmDispatchTable {
    let tagged = unchecked_cast::<Tagged<WasmDispatchTable>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_DISPATCH_TABLE_RESULT_GUARD.begin() {
        *AS_WASM_DISPATCH_TABLE_RESULT.p() = tagged.arrow();
        AS_WASM_DISPATCH_TABLE_RESULT_GUARD.end();
    }
    *AS_WASM_DISPATCH_TABLE_RESULT.p() = tagged.arrow();
    AS_WASM_DISPATCH_TABLE_RESULT.p()
}

pub unsafe fn _as_wasm_dispatch_table_for_imports_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut WasmDispatchTableForImports {
    _as_wasm_dispatch_table_for_imports((*obj).base.ptr())
}

pub unsafe fn _as_wasm_dispatch_table_for_imports(ptr: usize) -> *mut *mut WasmDispatchTableForImports {
    let tagged = unchecked_cast::<Tagged<WasmDispatchTableForImports>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT_GUARD.begin() {
        *AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT.p() = tagged.arrow();
        AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT_GUARD.end();
    }
    *AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT.p() = tagged.arrow();
    AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT.p()
}

pub unsafe fn _as_wasm_exported_function_data_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut WasmExportedFunctionData {
    _as_wasm_exported_function_data((*obj).base.ptr())
}

pub unsafe fn _as_wasm_exported_function_data(ptr: usize) -> *mut *mut WasmExportedFunctionData {
    let tagged = unchecked_cast::<Tagged<WasmExportedFunctionData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_EXPORTED_FUNCTION_DATA_RESULT_GUARD.begin() {
        *AS_WASM_EXPORTED_FUNCTION_DATA_RESULT.p() = tagged.arrow();
        AS_WASM_EXPORTED_FUNCTION_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_EXPORTED_FUNCTION_DATA_RESULT.p() = tagged.arrow();
    AS_WASM_EXPORTED_FUNCTION_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_function_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmFunctionData {
    _as_wasm_function_data((*obj).base.ptr())
}

pub unsafe fn _as_wasm_function_data(ptr: usize) -> *mut *mut WasmFunctionData {
    let tagged = unchecked_cast::<Tagged<WasmFunctionData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_FUNCTION_DATA_RESULT_GUARD.begin() {
        *AS_WASM_FUNCTION_DATA_RESULT.p() = tagged.arrow();
        AS_WASM_FUNCTION_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_FUNCTION_DATA_RESULT.p() = tagged.arrow();
    AS_WASM_FUNCTION_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_import_data_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmImportData {
    _as_wasm_import_data((*obj).base.ptr())
}

pub unsafe fn _as_wasm_import_data(ptr: usize) -> *mut *mut WasmImportData {
    let tagged = unchecked_cast::<Tagged<WasmImportData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_IMPORT_DATA_RESULT_GUARD.begin() {
        *AS_WASM_IMPORT_DATA_RESULT.p() = tagged.arrow();
        AS_WASM_IMPORT_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_IMPORT_DATA_RESULT.p() = tagged.arrow();
    AS_WASM_IMPORT_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_internal_function_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmInternalFunction {
    _as_wasm_internal_function((*obj).base.ptr())
}

pub unsafe fn _as_wasm_internal_function(ptr: usize) -> *mut *mut WasmInternalFunction {
    let tagged = unchecked_cast::<Tagged<WasmInternalFunction>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_INTERNAL_FUNCTION_RESULT_GUARD.begin() {
        *AS_WASM_INTERNAL_FUNCTION_RESULT.p() = tagged.arrow();
        AS_WASM_INTERNAL_FUNCTION_RESULT_GUARD.end();
    }
    *AS_WASM_INTERNAL_FUNCTION_RESULT.p() = tagged.arrow();
    AS_WASM_INTERNAL_FUNCTION_RESULT.p()
}

pub unsafe fn _as_wasm_suspender_object_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut WasmSuspenderObject {
    _as_wasm_suspender_object((*obj).base.ptr())
}

pub unsafe fn _as_wasm_suspender_object(ptr: usize) -> *mut *mut WasmSuspenderObject {
    let tagged = unchecked_cast::<Tagged<WasmSuspenderObject>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_SUSPENDER_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_SUSPENDER_OBJECT_RESULT.p() = tagged.arrow();
        AS_WASM_SUSPENDER_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_SUSPENDER_OBJECT_RESULT.p() = tagged.arrow();
    AS_WASM_SUSPENDER_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_trusted_instance_data_heap_object(
    obj: *mut TaggedHeapObject,
) -> *mut *mut WasmTrustedInstanceData {
    _as_wasm_trusted_instance_data((*obj).base.ptr())
}

pub unsafe fn _as_wasm_trusted_instance_data(ptr: usize) -> *mut *mut WasmTrustedInstanceData {
    let tagged = unchecked_cast::<Tagged<WasmTrustedInstanceData>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_WASM_TRUSTED_INSTANCE_DATA_RESULT_GUARD.begin() {
        *AS_WASM_TRUSTED_INSTANCE_DATA_RESULT.p() = tagged.arrow();
        AS_WASM_TRUSTED_INSTANCE_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_TRUSTED_INSTANCE_DATA_RESULT.p() = tagged.arrow();
    AS_WASM_TRUSTED_INSTANCE_DATA_RESULT.p()
}

pub static AS_PROTECTED_FIXED_ARRAY_RESULT: rt::Global<*mut ProtectedFixedArray> = rt::Global::zeroed();

pub static AS_TRUSTED_OBJECT_RESULT: rt::Global<*mut TrustedObject> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT: rt::Global<
    *mut UncompiledDataWithoutPreparseDataWithJob,
> = rt::Global::zeroed();

pub static AS_EXPOSED_TRUSTED_OBJECT_RESULT: rt::Global<*mut ExposedTrustedObject> = rt::Global::zeroed();

pub static AS_BYTECODE_ARRAY_RESULT: rt::Global<*mut BytecodeArray> = rt::Global::zeroed();

pub static AS_TRUSTED_BYTE_ARRAY_RESULT: rt::Global<*mut TrustedByteArray> = rt::Global::zeroed();

pub static AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT: rt::Global<*mut TrustedWeakFixedArray> = rt::Global::zeroed();

pub static AS_IR_REGEXP_DATA_RESULT: rt::Global<*mut IrRegExpData> = rt::Global::zeroed();

pub static AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT: rt::Global<*mut SharedFunctionInfoWrapper> = rt::Global::zeroed();

pub static AS_INTERPRETER_DATA_RESULT: rt::Global<*mut InterpreterData> = rt::Global::zeroed();

pub static AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT: rt::Global<*mut ProtectedWeakFixedArray> = rt::Global::zeroed();

pub static AS_WASM_DISPATCH_TABLE_RESULT: rt::Global<*mut WasmDispatchTable> = rt::Global::zeroed();

pub static AS_DEBUG_INFO_RESULT: rt::Global<*mut DebugInfo> = rt::Global::zeroed();

pub static AS_CODE_RESULT: rt::Global<*mut Code> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT: rt::Global<*mut UncompiledDataWithoutPreparseData> =
    rt::Global::zeroed();

pub static AS_WASM_SUSPENDER_OBJECT_RESULT: rt::Global<*mut WasmSuspenderObject> = rt::Global::zeroed();

pub static AS_WASM_INTERNAL_FUNCTION_RESULT: rt::Global<*mut WasmInternalFunction> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT: rt::Global<*mut UncompiledDataWithPreparseData> =
    rt::Global::zeroed();

pub static AS_ATOM_REGEXP_DATA_RESULT: rt::Global<*mut AtomRegExpData> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_RESULT: rt::Global<*mut UncompiledData> = rt::Global::zeroed();

pub static AS_TRUSTED_FIXED_ARRAY_RESULT: rt::Global<*mut TrustedFixedArray> = rt::Global::zeroed();

pub static AS_WASM_FUNCTION_DATA_RESULT: rt::Global<*mut WasmFunctionData> = rt::Global::zeroed();

pub static AS_WASM_IMPORT_DATA_RESULT: rt::Global<*mut WasmImportData> = rt::Global::zeroed();

pub static AS_TRUSTED_FOREIGN_RESULT: rt::Global<*mut TrustedForeign> = rt::Global::zeroed();

pub static AS_INSTRUCTION_STREAM_RESULT: rt::Global<*mut InstructionStream> = rt::Global::zeroed();

pub static AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT: rt::Global<*mut WasmDispatchTableForImports> =
    rt::Global::zeroed();

pub static AS_TRUSTED_FIXED_ARRAY_BASE_RESULT: rt::Global<*mut TrustedFixedArrayBase> = rt::Global::zeroed();

pub static AS_WASM_CAPI_FUNCTION_DATA_RESULT: rt::Global<*mut WasmCapiFunctionData> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT: rt::Global<*mut UncompiledDataWithPreparseDataAndJob> =
    rt::Global::zeroed();

pub static AS_WASM_EXPORTED_FUNCTION_DATA_RESULT: rt::Global<*mut WasmExportedFunctionData> = rt::Global::zeroed();

pub static AS_REGEXP_DATA_RESULT: rt::Global<*mut RegExpData> = rt::Global::zeroed();

pub static AS_WASM_TRUSTED_INSTANCE_DATA_RESULT: rt::Global<*mut WasmTrustedInstanceData> = rt::Global::zeroed();

pub static AS_TRUSTED_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_INSTRUCTION_STREAM_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_REGEXP_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_BYTE_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_DISPATCH_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EXPOSED_TRUSTED_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_FOREIGN_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_FIXED_ARRAY_BASE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DEBUG_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_CAPI_FUNCTION_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_INTERPRETER_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_BYTECODE_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_IMPORT_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_FUNCTION_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_TRUSTED_INSTANCE_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNCOMPILED_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CODE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ATOM_REGEXP_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_IR_REGEXP_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_INTERNAL_FUNCTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PROTECTED_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_SUSPENDER_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_EXPORTED_FUNCTION_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn _as_false_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut False { _as_false((*obj).base.ptr()) }

pub unsafe fn _as_false(ptr: usize) -> *mut *mut False {
    let tagged = unchecked_cast::<Tagged<False>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_FALSE_RESULT_GUARD.begin() {
        *AS_FALSE_RESULT.p() = tagged.arrow();
        AS_FALSE_RESULT_GUARD.end();
    }
    *AS_FALSE_RESULT.p() = tagged.arrow();
    AS_FALSE_RESULT.p()
}

pub unsafe fn _as_null_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Null { _as_null((*obj).base.ptr()) }

pub unsafe fn _as_null(ptr: usize) -> *mut *mut Null {
    let tagged = unchecked_cast::<Tagged<Null>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_NULL_RESULT_GUARD.begin() {
        *AS_NULL_RESULT.p() = tagged.arrow();
        AS_NULL_RESULT_GUARD.end();
    }
    *AS_NULL_RESULT.p() = tagged.arrow();
    AS_NULL_RESULT.p()
}

pub unsafe fn _as_true_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut True { _as_true((*obj).base.ptr()) }

pub unsafe fn _as_true(ptr: usize) -> *mut *mut True {
    let tagged = unchecked_cast::<Tagged<True>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_TRUE_RESULT_GUARD.begin() {
        *AS_TRUE_RESULT.p() = tagged.arrow();
        AS_TRUE_RESULT_GUARD.end();
    }
    *AS_TRUE_RESULT.p() = tagged.arrow();
    AS_TRUE_RESULT.p()
}

pub unsafe fn _as_undefined_heap_object(obj: *mut TaggedHeapObject) -> *mut *mut Undefined {
    _as_undefined((*obj).base.ptr())
}

pub unsafe fn _as_undefined(ptr: usize) -> *mut *mut Undefined {
    let tagged = unchecked_cast::<Tagged<Undefined>>(get_object_from_raw(ptr as *mut rt::c_void));
    if AS_UNDEFINED_RESULT_GUARD.begin() {
        *AS_UNDEFINED_RESULT.p() = tagged.arrow();
        AS_UNDEFINED_RESULT_GUARD.end();
    }
    *AS_UNDEFINED_RESULT.p() = tagged.arrow();
    AS_UNDEFINED_RESULT.p()
}

pub static AS_TRUE_RESULT: rt::Global<*mut True> = rt::Global::zeroed();

pub static AS_UNDEFINED_RESULT: rt::Global<*mut Undefined> = rt::Global::zeroed();

pub static AS_NULL_RESULT: rt::Global<*mut Null> = rt::Global::zeroed();

pub static AS_FALSE_RESULT: rt::Global<*mut False> = rt::Global::zeroed();

pub static AS_UNDEFINED_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FALSE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NULL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_Object")]
pub unsafe extern "C" fn _v8_internal_print_object_c(p0: *mut rt::c_void) { _v8_internal_print_object(p0) }

pub unsafe fn _v8_internal_print_object(object: *mut rt::c_void) { print(get_object_from_raw(object)); }

/// Used by lldb_visualizers.py to create a representation of a V8 object.
pub unsafe fn _v8_internal_print_object_to_string(ret: *mut basic_string<i8>, object: *mut rt::c_void) {
    rt::object!(strm = basic_stringstream::construct());
    print_with_os(
        get_object_from_raw(object),
        (strm as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, strm);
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
pub unsafe extern "C" fn _v8_internal_print_load_handler_c(p0: *mut rt::c_void) { _v8_internal_print_load_handler(p0) }

pub unsafe fn _v8_internal_print_load_handler(object: *mut rt::c_void) {}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_StoreHandler")]
pub unsafe extern "C" fn _v8_internal_print_store_handler_c(p0: *mut rt::c_void) {
    _v8_internal_print_store_handler(p0)
}

pub unsafe fn _v8_internal_print_store_handler(object: *mut rt::c_void) {}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_Code")]
pub unsafe extern "C" fn _v8_internal_print_code_c(p0: *mut rt::c_void) { _v8_internal_print_code(p0) }

pub unsafe fn _v8_internal_print_code(object: *mut rt::c_void) {
    let address = object as usize;
    let isolate = Isolate::Current();
    let wasm_code = WasmCodeManager::lookup_code_isolate(get_wasm_code_manager(), isolate, address);
    if !wasm_code.is_null() {
        rt::object!(os = StdoutStream::construct());
        WasmCode::disassemble(wasm_code, std::ptr::null::<i8>(), os as *mut basic_ostream, address);
        return;
    }
    let mut lookup_result = Heap::try_find_code_for_inner_pointer_for_printing(Isolate::heap(isolate), address);
    if !lookup_result.base.base.base.base.base.has_value() {
        print_f(c"%p is not within the current isolate's code or embedded spaces\n".as_ptr(), rt::va!(object));
        return;
    }
    tagged_impl::print((*optional::<Tagged<Code>>::value_mut(&raw mut lookup_result)).base.base);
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
pub unsafe extern "C" fn _v8_internal_print_dispatch_handle_c(p0: u32) { _v8_internal_print_dispatch_handle(p0) }

pub unsafe fn _v8_internal_print_dispatch_handle(handle: u32) {
    JSDispatchTable::print_entry(
        Isolate::js_dispatch_table(Isolate::Current()),
        StrongAlias::<JSDispatchHandleAliasTag, u32>::new(handle),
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
pub unsafe extern "C" fn _v8_internal_print_only_code_c(p0: *mut rt::c_void, p1: usize) {
    _v8_internal_print_only_code(p0, p1)
}

pub unsafe fn _v8_internal_print_only_code(object: *mut rt::c_void, range_limit: usize) {
    let address = object as usize;
    let isolate = Isolate::Current();
    if !WasmCodeManager::lookup_code_isolate(get_wasm_code_manager(), isolate, address).is_null() {
        print_f(c"Not supported on wasm code".as_ptr(), rt::va!());
        return;
    }
    let lookup_result = Heap::try_find_code_for_inner_pointer_for_printing(Isolate::heap(isolate), address);
    if !lookup_result.base.base.base.base.base.has_value() {
        print_f(c"%p is not within the current isolate's code or embedded spaces\n".as_ptr(), rt::va!(object));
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
pub unsafe extern "C" fn _v8_internal_print_stack_trace_c() { _v8_internal_print_stack_trace() }

pub unsafe fn _v8_internal_print_stack_trace() {
    let isolate = Isolate::Current();
    Isolate::print_stack(
        isolate,
        *stdout.p(),
        PrintStackMode::PrintStackVerbose,
        StrongAlias::<AllowAllocationTag, bool>::from_move(true),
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
pub unsafe extern "C" fn _v8_internal_print_stack_trace_concise_c() { _v8_internal_print_stack_trace_concise() }

pub unsafe fn _v8_internal_print_stack_trace_concise() {
    let isolate = Isolate::Current();
    Isolate::print_stack(
        isolate,
        *stdout.p(),
        PrintStackMode::PrintStackConcise,
        StrongAlias::<AllowAllocationTag, bool>::from_move(true),
    );
}

/// This class is easy to navigate in a GUI debugger and not intended for
/// use elsewhere.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceDebugDetails {
    pub type_: StackFrameType,
    pub summary: basic_string<i8>,
    pub functions: VectorSharedFunctionInfoTaggedAllocator,
    pub expressions: VectorObjectTaggedAllocator,
}

impl StackTraceDebugDetails {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).summary);
        (*this).functions = VectorSharedFunctionInfoTaggedAllocator::new();
        (*this).expressions = VectorObjectTaggedAllocator::new();
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        <basic_string<i8>>::construct_move(&raw mut (*this).summary, &raw mut (*p1).summary);
        (*this).functions = VectorSharedFunctionInfoTaggedAllocator::new_move(&raw mut (*p1).functions);
        (*this).expressions = VectorObjectTaggedAllocator::new_move(&raw mut (*p1).expressions);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorObjectTaggedAllocator::destroy(&raw mut (*this).expressions);
        VectorSharedFunctionInfoTaggedAllocator::destroy(&raw mut (*this).functions);
        <basic_string<i8>>::destroy(&raw mut (*this).summary);
    }
}

impl ConstructCopy<*mut StackTraceDebugDetails, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for StackTraceDebugDetails
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { StackTraceDebugDetails::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for StackTraceDebugDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StackTraceDebugDetails::destroy(this) }
}

impl rt::Destroy for StackTraceDebugDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTraceDebugDetails) { StackTraceDebugDetails::destroy(this) }
}

/// Used by lldb_visualizers.py to create a representation of the V8 stack.
pub unsafe fn _v8_internal_expand_stack_trace(ret: *mut VectorStackTraceDebugDetails, isolate: *mut Isolate) {
    *ret = VectorStackTraceDebugDetails::new();
    let _stack = rt::guard(ret);
    let mut frame_index: i32 = 0;
    {
        rt::local!(it = StackFrameIterator::construct(isolate));
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            {
                let frame = CommonFrame::cast(StackFrameIterator::frame(it));
                rt::object!(details = StackTraceDebugDetails::construct());
                (*details).type_ = ((**(frame as *const *const StackFrameVtable)).type_)(frame as *const StackFrame);
                if StackFrame::is_javascript(frame as *const StackFrame) {
                    let object = JavaScriptFrame::cast(frame as *mut StackFrame) as *const JavaScriptFrame;
                    ((**(object as *const *const JavaScriptFrameVtable)).get_functions)(
                        object,
                        &raw mut (*details).functions,
                    );
                    if !StackFrame::is_optimized_js(frame as *const StackFrame) {
                        let exprcount = CommonFrame::compute_expressions_count(frame);
                        for i in 0..exprcount {
                            VectorObjectTaggedAllocator::push_back_move_move(
                                &raw mut (*details).expressions,
                                CommonFrame::get_expression(frame, i),
                            );
                        }
                    }
                }
                let _scope = rt::scoped(HandleScope::new(isolate));
                StringStream::clear_mentioned_object_cache(isolate);
                rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
                let mut accumulator =
                    StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
                ((**(frame as *const *const StackFrameVtable)).print)(
                    frame as *const StackFrame,
                    &raw mut accumulator,
                    StackFramePrintMode::OVERVIEW as u32,
                    frame_index,
                    rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::from_move(true)),
                );
                frame_index = frame_index.wrapping_add(1);
                rt::scoped!(UniquePtrI8Array, overview = StringStream::to_c_string(&raw const accumulator));
                <basic_string<i8>>::assign_str_2(&raw mut (*details).summary, overview.get());
                VectorStackTraceDebugDetails::push_back_move_move_3(ret, details);
            }
            StackFrameIterator::advance(it);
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
pub unsafe extern "C" fn _v8_internal_print_transition_tree_c(p0: *mut rt::c_void, p1: bool) {
    _v8_internal_print_transition_tree(p0, p1)
}

pub unsafe fn _v8_internal_print_transition_tree(object: *mut rt::c_void, start_at_root: bool) {
    let o = get_object_from_raw(object);
    if !is_map(o) {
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
pub unsafe extern "C" fn _v8_internal_print_object_mark_bit_c(p0: *mut rt::c_void) {
    _v8_internal_print_object_mark_bit(p0)
}

pub unsafe fn _v8_internal_print_object_mark_bit(object: *mut rt::c_void) {}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_FunctionCallbackInfo")]
pub unsafe extern "C" fn _v8_internal_print_function_callback_info_c(p0: *mut rt::c_void) {
    _v8_internal_print_function_callback_info(p0)
}

pub unsafe fn _v8_internal_print_function_callback_info(function_callback_info: *mut rt::c_void) {}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_PropertyCallbackInfo")]
pub unsafe extern "C" fn _v8_internal_print_property_callback_info_c(p0: *mut rt::c_void) {
    _v8_internal_print_property_callback_info(p0)
}

pub unsafe fn _v8_internal_print_property_callback_info(property_callback_info: *mut rt::c_void) {}
