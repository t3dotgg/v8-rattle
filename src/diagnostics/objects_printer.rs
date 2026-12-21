// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/objects-printer.cc

use crate::instance_types;
use crate::imports::stdout;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::math::isnan_f64;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::span::span;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::vector::{VectorSharedFunctionInfoTagged, vector};
use crate::src::base::logging::unreachable;
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::{AllowAllocation, JSDispatchHandle, print_safe_heap_object_size};
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    ACQUIRE_LOAD, ExtendedMapKind, MAX_SAFE_INTEGER, MIN_SAFE_INTEGER, RELAXED_LOAD, print_extended_map_kind,
};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::copies::base::macros::round_down_4294967296;
use crate::src::debug::debug_wasm_objects::WasmValueObject;
use crate::src::execution::frames::{CommonFrame, JavaScriptFrame, StackFrameIterator, StackFramePrintMode, StackFrameType};
use crate::src::execution::isolate::{Isolate, PrintStackMode};
use crate::src::execution::isolate_utils::get_isolate_from_heap_object;
use crate::src::handles::handles::HandleScope;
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
    ArrayList, FixedArray, FixedArrayExact, ProtectedFixedArray, ProtectedWeakFixedArray, TrustedFixedArray,
    TrustedWeakFixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray,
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
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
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
use crate::src::strings::string_stream::{HeapStringAllocator, ObjectPrintMode, StringStream};
use crate::src::utils::ostreams::{AsHex, StdoutStream, print_as_hex};
use crate::src::utils::utils::printf;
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
use rt::{Place as _, Ptr, Text as _};

pub static UNAVAILABLE_STRING: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"unavailable"));

pub unsafe fn print_double(os: Ptr<ostream>, val: f64) {
    if is_minus_zero(val) {
        print_str(os, c"-0.0".p());
    } else if val == double_to_integer(val) && val >= MIN_SAFE_INTEGER && val <= MAX_SAFE_INTEGER {
        // Print integer HeapNumbers in safe integer range with max precision: as
        // 9007199254740991.0 instead of 9.0072e+15
        let i: isize = rt::f64_to_isize(val);
        print_str(os.shl_isize(i), c".0".p());
    } else if isnan_f64(val) {
        print_str(
            print_str(os.shl_f64(val), c" (0x".p())
                .shl_2(Some(hex_plain))
                .shl_usize(double_to_uint64(val))
                .shl_2(Some(dec_plain)),
            c")".p(),
        );
    } else {
        os.shl_f64(val);
    }
}

impl HeapObject {
    pub unsafe fn print(&self) { Self::print_with_obj(TaggedObject::from_heap_object(self.p())); }

    pub unsafe fn print_with_obj(obj: TaggedObject) { print(obj); }

    pub unsafe fn print_with_obj_and_os(obj: TaggedObject, os: Ptr<ostream>) { print_with_os(obj, os); }

    /// Dispatched behavior.
    pub unsafe fn heap_object_short_print(&self, os: Ptr<ostream>) {
        print_str(print_as_hex(os, Ptr::to(&mut AsHex::address(self.ptr()))), c" ".p());
        // short_print of various object types (e.g. JSPrimitiveWrapper, Tuple2, Cell,
        // PropertyCell, ContextCell, etc.) recursively calls short_print on nested
        // tagged fields. With in-sandbox memory corruption, an attacker can construct
        // arbitrarily deep chains or cycles of such objects to exhaust the native
        // stack during diagnostic printing. Limit the recursion depth to prevent
        // stack overflows.
        let max_short_print_recursion_depth: i32 = 4;
        if *RECURSION_DEPTH.p() >= max_short_print_recursion_depth {
            print_str(os, c"<...>".p());
            return;
        }
        let _recursion_guard =
            rt::scoped(ScopedModification::new(RECURSION_DEPTH.p(), (*RECURSION_DEPTH.p()).wrapping_add(1)));
        if is_wasm_null_heap_object(TaggedHeapObject::from_heap_object(self.p())) {
            print_str(os, c"WasmNull".p());
            return;
        }
        if is_heap_object::<String, CastTraitsString>(self.p()) {
            rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
            let mut accumulator = StringStream::new(allocator.p().cast(), ObjectPrintMode::PrintObjectVerbose);
            cast_ptr::<String, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                .string_short_print(accumulator.p());
            print_str(os, rt::scoped(accumulator.to_c_string()).0.get());
            return;
        }
        if is_heap_object::<JSObject, CastTraitsJSObject>(self.p()) {
            rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
            let mut accumulator = StringStream::new(allocator.p().cast(), ObjectPrintMode::PrintObjectVerbose);
            cast_ptr::<JSObject, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                .js_object_short_print(accumulator.p());
            print_str(os, rt::scoped(accumulator.to_c_string()).0.get());
            return;
        }
        let instance_type = self.map().instance_type();
        // Skip invalid trusted objects. Technically it'd be fine to still handle
        // them below since we only print the objects, but such an object will
        // quickly lead to out-of-sandbox segfaults and so fuzzers will complain.
        if is_trusted_object(instance_type)
            && !outside_sandbox_or_in_readonly_space(TaggedHeapObject::from_heap_object(self.p()))
        {
            print_str(os, c"<Invalid TrustedObject (outside trusted space)>\n".p());
            return;
        }
        match instance_type {
            instance_types::MAP_TYPE => {
                let map = cast_ptr::<Map, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug());
                if is_meta_map(map) {
                    // This is one of the meta maps, print only relevant fields.
                    print_str(
                        print_brief(
                            print_str(os, c"<MetaMap (".p()),
                            Ptr::to(&mut Brief::new(map.native_context_or_null().base)),
                        ),
                        c")>".p(),
                    );
                } else {
                    if map.is_extended_map() {
                        print_str(os, c"<ExtendedMap".p());
                    } else {
                        print_str(os, c"<Map".p());
                    }
                    if map.instance_size() != VARIABLE_SIZE_SENTINEL {
                        print_str(print_str(os, c"[".p()).shl_i32(map.instance_size()), c"]".p());
                    }
                    print_str(os, c"(".p());
                    if is_js_object_map(map) {
                        print_str(os, elements_kind_to_string(map.elements_kind()));
                    } else {
                        print_instance_type(os, map.instance_type());
                    }
                    print_str(os, c")>".p());
                }
            }
            instance_types::AWAIT_CONTEXT_TYPE => {
                print_str(os, c"<AwaitContext generator= ".p());
                rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
                let mut accumulator = StringStream::new(allocator.p().cast(), ObjectPrintMode::PrintObjectVerbose);
                short_print_string_stream(
                    cast_ptr::<Context, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                        .extension()
                        .base,
                    accumulator.p(),
                );
                print_str(os, rt::scoped(accumulator.to_c_string()).0.get());
                print_i8(os, b'>' as i8);
            }
            instance_types::BLOCK_CONTEXT_TYPE => {
                print_str(
                    print_str(os, c"<BlockContext[".p()).shl_i32(
                        cast_ptr::<Context, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::CATCH_CONTEXT_TYPE => {
                print_str(
                    print_str(os, c"<CatchContext[".p()).shl_i32(
                        cast_ptr::<Context, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE => {
                print_str(
                    print_str(os, c"<DebugEvaluateContext[".p()).shl_i32(
                        cast_ptr::<Context, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::EVAL_CONTEXT_TYPE => {
                print_str(
                    print_str(os, c"<EvalContext[".p()).shl_i32(
                        cast_ptr::<Context, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::FUNCTION_CONTEXT_TYPE => {
                print_str(
                    print_str(os, c"<FunctionContext[".p()).shl_i32(
                        cast_ptr::<Context, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::MODULE_CONTEXT_TYPE => {
                print_str(
                    print_str(os, c"<ModuleContext[".p()).shl_i32(
                        cast_ptr::<Context, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::NATIVE_CONTEXT_TYPE => {
                print_str(
                    print_str(os, c"<NativeContext[".p()).shl_i32(
                        cast_ptr::<Context, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::SCRIPT_CONTEXT_TYPE => {
                print_str(
                    print_str(os, c"<ScriptContext[".p()).shl_i32(
                        cast_ptr::<Context, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::WITH_CONTEXT_TYPE => {
                print_str(
                    print_str(os, c"<WithContext[".p()).shl_i32(
                        cast_ptr::<Context, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE => {
                print_str(
                    print_str(os, c"<ScriptContextTable[".p()).shl_u32(
                        *Ptr::to(
                            &mut cast_ptr::<ScriptContextTable, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .capacity(),
                        )
                        .value_move(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::HASH_TABLE_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<HashTable[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FixedArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::ORDERED_HASH_MAP_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<OrderedHashMap[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FixedArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::ORDERED_HASH_SET_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<OrderedHashSet[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FixedArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::ORDERED_NAME_DICTIONARY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<OrderedNameDictionary[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FixedArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::NAME_DICTIONARY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<NameDictionary[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FixedArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::SWISS_NAME_DICTIONARY_TYPE => {
                print_str(
                    print_str(os, c"<SwissNameDictionary[".p()).shl_u32(
                        cast_ptr::<SwissNameDictionary, _, TaggedHeapObject>(
                            self.p(),
                            SourceLocation::current_if_debug(),
                        )
                        .capacity(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::GLOBAL_DICTIONARY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<GlobalDictionary[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FixedArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::NUMBER_DICTIONARY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<NumberDictionary[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FixedArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<SimpleNumberDictionary[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FixedArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::FIXED_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<FixedArray[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FixedArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<ObjectBoilerplateDescription[".p()),
                        Ptr::to(
                            &mut cast_ptr::<ObjectBoilerplateDescription, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .capacity(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::FIXED_DOUBLE_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<FixedDoubleArray[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FixedDoubleArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::BYTE_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<ByteArray[".p()),
                        Ptr::to(
                            &mut cast_ptr::<ByteArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::BYTECODE_ARRAY_TYPE => {
                print_str(
                    print_str(os, c"<BytecodeArray[".p()).shl_i32(
                        trusted_cast_ptr::<BytecodeArray, _, Tagged<BytecodeArray>, TaggedHeapObject>(self.p())
                            .length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::DESCRIPTOR_ARRAY_TYPE => {
                print_str(
                    print_str(os, c"<DescriptorArray[".p()).shl_i16(
                        cast_ptr::<DescriptorArray, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                            .number_of_descriptors(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::WEAK_FIXED_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<WeakFixedArray[".p()),
                        Ptr::to(
                            &mut cast_ptr::<WeakFixedArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::TRUSTED_FIXED_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<TrustedFixedArray[".p()),
                        Ptr::to(
                            &mut trusted_cast_ptr::<TrustedFixedArray, _, Tagged<TrustedFixedArray>, TaggedHeapObject>(
                                self.p(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<TrustedWeakFixedArray[".p()),
                        Ptr::to(
                            &mut trusted_cast_ptr::<
                                TrustedWeakFixedArray,
                                _,
                                Tagged<TrustedWeakFixedArray>,
                                TaggedHeapObject,
                            >(self.p())
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::PROTECTED_FIXED_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<ProtectedFixedArray[".p()),
                        Ptr::to(&mut TrustedFixedArrayBase::length(&trusted_cast_ptr::<
                            ProtectedFixedArray,
                            _,
                            Tagged<ProtectedFixedArray>,
                            TaggedHeapObject,
                        >(self.p()))),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<ProtectedWeakFixedArray[".p()),
                        Ptr::to(&mut TrustedFixedArrayBase::length(&trusted_cast_ptr::<
                            ProtectedWeakFixedArray,
                            _,
                            Tagged<ProtectedWeakFixedArray>,
                            TaggedHeapObject,
                        >(self.p()))),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::TRANSITION_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<TransitionArray[".p()),
                        Ptr::to(
                            &mut cast_ptr::<TransitionArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::PROPERTY_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<PropertyArray[".p()),
                        Ptr::to(
                            &mut cast_ptr::<PropertyArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::CONTEXT_CELL_TYPE => {
                let cell = cast_ptr::<ContextCell, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug());
                print_context_cell_state(print_str(os, c"<ContextCell[".p()), cell.state());
                match cell.state() {
                    ContextCellState::Const | ContextCellState::Smi => {
                        print_brief(print_str(os, c"=".p()), Ptr::to(&mut Brief::new(cell.tagged_value().base.base)));
                    }
                    ContextCellState::Int32 => {
                        print_str(os, c"=".p()).shl_i32(cell.int32_value());
                    }
                    ContextCellState::Float64 => {
                        print_str(os, c"=".p()).shl_f64(cell.float64_value());
                    }
                    ContextCellState::Detached => {}
                }
                print_str(os, c"]>".p());
            }
            instance_types::FEEDBACK_CELL_TYPE => {
                let roots = get_read_only_roots();
                print_str(os, c"<FeedbackCell[".p());
                if self.map().base.base.eq(roots.no_closures_cell_map().base.base.base) {
                    print_str(os, c"no feedback".p());
                } else if self.map().base.base.eq(roots.one_closure_cell_map().base.base.base) {
                    print_str(os, c"one closure".p());
                } else if self.map().base.base.eq(roots.many_closures_cell_map().base.base.base) {
                    print_str(os, c"many closures".p());
                } else {
                    print_str(os, c"!!!INVALID MAP!!!".p());
                }
                print_str(os, c"]>".p());
            }
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<ClosureFeedbackCellArray[".p()),
                        Ptr::to(
                            &mut cast_ptr::<ClosureFeedbackCellArray, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::FEEDBACK_VECTOR_TYPE => {
                print_str(
                    print_safe_heap_object_size(
                        print_str(os, c"<FeedbackVector[".p()),
                        Ptr::to(
                            &mut cast_ptr::<FeedbackVector, _, TaggedHeapObject>(
                                self.p(),
                                SourceLocation::current_if_debug(),
                            )
                            .length(),
                        ),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::FREE_SPACE_TYPE => {
                print_str(
                    print_str(os, c"<FreeSpace[".p()).shl_i32(
                        cast_ptr::<FreeSpace, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                            .size_with_relaxed_load_tag(RELAXED_LOAD),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::PREPARSE_DATA_TYPE => {
                let data = cast_ptr::<PreparseData, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug());
                print_str(
                    print_str(print_str(os, c"<PreparseData[data=".p()).shl_i32(data.data_length()), c" children=".p())
                        .shl_i32(data.children_length()),
                    c"]>".p(),
                );
            }
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
                let data = trusted_cast_ptr::<
                    UncompiledDataWithoutPreparseData,
                    _,
                    Tagged<UncompiledDataWithoutPreparseData>,
                    TaggedHeapObject,
                >(self.p());
                print_str(
                    print_str(
                        print_str(os, c"<UncompiledDataWithoutPreparseData (".p()).shl_i32(data.start_position()),
                        c", ".p(),
                    )
                    .shl_i32(data.end_position()),
                    c")]>".p(),
                );
            }
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
                let data = trusted_cast_ptr::<
                    UncompiledDataWithPreparseData,
                    _,
                    Tagged<UncompiledDataWithPreparseData>,
                    TaggedHeapObject,
                >(self.p());
                print_str(
                    print_brief(
                        print_str(
                            print_str(
                                print_str(os, c"<UncompiledDataWithPreparseData (".p()).shl_i32(data.start_position()),
                                c", ".p(),
                            )
                            .shl_i32(data.end_position()),
                            c") preparsed=".p(),
                        ),
                        Ptr::to(&mut Brief::new(data.preparse_data().base.base)),
                    ),
                    c">".p(),
                );
            }
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => {
                print_str(os, c"<UninitializedHeapNumber>".p());
            }
            instance_types::SHARED_FUNCTION_INFO_TYPE => {
                let shared =
                    cast_ptr::<SharedFunctionInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug());
                rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, debug_name = shared.debug_name_c_str());
                if *debug_name.index(0) != 0 {
                    print_str(print_str(print_str(os, c"<SharedFunctionInfo ".p()), debug_name.get()), c">".p());
                } else {
                    print_str(os, c"<SharedFunctionInfo>".p());
                }
            }
            instance_types::JS_MESSAGE_OBJECT_TYPE => {
                print_str(os, c"<JSMessageObject>".p());
            }
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
                print_str(os, c"<PromiseFulfillReactionJobTask".p());
                cast_ptr::<PromiseFulfillReactionJobTask, _, TaggedHeapObject>(
                    self.p(),
                    SourceLocation::current_if_debug(),
                )
                .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
                print_str(os, c"<PromiseRejectReactionJobTask".p());
                cast_ptr::<PromiseRejectReactionJobTask, _, TaggedHeapObject>(
                    self.p(),
                    SourceLocation::current_if_debug(),
                )
                .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::ASYNC_RESUME_TASK_TYPE => {
                print_str(os, c"<AsyncResumeTask".p());
                cast_ptr::<AsyncResumeTask, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::CALLABLE_TASK_TYPE => {
                print_str(os, c"<CallableTask".p());
                cast_ptr::<CallableTask, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::CALLBACK_TASK_TYPE => {
                print_str(os, c"<CallbackTask".p());
                cast_ptr::<CallbackTask, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
                print_str(os, c"<PromiseResolveThenableJobTask".p());
                cast_ptr::<PromiseResolveThenableJobTask, _, TaggedHeapObject>(
                    self.p(),
                    SourceLocation::current_if_debug(),
                )
                .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::ACCESS_CHECK_INFO_TYPE => {
                print_str(os, c"<AccessCheckInfo".p());
                cast_ptr::<AccessCheckInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::ACCESSOR_PAIR_TYPE => {
                print_str(os, c"<AccessorPair".p());
                cast_ptr::<AccessorPair, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => {
                print_str(os, c"<AliasedArgumentsEntry".p());
                cast_ptr::<AliasedArgumentsEntry, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
                print_str(os, c"<ArrayBoilerplateDescription".p());
                cast_ptr::<ArrayBoilerplateDescription, _, TaggedHeapObject>(
                    self.p(),
                    SourceLocation::current_if_debug(),
                )
                .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE => {
                print_str(os, c"<AsyncGeneratorRequest".p());
                cast_ptr::<AsyncGeneratorRequest, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::BREAK_POINT_TYPE => {
                print_str(os, c"<BreakPoint".p());
                cast_ptr::<BreakPoint, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::BREAK_POINT_INFO_TYPE => {
                print_str(os, c"<BreakPointInfo".p());
                cast_ptr::<BreakPointInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::BYTECODE_WRAPPER_TYPE => {
                print_str(os, c"<BytecodeWrapper".p());
                cast_ptr::<BytecodeWrapper, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::CALL_SITE_INFO_TYPE => {
                print_str(os, c"<CallSiteInfo".p());
                cast_ptr::<CallSiteInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::CLASS_BOILERPLATE_TYPE => {
                print_str(os, c"<ClassBoilerplate".p());
                cast_ptr::<ClassBoilerplate, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::CLASS_POSITIONS_TYPE => {
                print_str(os, c"<ClassPositions".p());
                cast_ptr::<ClassPositions, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::CODE_WRAPPER_TYPE => {
                print_str(os, c"<CodeWrapper".p());
                cast_ptr::<CodeWrapper, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => {
                print_str(os, c"<DebugScriptScopeInfo".p());
                cast_ptr::<DebugScriptScopeInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::ENUM_CACHE_TYPE => {
                print_str(os, c"<EnumCache".p());
                cast_ptr::<EnumCache, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::ERROR_STACK_DATA_TYPE => {
                print_str(os, c"<ErrorStackData".p());
                cast_ptr::<ErrorStackData, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => {
                print_str(os, c"<ForInEnumeratorHolder".p());
                cast_ptr::<ForInEnumeratorHolder, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => {
                print_str(os, c"<FunctionTemplateRareData".p());
                cast_ptr::<FunctionTemplateRareData, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::MODULE_REQUEST_TYPE => {
                print_str(os, c"<ModuleRequest".p());
                cast_ptr::<ModuleRequest, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::PROMISE_CAPABILITY_TYPE => {
                print_str(os, c"<PromiseCapability".p());
                cast_ptr::<PromiseCapability, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::PROMISE_REACTION_TYPE => {
                print_str(os, c"<PromiseReaction".p());
                cast_ptr::<PromiseReaction, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => {
                print_str(os, c"<PropertyDescriptorObject".p());
                cast_ptr::<PropertyDescriptorObject, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::PROTOTYPE_INFO_TYPE => {
                print_str(os, c"<PrototypeInfo".p());
                cast_ptr::<PrototypeInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
                print_str(os, c"<PrototypeSharedClosureInfo".p());
                cast_ptr::<PrototypeSharedClosureInfo, _, TaggedHeapObject>(
                    self.p(),
                    SourceLocation::current_if_debug(),
                )
                .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
                print_str(os, c"<RegExpBoilerplateDescription".p());
                cast_ptr::<RegExpBoilerplateDescription, _, TaggedHeapObject>(
                    self.p(),
                    SourceLocation::current_if_debug(),
                )
                .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::REG_EXP_DATA_WRAPPER_TYPE => {
                print_str(os, c"<RegExpDataWrapper".p());
                cast_ptr::<RegExpDataWrapper, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::SCRIPT_TYPE => {
                print_str(os, c"<Script".p());
                cast_ptr::<Script, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::SCRIPT_OR_MODULE_TYPE => {
                print_str(os, c"<ScriptOrModule".p());
                cast_ptr::<ScriptOrModule, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
                print_str(os, c"<SourceTextModuleInfoEntry".p());
                cast_ptr::<SourceTextModuleInfoEntry, _, TaggedHeapObject>(
                    self.p(),
                    SourceLocation::current_if_debug(),
                )
                .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::STACK_FRAME_INFO_TYPE => {
                print_str(os, c"<StackFrameInfo".p());
                cast_ptr::<StackFrameInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::STACK_TRACE_INFO_TYPE => {
                print_str(os, c"<StackTraceInfo".p());
                cast_ptr::<StackTraceInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => {
                print_str(os, c"<TemplateObjectDescription".p());
                cast_ptr::<TemplateObjectDescription, _, TaggedHeapObject>(
                    self.p(),
                    SourceLocation::current_if_debug(),
                )
                .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::TUPLE2_TYPE => {
                print_str(os, c"<Tuple2".p());
                cast_ptr::<Tuple2, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::WASM_EXCEPTION_TAG_TYPE => {
                print_str(os, c"<WasmExceptionTag".p());
                cast_ptr::<WasmExceptionTag, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .brief_print_details(os);
                print_str(os, c">".p());
            }
            instance_types::ALLOCATION_SITE_TYPE => {
                print_str(os, c"<AllocationSite>".p());
            }
            instance_types::SCOPE_INFO_TYPE => {
                let scope = cast_ptr::<ScopeInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug());
                print_str(os, c"<ScopeInfo".p());
                if !scope.is_empty() {
                    print_scope_type(print_str(os, c" ".p()), scope.scope_type());
                }
                print_str(os, c">".p());
            }
            instance_types::CODE_TYPE => {
                let code = trusted_cast_ptr::<Code, _, Tagged<Code>, TaggedHeapObject>(self.p());
                print_str(print_str(os, c"<Code ".p()), code_kind_to_string(code.kind()));
                if code.is_builtin() {
                    print_str(print_str(os, c" ".p()), Builtins::name(code.builtin_id()));
                }
                print_str(os, c">".p());
            }
            instance_types::HOLE_TYPE => 'switch: {
                if is_the_hole(self.p()) {
                    print_str(os, c"<the_hole_value>".p());
                    break 'switch;
                }
                if is_property_cell_hole(self.p()) {
                    print_str(os, c"<property_cell_hole_value>".p());
                    break 'switch;
                }
                if is_hash_table_hole(self.p()) {
                    print_str(os, c"<hash_table_hole_value>".p());
                    break 'switch;
                }
                if is_promise_hole(self.p()) {
                    print_str(os, c"<promise_hole_value>".p());
                    break 'switch;
                }
                if is_tdz_hole(self.p()) {
                    print_str(os, c"<tdz_hole_value>".p());
                    break 'switch;
                }
                if is_exception_hole(self.p()) {
                    print_str(os, c"<exception>".p());
                    break 'switch;
                }
                if is_termination_exception(self.p()) {
                    print_str(os, c"<termination_exception>".p());
                    break 'switch;
                }
                if is_uninitialized_hole(self.p()) {
                    print_str(os, c"<uninitialized_value>".p());
                    break 'switch;
                }
                if is_arguments_marker(self.p()) {
                    print_str(os, c"<arguments_marker>".p());
                    break 'switch;
                }
                if is_optimized_out(self.p()) {
                    print_str(os, c"<optimized_out>".p());
                    break 'switch;
                }
                if is_stale_register(self.p()) {
                    print_str(os, c"<stale_register>".p());
                    break 'switch;
                }
                if is_self_reference_marker(self.p()) {
                    print_str(os, c"<self_reference_marker>".p());
                    break 'switch;
                }
                if is_basic_block_counters_marker(self.p()) {
                    print_str(os, c"<basic_block_counters_marker>".p());
                    break 'switch;
                }
                unreachable!();
            }
            instance_types::INSTRUCTION_STREAM_TYPE => {
                let istream =
                    trusted_cast_ptr::<InstructionStream, _, Tagged<InstructionStream>, TaggedHeapObject>(self.p());
                let code = istream.code(ACQUIRE_LOAD);
                print_str(print_str(os, c"<InstructionStream ".p()), code_kind_to_string(code.kind()));
                if code.is_builtin() {
                    print_str(print_str(os, c" ".p()), Builtins::name(code.builtin_id()));
                }
                print_str(os, c">".p());
            }
            instance_types::ODDBALL_TYPE => {
                if is_heap_object::<Undefined, CastTraitsUndefined>(self.p()) {
                    print_str(os, c"<undefined>".p());
                } else if is_heap_object::<Null, CastTraitsNull>(self.p()) {
                    print_str(os, c"<null>".p());
                } else if is_heap_object::<True, CastTraitsTrue>(self.p()) {
                    print_str(os, c"<true>".p());
                } else if is_heap_object::<False, CastTraitsFalse>(self.p()) {
                    print_str(os, c"<false>".p());
                } else {
                    print_str(os, c"<Odd Oddball: ".p());
                    print_str(
                        os,
                        rt::scoped(
                            cast_ptr::<Oddball, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                                .to_string()
                                .to_c_string(Ptr::null()),
                        )
                        .0
                        .get(),
                    );
                    print_str(os, c">".p());
                }
            }
            instance_types::SYMBOL_TYPE => {
                let symbol = cast_ptr::<Symbol, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug());
                symbol.symbol_short_print(os);
            }
            instance_types::HEAP_NUMBER_TYPE => {
                print_str(os, c"<HeapNumber ".p());
                cast_ptr::<HeapNumber, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .heap_number_short_print(os);
                print_str(os, c">".p());
            }
            instance_types::BIGINT_TYPE => {
                print_str(os, c"<BigInt ".p());
                cast_ptr::<BigInt, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .bigint_base_short_print(os);
                print_str(os, c">".p());
            }
            instance_types::JS_PROXY_TYPE => {
                print_str(os, c"<JSProxy>".p());
            }
            instance_types::FOREIGN_TYPE => {
                print_str(os, c"<Foreign>".p());
            }
            instance_types::CELL_TYPE => {
                print_str(os, c"<Cell value= ".p());
                rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
                let mut accumulator = StringStream::new(allocator.p().cast(), ObjectPrintMode::PrintObjectVerbose);
                short_print_string_stream(
                    cast_ptr::<Cell, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                        .maybe_value()
                        .base,
                    accumulator.p(),
                );
                print_str(os, rt::scoped(accumulator.to_c_string()).0.get());
                print_i8(os, b'>' as i8);
            }
            instance_types::PROPERTY_CELL_TYPE => {
                let cell = cast_ptr::<PropertyCell, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug());
                print_str(os, c"<PropertyCell name=".p());
                short_print_ostream(cell.name().base.base, os);
                print_str(os, c" value=".p());
                rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
                let mut accumulator = StringStream::new(allocator.p().cast(), ObjectPrintMode::PrintObjectVerbose);
                objects::short_print_string_stream(cell.value_with_tag(ACQUIRE_LOAD), accumulator.p());
                print_str(os, rt::scoped(accumulator.to_c_string()).0.get());
                print_i8(os, b'>' as i8);
            }
            instance_types::ACCESSOR_INFO_TYPE => {
                let info = cast_ptr::<AccessorInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug());
                print_str(os, c"<AccessorInfo ".p());
                print_brief(print_str(os, c"name= ".p()), Ptr::to(&mut Brief::new(info.name().base.base)));
                print_brief(print_str(os, c", data= ".p()), Ptr::to(&mut Brief::new(info.data().base)));
                print_str(os, c">".p());
            }
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE => {
                let info =
                    cast_ptr::<FunctionTemplateInfo, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug());
                print_str(os, c"<FunctionTemplateInfo ".p());
                let mut isolate = Ptr::<Isolate>::null();
                if get_isolate_from_heap_object(TaggedHeapObject::from_heap_object(self.p()), isolate.p()) {
                    print_str(os, c"callback= ".p())
                        .shl_void(Ptr::new(info.callback(IsolateForSandbox::from_isolate(isolate)) as *mut rt::c_void));
                } else {
                    print_str(print_str(os, c"callback= ".p()), UNAVAILABLE_STRING.p().cast());
                }
                print_brief(
                    print_str(os, c", data= ".p()),
                    Ptr::to(&mut Brief::new(info.callback_data(ACQUIRE_LOAD).base)),
                );
                print_str(os, c", has_side_effects= ".p());
                if info.has_side_effects() {
                    print_str(os, c"true>".p());
                } else {
                    print_str(os, c"false>".p());
                }
            }
            instance_types::WASM_CUSTOM_MAP_TYPE => {
                print_str(
                    print_str(os, c"<WasmCustomMap [canonical type ".p()).shl_u32(
                        cast_ptr::<WasmCustomMap, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                            .wasm_type_info()
                            .type_index()
                            .index,
                    ),
                    c"]>".p(),
                );
            }
            instance_types::WASM_DISPATCH_TABLE_TYPE => {
                print_str(
                    print_str(os, c"<WasmDispatchTable[".p()).shl_i32(
                        trusted_cast_ptr::<WasmDispatchTable, _, Tagged<WasmDispatchTable>, TaggedHeapObject>(self.p())
                            .length(),
                    ),
                    c"]>".p(),
                );
            }
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => {
                print_str(
                    print_str(os, c"<WasmDispatchTableForImports[".p()).shl_i32(
                        trusted_cast_ptr::<
                            WasmDispatchTableForImports,
                            _,
                            Tagged<WasmDispatchTableForImports>,
                            TaggedHeapObject,
                        >(self.p())
                        .length(),
                    ),
                    c"]>".p(),
                );
            }
            _ => {
                print_str(
                    print_instance_type(print_str(os, c"<Other heap object (".p()), self.map().instance_type()),
                    c")>".p(),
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
    pub unsafe fn heap_number_short_print(&self, os: Ptr<ostream>) { print_double(os, self.value()); }
}

impl Name {
    /// TODO(cbruni): remove once the new maptracer is in place.
    pub unsafe fn name_short_print(&self) {
        if is_heap_object::<String, CastTraitsString>(self.base.base.p()) {
            printf(
                c"%s".p(),
                rt::va!(
                    rt::scoped(
                        cast_ptr::<String, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                            .to_c_string(Ptr::null())
                    )
                    .0
                    .get()
                ),
            );
        } else {
            // DCHECK(Is<Symbol>(this));
            let s = cast_ptr::<Symbol, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
            if is_undefined(s.description().base) {
                printf(c"#<%s>".p(), rt::va!(s.private_symbol_to_name()));
            } else {
                printf(
                    c"<%s>".p(),
                    rt::va!(
                        rt::scoped(
                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(s.description())
                                .to_c_string(Ptr::null())
                        )
                        .0
                        .get()
                    ),
                );
            }
        }
    }

    /// TODO(cbruni): remove once the new maptracer is in place.
    pub unsafe fn name_short_print_with_str(&self, str_: span<i8>) -> i32 {
        if is_heap_object::<String, CastTraitsString>(self.base.base.p()) {
            snprintf(
                str_,
                c"%s".p(),
                rt::va!(
                    rt::scoped(
                        cast_ptr::<String, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                            .to_c_string(Ptr::null())
                    )
                    .0
                    .get()
                ),
            )
        } else {
            // DCHECK(Is<Symbol>(this));
            let s = cast_ptr::<Symbol, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
            if is_undefined(s.description().base) {
                snprintf(str_, c"#<%s>".p(), rt::va!(s.private_symbol_to_name()))
            } else {
                snprintf(
                    str_,
                    c"<%s>".p(),
                    rt::va!(
                        rt::scoped(
                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(s.description())
                                .to_c_string(Ptr::null())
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
    pub unsafe fn symbol_short_print(&self, os: Ptr<ostream>) {
        print_str(os, c"<Symbol:".p());
        if !is_undefined(self.description().base) {
            print_str(os, c" ".p());
            let description_as_string = cast::<String, Union<String, Undefined>, _, Tagged<String>>(self.description());
            description_as_string.print_uc16(os, 0, description_as_string.length() as i32);
        } else {
            print_str(print_str(print_str(os, c" (".p()), self.private_symbol_to_name()), c")".p());
        }
        print_str(os, c">".p());
    }
}

impl Map {
    pub unsafe fn print_map_details(&self, os: Ptr<ostream>) {
        self.map_print(os);
        self.instance_descriptors().print_descriptors(os);
    }

    /// Dispatched behavior.
    pub unsafe fn map_print(&self, os: Ptr<ostream>) {
        let is_meta_map = is_meta_map_heap_object_ptr(self.p().cast());
        let is_extended_map = is_heap_object::<ExtendedMap, CastTraitsExtendedMap>(self.p().cast());
        let is_wasm_map = is_any_wasm_object_map(Tagged::from_ptr(self.p()));
        let is_custom_map = is_wasm_custom_map_heap_object(TaggedHeapObject::from_heap_object(self.p().cast()));
        print_str(
            os,
            if is_meta_map {
                c"MetaMap=".p()
            } else if is_extended_map {
                c"ExtendedMap=".p()
            } else if is_custom_map {
                c"WasmCustomMap=".p()
            } else {
                c"Map=".p()
            },
        )
        .shl_void(Ptr::new(self.ptr() as *mut rt::c_void));
        print_instance_type(print_str(os, c"\n - type: ".p()), self.instance_type());
        if is_meta_map {
            // This is one of the meta maps, print only relevant fields.
            print_brief(
                print_str(os, c"\n - native_context: ".p()),
                Ptr::to(&mut Brief::new(self.native_context_or_null().base)),
            );
            print_str(os, c"\n - meta map size: ".p()).shl_i32(self.allocated_size());
            print_str(os, c"\n".p());
            return;
        }
        print_str(os, c"\n - instance size: ".p());
        if self.instance_size() == VARIABLE_SIZE_SENTINEL {
            print_str(os, c"variable".p());
        } else {
            os.shl_i32(self.instance_size());
        }
        if is_js_object_map(Tagged::from_ptr(self.p())) {
            print_str(os, c"\n - inobject properties: ".p()).shl_i32(self.get_in_object_properties());
            print_str(os, c"\n - unused property fields: ".p()).shl_i32(self.unused_property_fields());
        }
        print_str(print_str(os, c"\n - elements kind: ".p()), elements_kind_to_string(self.elements_kind()));
        print_str(os, c"\n - enum length: ".p());
        if self.enum_length() == INVALID_ENUM_CACHE_SENTINEL {
            print_str(os, c"invalid".p());
        } else {
            os.shl_i32(self.enum_length());
        }
        if self.is_deprecated() {
            print_str(os, c"\n - deprecated_map".p());
        }
        if self.is_stable() {
            print_str(os, c"\n - stable_map".p());
        }
        if self.is_migration_target() {
            print_str(os, c"\n - migration_target".p());
        }
        if self.is_dictionary_map() {
            print_str(os, c"\n - dictionary_map".p());
        }
        if self.has_named_interceptor() {
            print_str(os, c"\n - named_interceptor".p());
        }
        if self.has_indexed_interceptor() {
            print_str(os, c"\n - indexed_interceptor".p());
        }
        if self.may_have_interesting_properties() {
            print_str(os, c"\n - may_have_interesting_properties".p());
        }
        if self.is_undetectable() {
            print_str(os, c"\n - undetectable".p());
        }
        if self.is_callable() {
            print_str(os, c"\n - callable".p());
        }
        if self.is_constructor() {
            print_str(os, c"\n - constructor".p());
        }
        if self.is_access_check_needed() {
            print_str(os, c"\n - access_check_needed".p());
        }
        if !self.is_extensible() {
            print_str(os, c"\n - non-extensible".p());
        }
        if is_context_map(Tagged::from_ptr(self.p())) {
            print_brief(
                print_str(os, c"\n - native context: ".p()),
                Ptr::to(&mut Brief::new(self.native_context().base.base)),
            );
        } else if self.is_prototype_map() {
            print_str(os, c"\n - prototype_map".p());
            print_brief(
                print_str(os, c"\n - prototype info: ".p()),
                Ptr::to(&mut Brief::new(self.prototype_info().base.base)),
            );
        } else if is_wasm_map {
            print_brief(
                print_str(os, c"\n - wasm_type_info: ".p()),
                Ptr::to(&mut Brief::new(self.wasm_type_info().base.base)),
            );
            let proto_info = self.prototype_info().base;
            if !HeapObject::is_smi_object(proto_info) {
                print_brief(print_str(os, c"\n - prototype info: ".p()), Ptr::to(&mut Brief::new(proto_info.base)));
            }
        } else {
            print_brief(
                print_str(os, c"\n - back pointer: ".p()),
                Ptr::to(&mut Brief::new(self.get_back_pointer().base)),
            );
        }
        print_brief(
            print_str(os, c"\n - prototype_validity_cell: ".p()),
            Ptr::to(&mut Brief::new(self.prototype_validity_cell(RELAXED_LOAD).base.base)),
        );
        if !is_wasm_map {
            print_brief(
                print_str(
                    print_str(
                        print_str(
                            print_str(os, c"\n - instance descriptors ".p()),
                            if self.owns_descriptors() { c"(own) ".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                        ),
                        c"#".p(),
                    )
                    .shl_i32(self.number_of_own_descriptors()),
                    c": ".p(),
                ),
                Ptr::to(&mut Brief::new(self.instance_descriptors().base.base)),
            );
        }
        // Read-only maps can't have transitions, which is fortunate because we need
        // the isolate to iterate over the transitions.
        if !HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(self.p().cast())) {
            let isolate: Ptr<Isolate> =
                if HeapLayout::in_writable_shared_space(TaggedHeapObject::from_heap_object(self.p().cast())) {
                    Isolate::Current().shared_space_isolate()
                } else {
                    Isolate::Current()
                };
            let transitions = TransitionsAccessor::new(isolate, Tagged::from_ptr(self.p()), false);
            let nof_transitions = transitions.number_of_transitions();
            if nof_transitions > 0 || transitions.has_prototype_transitions() || transitions.has_side_step_transitions()
            {
                print_str(print_str(os, c"\n - transitions #".p()).shl_i32(nof_transitions), c": ".p());
                let mut heap_object = TaggedHeapObject::new();
                let mut smi = TaggedSmi::new();
                if self.raw_transitions().to_smi_with_value(smi.p()) {
                    print_brief(os, Ptr::to(&mut Brief::new(smi.base)));
                } else if self.raw_transitions().get_heap_object_with_result_weak(heap_object.p()) {
                    print_brief(os, Ptr::to(&mut Brief::new(heap_object.base)));
                }
            }
        }
        print_brief(print_str(os, c"\n - prototype: ".p()), Ptr::to(&mut Brief::new(self.prototype().base.base)));
        if !is_context_map(Tagged::from_ptr(self.p())) {
            print_brief(
                print_str(os, c"\n - constructor: ".p()),
                Ptr::to(&mut Brief::new(self.get_constructor().base)),
            );
        }
        print_brief(
            print_str(os, c"\n - dependent code: ".p()),
            Ptr::to(&mut Brief::new(self.dependent_code().base.base)),
        );
        print_str(os, c"\n - construction counter: ".p()).shl_i32(self.construction_counter());
        if is_extended_map {
            let map_ex = unchecked_cast_ptr::<ExtendedMap, _, Tagged<Self>>(self.p());
            print_str(os, c"\n -------".p());
            print_extended_map_kind(print_str(os, c"\n - extended map kind: ".p()), map_ex.map_kind());
            print_str(os, c"\n - extended map size: ".p()).shl_i32(map_ex.map_size());
            match map_ex.map_kind() {
                ExtendedMapKind::JSInterceptorMap => {
                    let js_interceptor_map = unchecked_cast_2::<_, Tagged<JSInterceptorMap>>(map_ex);
                    if js_interceptor_map.supports_fast_iterable_to_list() {
                        print_str(os, c"\n - supports_fast_iterable_to_list".p());
                    }
                    print_brief(
                        print_str(os, c"\n - named_interceptor: ".p()),
                        Ptr::to(&mut Brief::new(js_interceptor_map.named_interceptor().base.base)),
                    );
                    print_brief(
                        print_str(os, c"\n - indexed_interceptor: ".p()),
                        Ptr::to(&mut Brief::new(js_interceptor_map.indexed_interceptor().base.base)),
                    );
                    print_brief(
                        print_str(os, c"\n - fast_case_validity_cell: ".p()),
                        Ptr::to(&mut Brief::new(js_interceptor_map.fast_case_validity_cell().base.base)),
                    );
                }
            }
        }
        print_str(os, c"\n".p());
    }
}

impl DescriptorArray {
    /// Print all the descriptors.
    pub unsafe fn print_descriptors(&self, os: Ptr<ostream>) {
        let range = InternalIndexRange::new(self.number_of_descriptors() as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let key = self.get_key(i);
            print_str(print_str(os, c"\n  [".p()).shl_i32(i.as_int()), c"]: ".p());
            short_print_ostream(key.base.base, os);
            print_str(os, c" ".p());
            self.print_descriptor_details(os, i, PropertyDetails::PRINT_FULL);
            begin.inc();
        }
        print_str(os, c"\n".p());
    }

    pub unsafe fn print_descriptor_details(
        &self,
        os: Ptr<ostream>,
        descriptor: InternalIndex,
        mode: PropertyDetailsPrintMode,
    ) {
        let details = self.get_details(descriptor);
        details.print_as_fast_to(os, mode);
        print_str(os, c" @ ".p());
        match details.location() {
            PropertyLocation::Field => {
                let field_type = self.get_field_type(descriptor);
                FieldType::print_to(field_type, os);
            }
            PropertyLocation::Descriptor => {
                let value = self.get_strong_value(descriptor);
                print_brief(os, Ptr::to(&mut Brief::new(value.base)));
                if is_accessor_pair(value) {
                    let pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(value);
                    print_str(
                        print_brief(
                            print_str(
                                print_brief(print_str(os, c"(get: ".p()), Ptr::to(&mut Brief::new(pair.getter().base))),
                                c", set: ".p(),
                            ),
                            Ptr::to(&mut Brief::new(pair.setter().base)),
                        ),
                        c")".p(),
                    );
                }
            }
        }
    }
}

#[inline]
pub unsafe fn get_object_from_raw(object: Ptr<rt::c_void>) -> TaggedObject {
    let mut object_ptr = object.raw() as usize;
    if round_down_4294967296(object_ptr) == NULL_ADDRESS {
        // Try to decompress pointer.
        let isolate = Isolate::try_get_current();
        if !isolate.is_null() {
            object_ptr = V8HeapCompressionScheme::decompress_tagged(object_ptr as u32);
        } else {
            object_ptr = V8HeapCompressionScheme::decompress_tagged(object_ptr as u32);
        }
    }
    TaggedObject::with_usize(object_ptr)
}

///
/// The following functions are used by our gdb macros.
pub unsafe fn _v8_internal_get_object(object: Ptr<rt::c_void>) -> TaggedObject { get_object_from_raw(object) }

pub unsafe fn _as_abstract_code_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<AbstractCode>> {
    _as_abstract_code(obj.base.ptr())
}

pub unsafe fn _as_abstract_code(ptr: usize) -> Ptr<Ptr<AbstractCode>> {
    let tagged = unchecked_cast::<Tagged<AbstractCode>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_ABSTRACT_CODE_RESULT_GUARD.begin() {
        *AS_ABSTRACT_CODE_RESULT.p().m() = tagged.arrow();
        AS_ABSTRACT_CODE_RESULT_GUARD.end();
    }
    *AS_ABSTRACT_CODE_RESULT.p().m() = tagged.arrow();
    AS_ABSTRACT_CODE_RESULT.p()
}

pub unsafe fn _as_accessor_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<AccessorInfo>> {
    _as_accessor_info(obj.base.ptr())
}

pub unsafe fn _as_accessor_info(ptr: usize) -> Ptr<Ptr<AccessorInfo>> {
    let tagged = unchecked_cast::<Tagged<AccessorInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_ACCESSOR_INFO_RESULT_GUARD.begin() {
        *AS_ACCESSOR_INFO_RESULT.p().m() = tagged.arrow();
        AS_ACCESSOR_INFO_RESULT_GUARD.end();
    }
    *AS_ACCESSOR_INFO_RESULT.p().m() = tagged.arrow();
    AS_ACCESSOR_INFO_RESULT.p()
}

pub unsafe fn _as_allocation_site_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<AllocationSite>> {
    _as_allocation_site(obj.base.ptr())
}

pub unsafe fn _as_allocation_site(ptr: usize) -> Ptr<Ptr<AllocationSite>> {
    let tagged = unchecked_cast::<Tagged<AllocationSite>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_ALLOCATION_SITE_RESULT_GUARD.begin() {
        *AS_ALLOCATION_SITE_RESULT.p().m() = tagged.arrow();
        AS_ALLOCATION_SITE_RESULT_GUARD.end();
    }
    *AS_ALLOCATION_SITE_RESULT.p().m() = tagged.arrow();
    AS_ALLOCATION_SITE_RESULT.p()
}

pub unsafe fn _as_array_list_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ArrayList>> {
    _as_array_list(obj.base.ptr())
}

pub unsafe fn _as_array_list(ptr: usize) -> Ptr<Ptr<ArrayList>> {
    let tagged = unchecked_cast::<Tagged<ArrayList>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_ARRAY_LIST_RESULT_GUARD.begin() {
        *AS_ARRAY_LIST_RESULT.p().m() = tagged.arrow();
        AS_ARRAY_LIST_RESULT_GUARD.end();
    }
    *AS_ARRAY_LIST_RESULT.p().m() = tagged.arrow();
    AS_ARRAY_LIST_RESULT.p()
}

pub unsafe fn _as_bigint_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<BigInt>> { _as_bigint(obj.base.ptr()) }

pub unsafe fn _as_bigint(ptr: usize) -> Ptr<Ptr<BigInt>> {
    let tagged = unchecked_cast::<Tagged<BigInt>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_BIGINT_RESULT_GUARD.begin() {
        *AS_BIGINT_RESULT.p().m() = tagged.arrow();
        AS_BIGINT_RESULT_GUARD.end();
    }
    *AS_BIGINT_RESULT.p().m() = tagged.arrow();
    AS_BIGINT_RESULT.p()
}

pub unsafe fn _as_bigint_base_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<BigIntBase>> {
    _as_bigint_base(obj.base.ptr())
}

pub unsafe fn _as_bigint_base(ptr: usize) -> Ptr<Ptr<BigIntBase>> {
    let tagged = unchecked_cast::<Tagged<BigIntBase>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_BIGINT_BASE_RESULT_GUARD.begin() {
        *AS_BIGINT_BASE_RESULT.p().m() = tagged.arrow();
        AS_BIGINT_BASE_RESULT_GUARD.end();
    }
    *AS_BIGINT_BASE_RESULT.p().m() = tagged.arrow();
    AS_BIGINT_BASE_RESULT.p()
}

pub unsafe fn _as_boolean_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Boolean>> { _as_boolean(obj.base.ptr()) }

pub unsafe fn _as_boolean(ptr: usize) -> Ptr<Ptr<Boolean>> {
    let tagged = unchecked_cast::<Tagged<Boolean>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_BOOLEAN_RESULT_GUARD.begin() {
        *AS_BOOLEAN_RESULT.p().m() = tagged.arrow();
        AS_BOOLEAN_RESULT_GUARD.end();
    }
    *AS_BOOLEAN_RESULT.p().m() = tagged.arrow();
    AS_BOOLEAN_RESULT.p()
}

pub unsafe fn _as_byte_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ByteArray>> {
    _as_byte_array(obj.base.ptr())
}

pub unsafe fn _as_byte_array(ptr: usize) -> Ptr<Ptr<ByteArray>> {
    let tagged = unchecked_cast::<Tagged<ByteArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_BYTE_ARRAY_RESULT_GUARD.begin() {
        *AS_BYTE_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_BYTE_ARRAY_RESULT_GUARD.end();
    }
    *AS_BYTE_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_BYTE_ARRAY_RESULT.p()
}

pub unsafe fn _as_cell_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Cell>> { _as_cell(obj.base.ptr()) }

pub unsafe fn _as_cell(ptr: usize) -> Ptr<Ptr<Cell>> {
    let tagged = unchecked_cast::<Tagged<Cell>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_CELL_RESULT_GUARD.begin() {
        *AS_CELL_RESULT.p().m() = tagged.arrow();
        AS_CELL_RESULT_GUARD.end();
    }
    *AS_CELL_RESULT.p().m() = tagged.arrow();
    AS_CELL_RESULT.p()
}

pub unsafe fn _as_closure_feedback_cell_array_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<ClosureFeedbackCellArray>> {
    _as_closure_feedback_cell_array(obj.base.ptr())
}

pub unsafe fn _as_closure_feedback_cell_array(ptr: usize) -> Ptr<Ptr<ClosureFeedbackCellArray>> {
    let tagged =
        unchecked_cast::<Tagged<ClosureFeedbackCellArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT_GUARD.begin() {
        *AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT_GUARD.end();
    }
    *AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT.p()
}

pub unsafe fn _as_compilation_cache_table_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<CompilationCacheTable>> {
    _as_compilation_cache_table(obj.base.ptr())
}

pub unsafe fn _as_compilation_cache_table(ptr: usize) -> Ptr<Ptr<CompilationCacheTable>> {
    let tagged = unchecked_cast::<Tagged<CompilationCacheTable>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_COMPILATION_CACHE_TABLE_RESULT_GUARD.begin() {
        *AS_COMPILATION_CACHE_TABLE_RESULT.p().m() = tagged.arrow();
        AS_COMPILATION_CACHE_TABLE_RESULT_GUARD.end();
    }
    *AS_COMPILATION_CACHE_TABLE_RESULT.p().m() = tagged.arrow();
    AS_COMPILATION_CACHE_TABLE_RESULT.p()
}

pub unsafe fn _as_cons_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ConsString>> {
    _as_cons_string(obj.base.ptr())
}

pub unsafe fn _as_cons_string(ptr: usize) -> Ptr<Ptr<ConsString>> {
    let tagged = unchecked_cast::<Tagged<ConsString>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_CONS_STRING_RESULT_GUARD.begin() {
        *AS_CONS_STRING_RESULT.p().m() = tagged.arrow();
        AS_CONS_STRING_RESULT_GUARD.end();
    }
    *AS_CONS_STRING_RESULT.p().m() = tagged.arrow();
    AS_CONS_STRING_RESULT.p()
}

pub unsafe fn _as_context_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Context>> { _as_context(obj.base.ptr()) }

pub unsafe fn _as_context(ptr: usize) -> Ptr<Ptr<Context>> {
    let tagged = unchecked_cast::<Tagged<Context>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_CONTEXT_RESULT_GUARD.begin() {
        *AS_CONTEXT_RESULT.p().m() = tagged.arrow();
        AS_CONTEXT_RESULT_GUARD.end();
    }
    *AS_CONTEXT_RESULT.p().m() = tagged.arrow();
    AS_CONTEXT_RESULT.p()
}

pub unsafe fn _as_context_cell_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ContextCell>> {
    _as_context_cell(obj.base.ptr())
}

pub unsafe fn _as_context_cell(ptr: usize) -> Ptr<Ptr<ContextCell>> {
    let tagged = unchecked_cast::<Tagged<ContextCell>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_CONTEXT_CELL_RESULT_GUARD.begin() {
        *AS_CONTEXT_CELL_RESULT.p().m() = tagged.arrow();
        AS_CONTEXT_CELL_RESULT_GUARD.end();
    }
    *AS_CONTEXT_CELL_RESULT.p().m() = tagged.arrow();
    AS_CONTEXT_CELL_RESULT.p()
}

pub unsafe fn _as_coverage_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<CoverageInfo>> {
    _as_coverage_info(obj.base.ptr())
}

pub unsafe fn _as_coverage_info(ptr: usize) -> Ptr<Ptr<CoverageInfo>> {
    let tagged = unchecked_cast::<Tagged<CoverageInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_COVERAGE_INFO_RESULT_GUARD.begin() {
        *AS_COVERAGE_INFO_RESULT.p().m() = tagged.arrow();
        AS_COVERAGE_INFO_RESULT_GUARD.end();
    }
    *AS_COVERAGE_INFO_RESULT.p().m() = tagged.arrow();
    AS_COVERAGE_INFO_RESULT.p()
}

pub unsafe fn _as_cpp_gc_managed_base_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<CppGCManagedBase>> {
    _as_cpp_gc_managed_base(obj.base.ptr())
}

pub unsafe fn _as_cpp_gc_managed_base(ptr: usize) -> Ptr<Ptr<CppGCManagedBase>> {
    let tagged = unchecked_cast::<Tagged<CppGCManagedBase>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_CPP_GC_MANAGED_BASE_RESULT_GUARD.begin() {
        *AS_CPP_GC_MANAGED_BASE_RESULT.p().m() = tagged.arrow();
        AS_CPP_GC_MANAGED_BASE_RESULT_GUARD.end();
    }
    *AS_CPP_GC_MANAGED_BASE_RESULT.p().m() = tagged.arrow();
    AS_CPP_GC_MANAGED_BASE_RESULT.p()
}

pub unsafe fn _as_cpp_heap_external_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<CppHeapExternalObject>> {
    _as_cpp_heap_external_object(obj.base.ptr())
}

pub unsafe fn _as_cpp_heap_external_object(ptr: usize) -> Ptr<Ptr<CppHeapExternalObject>> {
    let tagged = unchecked_cast::<Tagged<CppHeapExternalObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT_GUARD.begin() {
        *AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_data_handler_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<DataHandler>> {
    _as_data_handler(obj.base.ptr())
}

pub unsafe fn _as_data_handler(ptr: usize) -> Ptr<Ptr<DataHandler>> {
    let tagged = unchecked_cast::<Tagged<DataHandler>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_DATA_HANDLER_RESULT_GUARD.begin() {
        *AS_DATA_HANDLER_RESULT.p().m() = tagged.arrow();
        AS_DATA_HANDLER_RESULT_GUARD.end();
    }
    *AS_DATA_HANDLER_RESULT.p().m() = tagged.arrow();
    AS_DATA_HANDLER_RESULT.p()
}

pub unsafe fn _as_deoptimization_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<DeoptimizationData>> {
    _as_deoptimization_data(obj.base.ptr())
}

pub unsafe fn _as_deoptimization_data(ptr: usize) -> Ptr<Ptr<DeoptimizationData>> {
    let tagged = unchecked_cast::<Tagged<DeoptimizationData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_DEOPTIMIZATION_DATA_RESULT_GUARD.begin() {
        *AS_DEOPTIMIZATION_DATA_RESULT.p().m() = tagged.arrow();
        AS_DEOPTIMIZATION_DATA_RESULT_GUARD.end();
    }
    *AS_DEOPTIMIZATION_DATA_RESULT.p().m() = tagged.arrow();
    AS_DEOPTIMIZATION_DATA_RESULT.p()
}

pub unsafe fn _as_dependent_code_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<DependentCode>> {
    _as_dependent_code(obj.base.ptr())
}

pub unsafe fn _as_dependent_code(ptr: usize) -> Ptr<Ptr<DependentCode>> {
    let tagged = unchecked_cast::<Tagged<DependentCode>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_DEPENDENT_CODE_RESULT_GUARD.begin() {
        *AS_DEPENDENT_CODE_RESULT.p().m() = tagged.arrow();
        AS_DEPENDENT_CODE_RESULT_GUARD.end();
    }
    *AS_DEPENDENT_CODE_RESULT.p().m() = tagged.arrow();
    AS_DEPENDENT_CODE_RESULT.p()
}

pub unsafe fn _as_descriptor_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<DescriptorArray>> {
    _as_descriptor_array(obj.base.ptr())
}

pub unsafe fn _as_descriptor_array(ptr: usize) -> Ptr<Ptr<DescriptorArray>> {
    let tagged = unchecked_cast::<Tagged<DescriptorArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_DESCRIPTOR_ARRAY_RESULT_GUARD.begin() {
        *AS_DESCRIPTOR_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_DESCRIPTOR_ARRAY_RESULT_GUARD.end();
    }
    *AS_DESCRIPTOR_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_DESCRIPTOR_ARRAY_RESULT.p()
}

pub unsafe fn _as_dictionary_template_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<DictionaryTemplateInfo>> {
    _as_dictionary_template_info(obj.base.ptr())
}

pub unsafe fn _as_dictionary_template_info(ptr: usize) -> Ptr<Ptr<DictionaryTemplateInfo>> {
    let tagged =
        unchecked_cast::<Tagged<DictionaryTemplateInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_DICTIONARY_TEMPLATE_INFO_RESULT_GUARD.begin() {
        *AS_DICTIONARY_TEMPLATE_INFO_RESULT.p().m() = tagged.arrow();
        AS_DICTIONARY_TEMPLATE_INFO_RESULT_GUARD.end();
    }
    *AS_DICTIONARY_TEMPLATE_INFO_RESULT.p().m() = tagged.arrow();
    AS_DICTIONARY_TEMPLATE_INFO_RESULT.p()
}

pub unsafe fn _as_double_string_cache_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<DoubleStringCache>> {
    _as_double_string_cache(obj.base.ptr())
}

pub unsafe fn _as_double_string_cache(ptr: usize) -> Ptr<Ptr<DoubleStringCache>> {
    let tagged = unchecked_cast::<Tagged<DoubleStringCache>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_DOUBLE_STRING_CACHE_RESULT_GUARD.begin() {
        *AS_DOUBLE_STRING_CACHE_RESULT.p().m() = tagged.arrow();
        AS_DOUBLE_STRING_CACHE_RESULT_GUARD.end();
    }
    *AS_DOUBLE_STRING_CACHE_RESULT.p().m() = tagged.arrow();
    AS_DOUBLE_STRING_CACHE_RESULT.p()
}

pub unsafe fn _as_embedder_data_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<EmbedderDataArray>> {
    _as_embedder_data_array(obj.base.ptr())
}

pub unsafe fn _as_embedder_data_array(ptr: usize) -> Ptr<Ptr<EmbedderDataArray>> {
    let tagged = unchecked_cast::<Tagged<EmbedderDataArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_EMBEDDER_DATA_ARRAY_RESULT_GUARD.begin() {
        *AS_EMBEDDER_DATA_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_EMBEDDER_DATA_ARRAY_RESULT_GUARD.end();
    }
    *AS_EMBEDDER_DATA_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_EMBEDDER_DATA_ARRAY_RESULT.p()
}

pub unsafe fn _as_ephemeron_hash_table_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<EphemeronHashTable>> {
    _as_ephemeron_hash_table(obj.base.ptr())
}

pub unsafe fn _as_ephemeron_hash_table(ptr: usize) -> Ptr<Ptr<EphemeronHashTable>> {
    let tagged = unchecked_cast::<Tagged<EphemeronHashTable>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_EPHEMERON_HASH_TABLE_RESULT_GUARD.begin() {
        *AS_EPHEMERON_HASH_TABLE_RESULT.p().m() = tagged.arrow();
        AS_EPHEMERON_HASH_TABLE_RESULT_GUARD.end();
    }
    *AS_EPHEMERON_HASH_TABLE_RESULT.p().m() = tagged.arrow();
    AS_EPHEMERON_HASH_TABLE_RESULT.p()
}

pub unsafe fn _as_external_one_byte_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ExternalOneByteString>> {
    _as_external_one_byte_string(obj.base.ptr())
}

pub unsafe fn _as_external_one_byte_string(ptr: usize) -> Ptr<Ptr<ExternalOneByteString>> {
    let tagged = unchecked_cast::<Tagged<ExternalOneByteString>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_EXTERNAL_ONE_BYTE_STRING_RESULT_GUARD.begin() {
        *AS_EXTERNAL_ONE_BYTE_STRING_RESULT.p().m() = tagged.arrow();
        AS_EXTERNAL_ONE_BYTE_STRING_RESULT_GUARD.end();
    }
    *AS_EXTERNAL_ONE_BYTE_STRING_RESULT.p().m() = tagged.arrow();
    AS_EXTERNAL_ONE_BYTE_STRING_RESULT.p()
}

pub unsafe fn _as_external_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ExternalString>> {
    _as_external_string(obj.base.ptr())
}

pub unsafe fn _as_external_string(ptr: usize) -> Ptr<Ptr<ExternalString>> {
    let tagged = unchecked_cast::<Tagged<ExternalString>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_EXTERNAL_STRING_RESULT_GUARD.begin() {
        *AS_EXTERNAL_STRING_RESULT.p().m() = tagged.arrow();
        AS_EXTERNAL_STRING_RESULT_GUARD.end();
    }
    *AS_EXTERNAL_STRING_RESULT.p().m() = tagged.arrow();
    AS_EXTERNAL_STRING_RESULT.p()
}

pub unsafe fn _as_external_two_byte_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ExternalTwoByteString>> {
    _as_external_two_byte_string(obj.base.ptr())
}

pub unsafe fn _as_external_two_byte_string(ptr: usize) -> Ptr<Ptr<ExternalTwoByteString>> {
    let tagged = unchecked_cast::<Tagged<ExternalTwoByteString>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_EXTERNAL_TWO_BYTE_STRING_RESULT_GUARD.begin() {
        *AS_EXTERNAL_TWO_BYTE_STRING_RESULT.p().m() = tagged.arrow();
        AS_EXTERNAL_TWO_BYTE_STRING_RESULT_GUARD.end();
    }
    *AS_EXTERNAL_TWO_BYTE_STRING_RESULT.p().m() = tagged.arrow();
    AS_EXTERNAL_TWO_BYTE_STRING_RESULT.p()
}

pub unsafe fn _as_feedback_cell_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<FeedbackCell>> {
    _as_feedback_cell(obj.base.ptr())
}

pub unsafe fn _as_feedback_cell(ptr: usize) -> Ptr<Ptr<FeedbackCell>> {
    let tagged = unchecked_cast::<Tagged<FeedbackCell>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FEEDBACK_CELL_RESULT_GUARD.begin() {
        *AS_FEEDBACK_CELL_RESULT.p().m() = tagged.arrow();
        AS_FEEDBACK_CELL_RESULT_GUARD.end();
    }
    *AS_FEEDBACK_CELL_RESULT.p().m() = tagged.arrow();
    AS_FEEDBACK_CELL_RESULT.p()
}

pub unsafe fn _as_feedback_metadata_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<FeedbackMetadata>> {
    _as_feedback_metadata(obj.base.ptr())
}

pub unsafe fn _as_feedback_metadata(ptr: usize) -> Ptr<Ptr<FeedbackMetadata>> {
    let tagged = unchecked_cast::<Tagged<FeedbackMetadata>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FEEDBACK_METADATA_RESULT_GUARD.begin() {
        *AS_FEEDBACK_METADATA_RESULT.p().m() = tagged.arrow();
        AS_FEEDBACK_METADATA_RESULT_GUARD.end();
    }
    *AS_FEEDBACK_METADATA_RESULT.p().m() = tagged.arrow();
    AS_FEEDBACK_METADATA_RESULT.p()
}

pub unsafe fn _as_feedback_vector_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<FeedbackVector>> {
    _as_feedback_vector(obj.base.ptr())
}

pub unsafe fn _as_feedback_vector(ptr: usize) -> Ptr<Ptr<FeedbackVector>> {
    let tagged = unchecked_cast::<Tagged<FeedbackVector>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FEEDBACK_VECTOR_RESULT_GUARD.begin() {
        *AS_FEEDBACK_VECTOR_RESULT.p().m() = tagged.arrow();
        AS_FEEDBACK_VECTOR_RESULT_GUARD.end();
    }
    *AS_FEEDBACK_VECTOR_RESULT.p().m() = tagged.arrow();
    AS_FEEDBACK_VECTOR_RESULT.p()
}

pub unsafe fn _as_fixed_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<FixedArray>> {
    _as_fixed_array(obj.base.ptr())
}

pub unsafe fn _as_fixed_array(ptr: usize) -> Ptr<Ptr<FixedArray>> {
    let tagged = unchecked_cast::<Tagged<FixedArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_fixed_array_base_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<FixedArrayBase>> {
    _as_fixed_array_base(obj.base.ptr())
}

pub unsafe fn _as_fixed_array_base(ptr: usize) -> Ptr<Ptr<FixedArrayBase>> {
    let tagged = unchecked_cast::<Tagged<FixedArrayBase>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FIXED_ARRAY_BASE_RESULT_GUARD.begin() {
        *AS_FIXED_ARRAY_BASE_RESULT.p().m() = tagged.arrow();
        AS_FIXED_ARRAY_BASE_RESULT_GUARD.end();
    }
    *AS_FIXED_ARRAY_BASE_RESULT.p().m() = tagged.arrow();
    AS_FIXED_ARRAY_BASE_RESULT.p()
}

pub unsafe fn _as_fixed_array_exact_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<FixedArrayExact>> {
    _as_fixed_array_exact(obj.base.ptr())
}

pub unsafe fn _as_fixed_array_exact(ptr: usize) -> Ptr<Ptr<FixedArrayExact>> {
    let tagged = unchecked_cast::<Tagged<FixedArrayExact>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FIXED_ARRAY_EXACT_RESULT_GUARD.begin() {
        *AS_FIXED_ARRAY_EXACT_RESULT.p().m() = tagged.arrow();
        AS_FIXED_ARRAY_EXACT_RESULT_GUARD.end();
    }
    *AS_FIXED_ARRAY_EXACT_RESULT.p().m() = tagged.arrow();
    AS_FIXED_ARRAY_EXACT_RESULT.p()
}

pub unsafe fn _as_fixed_double_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<FixedDoubleArray>> {
    _as_fixed_double_array(obj.base.ptr())
}

pub unsafe fn _as_fixed_double_array(ptr: usize) -> Ptr<Ptr<FixedDoubleArray>> {
    let tagged = unchecked_cast::<Tagged<FixedDoubleArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FIXED_DOUBLE_ARRAY_RESULT_GUARD.begin() {
        *AS_FIXED_DOUBLE_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_FIXED_DOUBLE_ARRAY_RESULT_GUARD.end();
    }
    *AS_FIXED_DOUBLE_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_FIXED_DOUBLE_ARRAY_RESULT.p()
}

pub unsafe fn _as_foreign_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Foreign>> { _as_foreign(obj.base.ptr()) }

pub unsafe fn _as_foreign(ptr: usize) -> Ptr<Ptr<Foreign>> {
    let tagged = unchecked_cast::<Tagged<Foreign>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FOREIGN_RESULT_GUARD.begin() {
        *AS_FOREIGN_RESULT.p().m() = tagged.arrow();
        AS_FOREIGN_RESULT_GUARD.end();
    }
    *AS_FOREIGN_RESULT.p().m() = tagged.arrow();
    AS_FOREIGN_RESULT.p()
}

pub unsafe fn _as_free_space_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<FreeSpace>> {
    _as_free_space(obj.base.ptr())
}

pub unsafe fn _as_free_space(ptr: usize) -> Ptr<Ptr<FreeSpace>> {
    let tagged = unchecked_cast::<Tagged<FreeSpace>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FREE_SPACE_RESULT_GUARD.begin() {
        *AS_FREE_SPACE_RESULT.p().m() = tagged.arrow();
        AS_FREE_SPACE_RESULT_GUARD.end();
    }
    *AS_FREE_SPACE_RESULT.p().m() = tagged.arrow();
    AS_FREE_SPACE_RESULT.p()
}

pub unsafe fn _as_function_template_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<FunctionTemplateInfo>> {
    _as_function_template_info(obj.base.ptr())
}

pub unsafe fn _as_function_template_info(ptr: usize) -> Ptr<Ptr<FunctionTemplateInfo>> {
    let tagged = unchecked_cast::<Tagged<FunctionTemplateInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FUNCTION_TEMPLATE_INFO_RESULT_GUARD.begin() {
        *AS_FUNCTION_TEMPLATE_INFO_RESULT.p().m() = tagged.arrow();
        AS_FUNCTION_TEMPLATE_INFO_RESULT_GUARD.end();
    }
    *AS_FUNCTION_TEMPLATE_INFO_RESULT.p().m() = tagged.arrow();
    AS_FUNCTION_TEMPLATE_INFO_RESULT.p()
}

pub unsafe fn _as_gc_safe_code_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<GcSafeCode>> {
    _as_gc_safe_code(obj.base.ptr())
}

pub unsafe fn _as_gc_safe_code(ptr: usize) -> Ptr<Ptr<GcSafeCode>> {
    let tagged = unchecked_cast::<Tagged<GcSafeCode>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_GC_SAFE_CODE_RESULT_GUARD.begin() {
        *AS_GC_SAFE_CODE_RESULT.p().m() = tagged.arrow();
        AS_GC_SAFE_CODE_RESULT_GUARD.end();
    }
    *AS_GC_SAFE_CODE_RESULT.p().m() = tagged.arrow();
    AS_GC_SAFE_CODE_RESULT.p()
}

pub unsafe fn _as_global_dictionary_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<GlobalDictionary>> {
    _as_global_dictionary(obj.base.ptr())
}

pub unsafe fn _as_global_dictionary(ptr: usize) -> Ptr<Ptr<GlobalDictionary>> {
    let tagged = unchecked_cast::<Tagged<GlobalDictionary>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_GLOBAL_DICTIONARY_RESULT_GUARD.begin() {
        *AS_GLOBAL_DICTIONARY_RESULT.p().m() = tagged.arrow();
        AS_GLOBAL_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_GLOBAL_DICTIONARY_RESULT.p().m() = tagged.arrow();
    AS_GLOBAL_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_hash_seed_wrapper_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<HashSeedWrapper>> {
    _as_hash_seed_wrapper(obj.base.ptr())
}

pub unsafe fn _as_hash_seed_wrapper(ptr: usize) -> Ptr<Ptr<HashSeedWrapper>> {
    let tagged = unchecked_cast::<Tagged<HashSeedWrapper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_HASH_SEED_WRAPPER_RESULT_GUARD.begin() {
        *AS_HASH_SEED_WRAPPER_RESULT.p().m() = tagged.arrow();
        AS_HASH_SEED_WRAPPER_RESULT_GUARD.end();
    }
    *AS_HASH_SEED_WRAPPER_RESULT.p().m() = tagged.arrow();
    AS_HASH_SEED_WRAPPER_RESULT.p()
}

pub unsafe fn _as_heap_number_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<HeapNumber>> {
    _as_heap_number(obj.base.ptr())
}

pub unsafe fn _as_heap_number(ptr: usize) -> Ptr<Ptr<HeapNumber>> {
    let tagged = unchecked_cast::<Tagged<HeapNumber>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_HEAP_NUMBER_RESULT_GUARD.begin() {
        *AS_HEAP_NUMBER_RESULT.p().m() = tagged.arrow();
        AS_HEAP_NUMBER_RESULT_GUARD.end();
    }
    *AS_HEAP_NUMBER_RESULT.p().m() = tagged.arrow();
    AS_HEAP_NUMBER_RESULT.p()
}

pub unsafe fn _as_hole_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Hole>> { _as_hole(obj.base.ptr()) }

pub unsafe fn _as_hole(ptr: usize) -> Ptr<Ptr<Hole>> {
    let tagged = unchecked_cast::<Tagged<Hole>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_HOLE_RESULT_GUARD.begin() {
        *AS_HOLE_RESULT.p().m() = tagged.arrow();
        AS_HOLE_RESULT_GUARD.end();
    }
    *AS_HOLE_RESULT.p().m() = tagged.arrow();
    AS_HOLE_RESULT.p()
}

pub unsafe fn _as_interceptor_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<InterceptorInfo>> {
    _as_interceptor_info(obj.base.ptr())
}

pub unsafe fn _as_interceptor_info(ptr: usize) -> Ptr<Ptr<InterceptorInfo>> {
    let tagged = unchecked_cast::<Tagged<InterceptorInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_INTERCEPTOR_INFO_RESULT_GUARD.begin() {
        *AS_INTERCEPTOR_INFO_RESULT.p().m() = tagged.arrow();
        AS_INTERCEPTOR_INFO_RESULT_GUARD.end();
    }
    *AS_INTERCEPTOR_INFO_RESULT.p().m() = tagged.arrow();
    AS_INTERCEPTOR_INFO_RESULT.p()
}

pub unsafe fn _as_internalized_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<InternalizedString>> {
    _as_internalized_string(obj.base.ptr())
}

pub unsafe fn _as_internalized_string(ptr: usize) -> Ptr<Ptr<InternalizedString>> {
    let tagged = unchecked_cast::<Tagged<InternalizedString>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_INTERNALIZED_STRING_RESULT_GUARD.begin() {
        *AS_INTERNALIZED_STRING_RESULT.p().m() = tagged.arrow();
        AS_INTERNALIZED_STRING_RESULT_GUARD.end();
    }
    *AS_INTERNALIZED_STRING_RESULT.p().m() = tagged.arrow();
    AS_INTERNALIZED_STRING_RESULT.p()
}

pub unsafe fn _as_jsapi_object_with_embedder_slots_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSAPIObjectWithEmbedderSlots>> {
    _as_jsapi_object_with_embedder_slots(obj.base.ptr())
}

pub unsafe fn _as_jsapi_object_with_embedder_slots(ptr: usize) -> Ptr<Ptr<JSAPIObjectWithEmbedderSlots>> {
    let tagged =
        unchecked_cast::<Tagged<JSAPIObjectWithEmbedderSlots>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD.begin() {
        *AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p().m() = tagged.arrow();
        AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD.end();
    }
    *AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p().m() = tagged.arrow();
    AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p()
}

pub unsafe fn _as_js_arguments_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSArgumentsObject>> {
    _as_js_arguments_object(obj.base.ptr())
}

pub unsafe fn _as_js_arguments_object(ptr: usize) -> Ptr<Ptr<JSArgumentsObject>> {
    let tagged = unchecked_cast::<Tagged<JSArgumentsObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ARGUMENTS_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_ARGUMENTS_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_ARGUMENTS_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_ARGUMENTS_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_ARGUMENTS_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSArray>> { _as_js_array(obj.base.ptr()) }

pub unsafe fn _as_js_array(ptr: usize) -> Ptr<Ptr<JSArray>> {
    let tagged = unchecked_cast::<Tagged<JSArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ARRAY_RESULT_GUARD.begin() {
        *AS_JS_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_JS_ARRAY_RESULT_GUARD.end();
    }
    *AS_JS_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_JS_ARRAY_RESULT.p()
}

pub unsafe fn _as_js_array_buffer_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSArrayBuffer>> {
    _as_js_array_buffer(obj.base.ptr())
}

pub unsafe fn _as_js_array_buffer(ptr: usize) -> Ptr<Ptr<JSArrayBuffer>> {
    let tagged = unchecked_cast::<Tagged<JSArrayBuffer>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ARRAY_BUFFER_RESULT_GUARD.begin() {
        *AS_JS_ARRAY_BUFFER_RESULT.p().m() = tagged.arrow();
        AS_JS_ARRAY_BUFFER_RESULT_GUARD.end();
    }
    *AS_JS_ARRAY_BUFFER_RESULT.p().m() = tagged.arrow();
    AS_JS_ARRAY_BUFFER_RESULT.p()
}

pub unsafe fn _as_js_array_buffer_view_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSArrayBufferView>> {
    _as_js_array_buffer_view(obj.base.ptr())
}

pub unsafe fn _as_js_array_buffer_view(ptr: usize) -> Ptr<Ptr<JSArrayBufferView>> {
    let tagged = unchecked_cast::<Tagged<JSArrayBufferView>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ARRAY_BUFFER_VIEW_RESULT_GUARD.begin() {
        *AS_JS_ARRAY_BUFFER_VIEW_RESULT.p().m() = tagged.arrow();
        AS_JS_ARRAY_BUFFER_VIEW_RESULT_GUARD.end();
    }
    *AS_JS_ARRAY_BUFFER_VIEW_RESULT.p().m() = tagged.arrow();
    AS_JS_ARRAY_BUFFER_VIEW_RESULT.p()
}

pub unsafe fn _as_js_array_iterator_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSArrayIterator>> {
    _as_js_array_iterator(obj.base.ptr())
}

pub unsafe fn _as_js_array_iterator(ptr: usize) -> Ptr<Ptr<JSArrayIterator>> {
    let tagged = unchecked_cast::<Tagged<JSArrayIterator>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ARRAY_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_ARRAY_ITERATOR_RESULT.p().m() = tagged.arrow();
        AS_JS_ARRAY_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_ARRAY_ITERATOR_RESULT.p().m() = tagged.arrow();
    AS_JS_ARRAY_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_async_disposable_stack_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSAsyncDisposableStack>> {
    _as_js_async_disposable_stack(obj.base.ptr())
}

pub unsafe fn _as_js_async_disposable_stack(ptr: usize) -> Ptr<Ptr<JSAsyncDisposableStack>> {
    let tagged =
        unchecked_cast::<Tagged<JSAsyncDisposableStack>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ASYNC_DISPOSABLE_STACK_RESULT_GUARD.begin() {
        *AS_JS_ASYNC_DISPOSABLE_STACK_RESULT.p().m() = tagged.arrow();
        AS_JS_ASYNC_DISPOSABLE_STACK_RESULT_GUARD.end();
    }
    *AS_JS_ASYNC_DISPOSABLE_STACK_RESULT.p().m() = tagged.arrow();
    AS_JS_ASYNC_DISPOSABLE_STACK_RESULT.p()
}

pub unsafe fn _as_js_async_from_sync_iterator_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSAsyncFromSyncIterator>> {
    _as_js_async_from_sync_iterator(obj.base.ptr())
}

pub unsafe fn _as_js_async_from_sync_iterator(ptr: usize) -> Ptr<Ptr<JSAsyncFromSyncIterator>> {
    let tagged =
        unchecked_cast::<Tagged<JSAsyncFromSyncIterator>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT.p().m() = tagged.arrow();
        AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT.p().m() = tagged.arrow();
    AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_async_function_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSAsyncFunctionObject>> {
    _as_js_async_function_object(obj.base.ptr())
}

pub unsafe fn _as_js_async_function_object(ptr: usize) -> Ptr<Ptr<JSAsyncFunctionObject>> {
    let tagged = unchecked_cast::<Tagged<JSAsyncFunctionObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ASYNC_FUNCTION_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_ASYNC_FUNCTION_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_ASYNC_FUNCTION_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_ASYNC_FUNCTION_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_ASYNC_FUNCTION_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_async_generator_object_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSAsyncGeneratorObject>> {
    _as_js_async_generator_object(obj.base.ptr())
}

pub unsafe fn _as_js_async_generator_object(ptr: usize) -> Ptr<Ptr<JSAsyncGeneratorObject>> {
    let tagged =
        unchecked_cast::<Tagged<JSAsyncGeneratorObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ASYNC_GENERATOR_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_ASYNC_GENERATOR_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_ASYNC_GENERATOR_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_ASYNC_GENERATOR_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_ASYNC_GENERATOR_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_bound_function_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSBoundFunction>> {
    _as_js_bound_function(obj.base.ptr())
}

pub unsafe fn _as_js_bound_function(ptr: usize) -> Ptr<Ptr<JSBoundFunction>> {
    let tagged = unchecked_cast::<Tagged<JSBoundFunction>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_BOUND_FUNCTION_RESULT_GUARD.begin() {
        *AS_JS_BOUND_FUNCTION_RESULT.p().m() = tagged.arrow();
        AS_JS_BOUND_FUNCTION_RESULT_GUARD.end();
    }
    *AS_JS_BOUND_FUNCTION_RESULT.p().m() = tagged.arrow();
    AS_JS_BOUND_FUNCTION_RESULT.p()
}

pub unsafe fn _as_js_collator_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSCollator>> {
    _as_js_collator(obj.base.ptr())
}

pub unsafe fn _as_js_collator(ptr: usize) -> Ptr<Ptr<JSCollator>> {
    let tagged = unchecked_cast::<Tagged<JSCollator>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_COLLATOR_RESULT_GUARD.begin() {
        *AS_JS_COLLATOR_RESULT.p().m() = tagged.arrow();
        AS_JS_COLLATOR_RESULT_GUARD.end();
    }
    *AS_JS_COLLATOR_RESULT.p().m() = tagged.arrow();
    AS_JS_COLLATOR_RESULT.p()
}

pub unsafe fn _as_js_collection_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSCollection>> {
    _as_js_collection(obj.base.ptr())
}

pub unsafe fn _as_js_collection(ptr: usize) -> Ptr<Ptr<JSCollection>> {
    let tagged = unchecked_cast::<Tagged<JSCollection>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_COLLECTION_RESULT_GUARD.begin() {
        *AS_JS_COLLECTION_RESULT.p().m() = tagged.arrow();
        AS_JS_COLLECTION_RESULT_GUARD.end();
    }
    *AS_JS_COLLECTION_RESULT.p().m() = tagged.arrow();
    AS_JS_COLLECTION_RESULT.p()
}

pub unsafe fn _as_js_collection_iterator_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSCollectionIterator>> {
    _as_js_collection_iterator(obj.base.ptr())
}

pub unsafe fn _as_js_collection_iterator(ptr: usize) -> Ptr<Ptr<JSCollectionIterator>> {
    let tagged = unchecked_cast::<Tagged<JSCollectionIterator>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_COLLECTION_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_COLLECTION_ITERATOR_RESULT.p().m() = tagged.arrow();
        AS_JS_COLLECTION_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_COLLECTION_ITERATOR_RESULT.p().m() = tagged.arrow();
    AS_JS_COLLECTION_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_custom_elements_object_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSCustomElementsObject>> {
    _as_js_custom_elements_object(obj.base.ptr())
}

pub unsafe fn _as_js_custom_elements_object(ptr: usize) -> Ptr<Ptr<JSCustomElementsObject>> {
    let tagged =
        unchecked_cast::<Tagged<JSCustomElementsObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_data_view_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSDataView>> {
    _as_js_data_view(obj.base.ptr())
}

pub unsafe fn _as_js_data_view(ptr: usize) -> Ptr<Ptr<JSDataView>> {
    let tagged = unchecked_cast::<Tagged<JSDataView>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_DATA_VIEW_RESULT_GUARD.begin() {
        *AS_JS_DATA_VIEW_RESULT.p().m() = tagged.arrow();
        AS_JS_DATA_VIEW_RESULT_GUARD.end();
    }
    *AS_JS_DATA_VIEW_RESULT.p().m() = tagged.arrow();
    AS_JS_DATA_VIEW_RESULT.p()
}

pub unsafe fn _as_js_data_view_or_rab_gsab_data_view_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSDataViewOrRabGsabDataView>> {
    _as_js_data_view_or_rab_gsab_data_view(obj.base.ptr())
}

pub unsafe fn _as_js_data_view_or_rab_gsab_data_view(ptr: usize) -> Ptr<Ptr<JSDataViewOrRabGsabDataView>> {
    let tagged =
        unchecked_cast::<Tagged<JSDataViewOrRabGsabDataView>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT_GUARD.begin() {
        *AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT.p().m() = tagged.arrow();
        AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT_GUARD.end();
    }
    *AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT.p().m() = tagged.arrow();
    AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT.p()
}

pub unsafe fn _as_js_date_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSDate>> { _as_js_date(obj.base.ptr()) }

pub unsafe fn _as_js_date(ptr: usize) -> Ptr<Ptr<JSDate>> {
    let tagged = unchecked_cast::<Tagged<JSDate>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_DATE_RESULT_GUARD.begin() {
        *AS_JS_DATE_RESULT.p().m() = tagged.arrow();
        AS_JS_DATE_RESULT_GUARD.end();
    }
    *AS_JS_DATE_RESULT.p().m() = tagged.arrow();
    AS_JS_DATE_RESULT.p()
}

pub unsafe fn _as_js_date_time_format_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSDateTimeFormat>> {
    _as_js_date_time_format(obj.base.ptr())
}

pub unsafe fn _as_js_date_time_format(ptr: usize) -> Ptr<Ptr<JSDateTimeFormat>> {
    let tagged = unchecked_cast::<Tagged<JSDateTimeFormat>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_DATE_TIME_FORMAT_RESULT_GUARD.begin() {
        *AS_JS_DATE_TIME_FORMAT_RESULT.p().m() = tagged.arrow();
        AS_JS_DATE_TIME_FORMAT_RESULT_GUARD.end();
    }
    *AS_JS_DATE_TIME_FORMAT_RESULT.p().m() = tagged.arrow();
    AS_JS_DATE_TIME_FORMAT_RESULT.p()
}

pub unsafe fn _as_js_deferred_module_namespace_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSDeferredModuleNamespace>> {
    _as_js_deferred_module_namespace(obj.base.ptr())
}

pub unsafe fn _as_js_deferred_module_namespace(ptr: usize) -> Ptr<Ptr<JSDeferredModuleNamespace>> {
    let tagged =
        unchecked_cast::<Tagged<JSDeferredModuleNamespace>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT_GUARD.begin() {
        *AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT.p().m() = tagged.arrow();
        AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT_GUARD.end();
    }
    *AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT.p().m() = tagged.arrow();
    AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT.p()
}

pub unsafe fn _as_js_detached_typed_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSDetachedTypedArray>> {
    _as_js_detached_typed_array(obj.base.ptr())
}

pub unsafe fn _as_js_detached_typed_array(ptr: usize) -> Ptr<Ptr<JSDetachedTypedArray>> {
    let tagged = unchecked_cast::<Tagged<JSDetachedTypedArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_DETACHED_TYPED_ARRAY_RESULT_GUARD.begin() {
        *AS_JS_DETACHED_TYPED_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_JS_DETACHED_TYPED_ARRAY_RESULT_GUARD.end();
    }
    *AS_JS_DETACHED_TYPED_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_JS_DETACHED_TYPED_ARRAY_RESULT.p()
}

pub unsafe fn _as_js_display_names_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSDisplayNames>> {
    _as_js_display_names(obj.base.ptr())
}

pub unsafe fn _as_js_display_names(ptr: usize) -> Ptr<Ptr<JSDisplayNames>> {
    let tagged = unchecked_cast::<Tagged<JSDisplayNames>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_DISPLAY_NAMES_RESULT_GUARD.begin() {
        *AS_JS_DISPLAY_NAMES_RESULT.p().m() = tagged.arrow();
        AS_JS_DISPLAY_NAMES_RESULT_GUARD.end();
    }
    *AS_JS_DISPLAY_NAMES_RESULT.p().m() = tagged.arrow();
    AS_JS_DISPLAY_NAMES_RESULT.p()
}

pub unsafe fn _as_js_disposable_stack_base_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSDisposableStackBase>> {
    _as_js_disposable_stack_base(obj.base.ptr())
}

pub unsafe fn _as_js_disposable_stack_base(ptr: usize) -> Ptr<Ptr<JSDisposableStackBase>> {
    let tagged = unchecked_cast::<Tagged<JSDisposableStackBase>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_DISPOSABLE_STACK_BASE_RESULT_GUARD.begin() {
        *AS_JS_DISPOSABLE_STACK_BASE_RESULT.p().m() = tagged.arrow();
        AS_JS_DISPOSABLE_STACK_BASE_RESULT_GUARD.end();
    }
    *AS_JS_DISPOSABLE_STACK_BASE_RESULT.p().m() = tagged.arrow();
    AS_JS_DISPOSABLE_STACK_BASE_RESULT.p()
}

pub unsafe fn _as_js_duration_format_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSDurationFormat>> {
    _as_js_duration_format(obj.base.ptr())
}

pub unsafe fn _as_js_duration_format(ptr: usize) -> Ptr<Ptr<JSDurationFormat>> {
    let tagged = unchecked_cast::<Tagged<JSDurationFormat>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_DURATION_FORMAT_RESULT_GUARD.begin() {
        *AS_JS_DURATION_FORMAT_RESULT.p().m() = tagged.arrow();
        AS_JS_DURATION_FORMAT_RESULT_GUARD.end();
    }
    *AS_JS_DURATION_FORMAT_RESULT.p().m() = tagged.arrow();
    AS_JS_DURATION_FORMAT_RESULT.p()
}

pub unsafe fn _as_js_external_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSExternalObject>> {
    _as_js_external_object(obj.base.ptr())
}

pub unsafe fn _as_js_external_object(ptr: usize) -> Ptr<Ptr<JSExternalObject>> {
    let tagged = unchecked_cast::<Tagged<JSExternalObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_EXTERNAL_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_EXTERNAL_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_EXTERNAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_EXTERNAL_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_EXTERNAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_finalization_registry_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSFinalizationRegistry>> {
    _as_js_finalization_registry(obj.base.ptr())
}

pub unsafe fn _as_js_finalization_registry(ptr: usize) -> Ptr<Ptr<JSFinalizationRegistry>> {
    let tagged =
        unchecked_cast::<Tagged<JSFinalizationRegistry>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_FINALIZATION_REGISTRY_RESULT_GUARD.begin() {
        *AS_JS_FINALIZATION_REGISTRY_RESULT.p().m() = tagged.arrow();
        AS_JS_FINALIZATION_REGISTRY_RESULT_GUARD.end();
    }
    *AS_JS_FINALIZATION_REGISTRY_RESULT.p().m() = tagged.arrow();
    AS_JS_FINALIZATION_REGISTRY_RESULT.p()
}

pub unsafe fn _as_js_function_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSFunction>> {
    _as_js_function(obj.base.ptr())
}

pub unsafe fn _as_js_function(ptr: usize) -> Ptr<Ptr<JSFunction>> {
    let tagged = unchecked_cast::<Tagged<JSFunction>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_FUNCTION_RESULT_GUARD.begin() {
        *AS_JS_FUNCTION_RESULT.p().m() = tagged.arrow();
        AS_JS_FUNCTION_RESULT_GUARD.end();
    }
    *AS_JS_FUNCTION_RESULT.p().m() = tagged.arrow();
    AS_JS_FUNCTION_RESULT.p()
}

pub unsafe fn _as_js_function_or_bound_function_or_wrapped_function_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSFunctionOrBoundFunctionOrWrappedFunction>> {
    _as_js_function_or_bound_function_or_wrapped_function(obj.base.ptr())
}

pub unsafe fn _as_js_function_or_bound_function_or_wrapped_function(
    ptr: usize,
) -> Ptr<Ptr<JSFunctionOrBoundFunctionOrWrappedFunction>> {
    let tagged = unchecked_cast::<Tagged<JSFunctionOrBoundFunctionOrWrappedFunction>>(get_object_from_raw(Ptr::new(
        ptr as *mut rt::c_void,
    )));
    if AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT_GUARD.begin() {
        *AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT.p().m() = tagged.arrow();
        AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT_GUARD.end();
    }
    *AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT.p().m() = tagged.arrow();
    AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT.p()
}

pub unsafe fn _as_js_function_with_prototype_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSFunctionWithPrototype>> {
    _as_js_function_with_prototype(obj.base.ptr())
}

pub unsafe fn _as_js_function_with_prototype(ptr: usize) -> Ptr<Ptr<JSFunctionWithPrototype>> {
    let tagged =
        unchecked_cast::<Tagged<JSFunctionWithPrototype>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT_GUARD.begin() {
        *AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT.p().m() = tagged.arrow();
        AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT_GUARD.end();
    }
    *AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT.p().m() = tagged.arrow();
    AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT.p()
}

pub unsafe fn _as_js_function_without_prototype_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSFunctionWithoutPrototype>> {
    _as_js_function_without_prototype(obj.base.ptr())
}

pub unsafe fn _as_js_function_without_prototype(ptr: usize) -> Ptr<Ptr<JSFunctionWithoutPrototype>> {
    let tagged =
        unchecked_cast::<Tagged<JSFunctionWithoutPrototype>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT_GUARD.begin() {
        *AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT.p().m() = tagged.arrow();
        AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT_GUARD.end();
    }
    *AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT.p().m() = tagged.arrow();
    AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT.p()
}

pub unsafe fn _as_js_generator_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSGeneratorObject>> {
    _as_js_generator_object(obj.base.ptr())
}

pub unsafe fn _as_js_generator_object(ptr: usize) -> Ptr<Ptr<JSGeneratorObject>> {
    let tagged = unchecked_cast::<Tagged<JSGeneratorObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_GENERATOR_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_GENERATOR_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_GENERATOR_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_GENERATOR_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_GENERATOR_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_global_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSGlobalObject>> {
    _as_js_global_object(obj.base.ptr())
}

pub unsafe fn _as_js_global_object(ptr: usize) -> Ptr<Ptr<JSGlobalObject>> {
    let tagged = unchecked_cast::<Tagged<JSGlobalObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_GLOBAL_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_GLOBAL_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_GLOBAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_GLOBAL_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_GLOBAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_global_proxy_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSGlobalProxy>> {
    _as_js_global_proxy(obj.base.ptr())
}

pub unsafe fn _as_js_global_proxy(ptr: usize) -> Ptr<Ptr<JSGlobalProxy>> {
    let tagged = unchecked_cast::<Tagged<JSGlobalProxy>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_GLOBAL_PROXY_RESULT_GUARD.begin() {
        *AS_JS_GLOBAL_PROXY_RESULT.p().m() = tagged.arrow();
        AS_JS_GLOBAL_PROXY_RESULT_GUARD.end();
    }
    *AS_JS_GLOBAL_PROXY_RESULT.p().m() = tagged.arrow();
    AS_JS_GLOBAL_PROXY_RESULT.p()
}

pub unsafe fn _as_js_iterator_concat_helper_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSIteratorConcatHelper>> {
    _as_js_iterator_concat_helper(obj.base.ptr())
}

pub unsafe fn _as_js_iterator_concat_helper(ptr: usize) -> Ptr<Ptr<JSIteratorConcatHelper>> {
    let tagged =
        unchecked_cast::<Tagged<JSIteratorConcatHelper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ITERATOR_CONCAT_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_CONCAT_HELPER_RESULT.p().m() = tagged.arrow();
        AS_JS_ITERATOR_CONCAT_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_CONCAT_HELPER_RESULT.p().m() = tagged.arrow();
    AS_JS_ITERATOR_CONCAT_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_drop_helper_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSIteratorDropHelper>> {
    _as_js_iterator_drop_helper(obj.base.ptr())
}

pub unsafe fn _as_js_iterator_drop_helper(ptr: usize) -> Ptr<Ptr<JSIteratorDropHelper>> {
    let tagged = unchecked_cast::<Tagged<JSIteratorDropHelper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ITERATOR_DROP_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_DROP_HELPER_RESULT.p().m() = tagged.arrow();
        AS_JS_ITERATOR_DROP_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_DROP_HELPER_RESULT.p().m() = tagged.arrow();
    AS_JS_ITERATOR_DROP_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_filter_helper_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSIteratorFilterHelper>> {
    _as_js_iterator_filter_helper(obj.base.ptr())
}

pub unsafe fn _as_js_iterator_filter_helper(ptr: usize) -> Ptr<Ptr<JSIteratorFilterHelper>> {
    let tagged =
        unchecked_cast::<Tagged<JSIteratorFilterHelper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ITERATOR_FILTER_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_FILTER_HELPER_RESULT.p().m() = tagged.arrow();
        AS_JS_ITERATOR_FILTER_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_FILTER_HELPER_RESULT.p().m() = tagged.arrow();
    AS_JS_ITERATOR_FILTER_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_flat_map_helper_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSIteratorFlatMapHelper>> {
    _as_js_iterator_flat_map_helper(obj.base.ptr())
}

pub unsafe fn _as_js_iterator_flat_map_helper(ptr: usize) -> Ptr<Ptr<JSIteratorFlatMapHelper>> {
    let tagged =
        unchecked_cast::<Tagged<JSIteratorFlatMapHelper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT.p().m() = tagged.arrow();
        AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT.p().m() = tagged.arrow();
    AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_helper_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSIteratorHelper>> {
    _as_js_iterator_helper(obj.base.ptr())
}

pub unsafe fn _as_js_iterator_helper(ptr: usize) -> Ptr<Ptr<JSIteratorHelper>> {
    let tagged = unchecked_cast::<Tagged<JSIteratorHelper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ITERATOR_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_HELPER_RESULT.p().m() = tagged.arrow();
        AS_JS_ITERATOR_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_HELPER_RESULT.p().m() = tagged.arrow();
    AS_JS_ITERATOR_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_helper_simple_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSIteratorHelperSimple>> {
    _as_js_iterator_helper_simple(obj.base.ptr())
}

pub unsafe fn _as_js_iterator_helper_simple(ptr: usize) -> Ptr<Ptr<JSIteratorHelperSimple>> {
    let tagged =
        unchecked_cast::<Tagged<JSIteratorHelperSimple>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ITERATOR_HELPER_SIMPLE_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_HELPER_SIMPLE_RESULT.p().m() = tagged.arrow();
        AS_JS_ITERATOR_HELPER_SIMPLE_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_HELPER_SIMPLE_RESULT.p().m() = tagged.arrow();
    AS_JS_ITERATOR_HELPER_SIMPLE_RESULT.p()
}

pub unsafe fn _as_js_iterator_map_helper_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSIteratorMapHelper>> {
    _as_js_iterator_map_helper(obj.base.ptr())
}

pub unsafe fn _as_js_iterator_map_helper(ptr: usize) -> Ptr<Ptr<JSIteratorMapHelper>> {
    let tagged = unchecked_cast::<Tagged<JSIteratorMapHelper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ITERATOR_MAP_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_MAP_HELPER_RESULT.p().m() = tagged.arrow();
        AS_JS_ITERATOR_MAP_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_MAP_HELPER_RESULT.p().m() = tagged.arrow();
    AS_JS_ITERATOR_MAP_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_take_helper_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSIteratorTakeHelper>> {
    _as_js_iterator_take_helper(obj.base.ptr())
}

pub unsafe fn _as_js_iterator_take_helper(ptr: usize) -> Ptr<Ptr<JSIteratorTakeHelper>> {
    let tagged = unchecked_cast::<Tagged<JSIteratorTakeHelper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ITERATOR_TAKE_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_TAKE_HELPER_RESULT.p().m() = tagged.arrow();
        AS_JS_ITERATOR_TAKE_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_TAKE_HELPER_RESULT.p().m() = tagged.arrow();
    AS_JS_ITERATOR_TAKE_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_zip_helper_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSIteratorZipHelper>> {
    _as_js_iterator_zip_helper(obj.base.ptr())
}

pub unsafe fn _as_js_iterator_zip_helper(ptr: usize) -> Ptr<Ptr<JSIteratorZipHelper>> {
    let tagged = unchecked_cast::<Tagged<JSIteratorZipHelper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ITERATOR_ZIP_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_ZIP_HELPER_RESULT.p().m() = tagged.arrow();
        AS_JS_ITERATOR_ZIP_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_ZIP_HELPER_RESULT.p().m() = tagged.arrow();
    AS_JS_ITERATOR_ZIP_HELPER_RESULT.p()
}

pub unsafe fn _as_js_iterator_zip_keyed_helper_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSIteratorZipKeyedHelper>> {
    _as_js_iterator_zip_keyed_helper(obj.base.ptr())
}

pub unsafe fn _as_js_iterator_zip_keyed_helper(ptr: usize) -> Ptr<Ptr<JSIteratorZipKeyedHelper>> {
    let tagged =
        unchecked_cast::<Tagged<JSIteratorZipKeyedHelper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT_GUARD.begin() {
        *AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT.p().m() = tagged.arrow();
        AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT_GUARD.end();
    }
    *AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT.p().m() = tagged.arrow();
    AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT.p()
}

pub unsafe fn _as_js_list_format_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSListFormat>> {
    _as_js_list_format(obj.base.ptr())
}

pub unsafe fn _as_js_list_format(ptr: usize) -> Ptr<Ptr<JSListFormat>> {
    let tagged = unchecked_cast::<Tagged<JSListFormat>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_LIST_FORMAT_RESULT_GUARD.begin() {
        *AS_JS_LIST_FORMAT_RESULT.p().m() = tagged.arrow();
        AS_JS_LIST_FORMAT_RESULT_GUARD.end();
    }
    *AS_JS_LIST_FORMAT_RESULT.p().m() = tagged.arrow();
    AS_JS_LIST_FORMAT_RESULT.p()
}

pub unsafe fn _as_js_locale_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSLocale>> {
    _as_js_locale(obj.base.ptr())
}

pub unsafe fn _as_js_locale(ptr: usize) -> Ptr<Ptr<JSLocale>> {
    let tagged = unchecked_cast::<Tagged<JSLocale>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_LOCALE_RESULT_GUARD.begin() {
        *AS_JS_LOCALE_RESULT.p().m() = tagged.arrow();
        AS_JS_LOCALE_RESULT_GUARD.end();
    }
    *AS_JS_LOCALE_RESULT.p().m() = tagged.arrow();
    AS_JS_LOCALE_RESULT.p()
}

pub unsafe fn _as_js_map_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSMap>> { _as_js_map(obj.base.ptr()) }

pub unsafe fn _as_js_map(ptr: usize) -> Ptr<Ptr<JSMap>> {
    let tagged = unchecked_cast::<Tagged<JSMap>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_MAP_RESULT_GUARD.begin() {
        *AS_JS_MAP_RESULT.p().m() = tagged.arrow();
        AS_JS_MAP_RESULT_GUARD.end();
    }
    *AS_JS_MAP_RESULT.p().m() = tagged.arrow();
    AS_JS_MAP_RESULT.p()
}

pub unsafe fn _as_js_map_iterator_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSMapIterator>> {
    _as_js_map_iterator(obj.base.ptr())
}

pub unsafe fn _as_js_map_iterator(ptr: usize) -> Ptr<Ptr<JSMapIterator>> {
    let tagged = unchecked_cast::<Tagged<JSMapIterator>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_MAP_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_MAP_ITERATOR_RESULT.p().m() = tagged.arrow();
        AS_JS_MAP_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_MAP_ITERATOR_RESULT.p().m() = tagged.arrow();
    AS_JS_MAP_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_message_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSMessageObject>> {
    _as_js_message_object(obj.base.ptr())
}

pub unsafe fn _as_js_message_object(ptr: usize) -> Ptr<Ptr<JSMessageObject>> {
    let tagged = unchecked_cast::<Tagged<JSMessageObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_MESSAGE_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_MESSAGE_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_MESSAGE_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_MESSAGE_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_MESSAGE_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_module_namespace_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSModuleNamespace>> {
    _as_js_module_namespace(obj.base.ptr())
}

pub unsafe fn _as_js_module_namespace(ptr: usize) -> Ptr<Ptr<JSModuleNamespace>> {
    let tagged = unchecked_cast::<Tagged<JSModuleNamespace>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_MODULE_NAMESPACE_RESULT_GUARD.begin() {
        *AS_JS_MODULE_NAMESPACE_RESULT.p().m() = tagged.arrow();
        AS_JS_MODULE_NAMESPACE_RESULT_GUARD.end();
    }
    *AS_JS_MODULE_NAMESPACE_RESULT.p().m() = tagged.arrow();
    AS_JS_MODULE_NAMESPACE_RESULT.p()
}

pub unsafe fn _as_js_number_format_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSNumberFormat>> {
    _as_js_number_format(obj.base.ptr())
}

pub unsafe fn _as_js_number_format(ptr: usize) -> Ptr<Ptr<JSNumberFormat>> {
    let tagged = unchecked_cast::<Tagged<JSNumberFormat>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_NUMBER_FORMAT_RESULT_GUARD.begin() {
        *AS_JS_NUMBER_FORMAT_RESULT.p().m() = tagged.arrow();
        AS_JS_NUMBER_FORMAT_RESULT_GUARD.end();
    }
    *AS_JS_NUMBER_FORMAT_RESULT.p().m() = tagged.arrow();
    AS_JS_NUMBER_FORMAT_RESULT.p()
}

pub unsafe fn _as_js_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSObject>> {
    _as_js_object(obj.base.ptr())
}

pub unsafe fn _as_js_object(ptr: usize) -> Ptr<Ptr<JSObject>> {
    let tagged = unchecked_cast::<Tagged<JSObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_object_with_embedder_slots_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSObjectWithEmbedderSlots>> {
    _as_js_object_with_embedder_slots(obj.base.ptr())
}

pub unsafe fn _as_js_object_with_embedder_slots(ptr: usize) -> Ptr<Ptr<JSObjectWithEmbedderSlots>> {
    let tagged =
        unchecked_cast::<Tagged<JSObjectWithEmbedderSlots>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD.begin() {
        *AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p().m() = tagged.arrow();
        AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD.end();
    }
    *AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p().m() = tagged.arrow();
    AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT.p()
}

pub unsafe fn _as_js_plural_rules_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSPluralRules>> {
    _as_js_plural_rules(obj.base.ptr())
}

pub unsafe fn _as_js_plural_rules(ptr: usize) -> Ptr<Ptr<JSPluralRules>> {
    let tagged = unchecked_cast::<Tagged<JSPluralRules>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_PLURAL_RULES_RESULT_GUARD.begin() {
        *AS_JS_PLURAL_RULES_RESULT.p().m() = tagged.arrow();
        AS_JS_PLURAL_RULES_RESULT_GUARD.end();
    }
    *AS_JS_PLURAL_RULES_RESULT.p().m() = tagged.arrow();
    AS_JS_PLURAL_RULES_RESULT.p()
}

pub unsafe fn _as_js_primitive_wrapper_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSPrimitiveWrapper>> {
    _as_js_primitive_wrapper(obj.base.ptr())
}

pub unsafe fn _as_js_primitive_wrapper(ptr: usize) -> Ptr<Ptr<JSPrimitiveWrapper>> {
    let tagged = unchecked_cast::<Tagged<JSPrimitiveWrapper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_PRIMITIVE_WRAPPER_RESULT_GUARD.begin() {
        *AS_JS_PRIMITIVE_WRAPPER_RESULT.p().m() = tagged.arrow();
        AS_JS_PRIMITIVE_WRAPPER_RESULT_GUARD.end();
    }
    *AS_JS_PRIMITIVE_WRAPPER_RESULT.p().m() = tagged.arrow();
    AS_JS_PRIMITIVE_WRAPPER_RESULT.p()
}

pub unsafe fn _as_js_promise_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSPromise>> {
    _as_js_promise(obj.base.ptr())
}

pub unsafe fn _as_js_promise(ptr: usize) -> Ptr<Ptr<JSPromise>> {
    let tagged = unchecked_cast::<Tagged<JSPromise>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_PROMISE_RESULT_GUARD.begin() {
        *AS_JS_PROMISE_RESULT.p().m() = tagged.arrow();
        AS_JS_PROMISE_RESULT_GUARD.end();
    }
    *AS_JS_PROMISE_RESULT.p().m() = tagged.arrow();
    AS_JS_PROMISE_RESULT.p()
}

pub unsafe fn _as_js_proxy_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSProxy>> { _as_js_proxy(obj.base.ptr()) }

pub unsafe fn _as_js_proxy(ptr: usize) -> Ptr<Ptr<JSProxy>> {
    let tagged = unchecked_cast::<Tagged<JSProxy>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_PROXY_RESULT_GUARD.begin() {
        *AS_JS_PROXY_RESULT.p().m() = tagged.arrow();
        AS_JS_PROXY_RESULT_GUARD.end();
    }
    *AS_JS_PROXY_RESULT.p().m() = tagged.arrow();
    AS_JS_PROXY_RESULT.p()
}

pub unsafe fn _as_js_rab_gsab_data_view_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSRabGsabDataView>> {
    _as_js_rab_gsab_data_view(obj.base.ptr())
}

pub unsafe fn _as_js_rab_gsab_data_view(ptr: usize) -> Ptr<Ptr<JSRabGsabDataView>> {
    let tagged = unchecked_cast::<Tagged<JSRabGsabDataView>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_RAB_GSAB_DATA_VIEW_RESULT_GUARD.begin() {
        *AS_JS_RAB_GSAB_DATA_VIEW_RESULT.p().m() = tagged.arrow();
        AS_JS_RAB_GSAB_DATA_VIEW_RESULT_GUARD.end();
    }
    *AS_JS_RAB_GSAB_DATA_VIEW_RESULT.p().m() = tagged.arrow();
    AS_JS_RAB_GSAB_DATA_VIEW_RESULT.p()
}

pub unsafe fn _as_js_raw_json_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSRawJson>> {
    _as_js_raw_json(obj.base.ptr())
}

pub unsafe fn _as_js_raw_json(ptr: usize) -> Ptr<Ptr<JSRawJson>> {
    let tagged = unchecked_cast::<Tagged<JSRawJson>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_RAW_JSON_RESULT_GUARD.begin() {
        *AS_JS_RAW_JSON_RESULT.p().m() = tagged.arrow();
        AS_JS_RAW_JSON_RESULT_GUARD.end();
    }
    *AS_JS_RAW_JSON_RESULT.p().m() = tagged.arrow();
    AS_JS_RAW_JSON_RESULT.p()
}

pub unsafe fn _as_js_receiver_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSReceiver>> {
    _as_js_receiver(obj.base.ptr())
}

pub unsafe fn _as_js_receiver(ptr: usize) -> Ptr<Ptr<JSReceiver>> {
    let tagged = unchecked_cast::<Tagged<JSReceiver>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_RECEIVER_RESULT_GUARD.begin() {
        *AS_JS_RECEIVER_RESULT.p().m() = tagged.arrow();
        AS_JS_RECEIVER_RESULT_GUARD.end();
    }
    *AS_JS_RECEIVER_RESULT.p().m() = tagged.arrow();
    AS_JS_RECEIVER_RESULT.p()
}

pub unsafe fn _as_js_regexp_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSRegExp>> {
    _as_js_regexp(obj.base.ptr())
}

pub unsafe fn _as_js_regexp(ptr: usize) -> Ptr<Ptr<JSRegExp>> {
    let tagged = unchecked_cast::<Tagged<JSRegExp>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_REGEXP_RESULT_GUARD.begin() {
        *AS_JS_REGEXP_RESULT.p().m() = tagged.arrow();
        AS_JS_REGEXP_RESULT_GUARD.end();
    }
    *AS_JS_REGEXP_RESULT.p().m() = tagged.arrow();
    AS_JS_REGEXP_RESULT.p()
}

pub unsafe fn _as_js_regexp_string_iterator_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSRegExpStringIterator>> {
    _as_js_regexp_string_iterator(obj.base.ptr())
}

pub unsafe fn _as_js_regexp_string_iterator(ptr: usize) -> Ptr<Ptr<JSRegExpStringIterator>> {
    let tagged =
        unchecked_cast::<Tagged<JSRegExpStringIterator>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_REGEXP_STRING_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_REGEXP_STRING_ITERATOR_RESULT.p().m() = tagged.arrow();
        AS_JS_REGEXP_STRING_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_REGEXP_STRING_ITERATOR_RESULT.p().m() = tagged.arrow();
    AS_JS_REGEXP_STRING_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_relative_time_format_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSRelativeTimeFormat>> {
    _as_js_relative_time_format(obj.base.ptr())
}

pub unsafe fn _as_js_relative_time_format(ptr: usize) -> Ptr<Ptr<JSRelativeTimeFormat>> {
    let tagged = unchecked_cast::<Tagged<JSRelativeTimeFormat>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_RELATIVE_TIME_FORMAT_RESULT_GUARD.begin() {
        *AS_JS_RELATIVE_TIME_FORMAT_RESULT.p().m() = tagged.arrow();
        AS_JS_RELATIVE_TIME_FORMAT_RESULT_GUARD.end();
    }
    *AS_JS_RELATIVE_TIME_FORMAT_RESULT.p().m() = tagged.arrow();
    AS_JS_RELATIVE_TIME_FORMAT_RESULT.p()
}

pub unsafe fn _as_js_segment_data_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSSegmentDataObject>> {
    _as_js_segment_data_object(obj.base.ptr())
}

pub unsafe fn _as_js_segment_data_object(ptr: usize) -> Ptr<Ptr<JSSegmentDataObject>> {
    let tagged = unchecked_cast::<Tagged<JSSegmentDataObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_SEGMENT_DATA_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_SEGMENT_DATA_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_SEGMENT_DATA_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_SEGMENT_DATA_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_SEGMENT_DATA_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_segment_data_object_with_is_word_like_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSSegmentDataObjectWithIsWordLike>> {
    _as_js_segment_data_object_with_is_word_like(obj.base.ptr())
}

pub unsafe fn _as_js_segment_data_object_with_is_word_like(ptr: usize) -> Ptr<Ptr<JSSegmentDataObjectWithIsWordLike>> {
    let tagged = unchecked_cast::<Tagged<JSSegmentDataObjectWithIsWordLike>>(get_object_from_raw(Ptr::new(
        ptr as *mut rt::c_void,
    )));
    if AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT_GUARD.begin() {
        *AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT.p().m() = tagged.arrow();
        AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT_GUARD.end();
    }
    *AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT.p().m() = tagged.arrow();
    AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT.p()
}

pub unsafe fn _as_js_segment_iterator_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSSegmentIterator>> {
    _as_js_segment_iterator(obj.base.ptr())
}

pub unsafe fn _as_js_segment_iterator(ptr: usize) -> Ptr<Ptr<JSSegmentIterator>> {
    let tagged = unchecked_cast::<Tagged<JSSegmentIterator>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_SEGMENT_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_SEGMENT_ITERATOR_RESULT.p().m() = tagged.arrow();
        AS_JS_SEGMENT_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_SEGMENT_ITERATOR_RESULT.p().m() = tagged.arrow();
    AS_JS_SEGMENT_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_segmenter_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSSegmenter>> {
    _as_js_segmenter(obj.base.ptr())
}

pub unsafe fn _as_js_segmenter(ptr: usize) -> Ptr<Ptr<JSSegmenter>> {
    let tagged = unchecked_cast::<Tagged<JSSegmenter>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_SEGMENTER_RESULT_GUARD.begin() {
        *AS_JS_SEGMENTER_RESULT.p().m() = tagged.arrow();
        AS_JS_SEGMENTER_RESULT_GUARD.end();
    }
    *AS_JS_SEGMENTER_RESULT.p().m() = tagged.arrow();
    AS_JS_SEGMENTER_RESULT.p()
}

pub unsafe fn _as_js_segments_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSSegments>> {
    _as_js_segments(obj.base.ptr())
}

pub unsafe fn _as_js_segments(ptr: usize) -> Ptr<Ptr<JSSegments>> {
    let tagged = unchecked_cast::<Tagged<JSSegments>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_SEGMENTS_RESULT_GUARD.begin() {
        *AS_JS_SEGMENTS_RESULT.p().m() = tagged.arrow();
        AS_JS_SEGMENTS_RESULT_GUARD.end();
    }
    *AS_JS_SEGMENTS_RESULT.p().m() = tagged.arrow();
    AS_JS_SEGMENTS_RESULT.p()
}

pub unsafe fn _as_js_set_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSSet>> { _as_js_set(obj.base.ptr()) }

pub unsafe fn _as_js_set(ptr: usize) -> Ptr<Ptr<JSSet>> {
    let tagged = unchecked_cast::<Tagged<JSSet>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_SET_RESULT_GUARD.begin() {
        *AS_JS_SET_RESULT.p().m() = tagged.arrow();
        AS_JS_SET_RESULT_GUARD.end();
    }
    *AS_JS_SET_RESULT.p().m() = tagged.arrow();
    AS_JS_SET_RESULT.p()
}

pub unsafe fn _as_js_set_iterator_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSSetIterator>> {
    _as_js_set_iterator(obj.base.ptr())
}

pub unsafe fn _as_js_set_iterator(ptr: usize) -> Ptr<Ptr<JSSetIterator>> {
    let tagged = unchecked_cast::<Tagged<JSSetIterator>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_SET_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_SET_ITERATOR_RESULT.p().m() = tagged.arrow();
        AS_JS_SET_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_SET_ITERATOR_RESULT.p().m() = tagged.arrow();
    AS_JS_SET_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_shadow_realm_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSShadowRealm>> {
    _as_js_shadow_realm(obj.base.ptr())
}

pub unsafe fn _as_js_shadow_realm(ptr: usize) -> Ptr<Ptr<JSShadowRealm>> {
    let tagged = unchecked_cast::<Tagged<JSShadowRealm>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_SHADOW_REALM_RESULT_GUARD.begin() {
        *AS_JS_SHADOW_REALM_RESULT.p().m() = tagged.arrow();
        AS_JS_SHADOW_REALM_RESULT_GUARD.end();
    }
    *AS_JS_SHADOW_REALM_RESULT.p().m() = tagged.arrow();
    AS_JS_SHADOW_REALM_RESULT.p()
}

pub unsafe fn _as_js_special_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSSpecialObject>> {
    _as_js_special_object(obj.base.ptr())
}

pub unsafe fn _as_js_special_object(ptr: usize) -> Ptr<Ptr<JSSpecialObject>> {
    let tagged = unchecked_cast::<Tagged<JSSpecialObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_SPECIAL_OBJECT_RESULT_GUARD.begin() {
        *AS_JS_SPECIAL_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_JS_SPECIAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_JS_SPECIAL_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_JS_SPECIAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_js_string_iterator_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSStringIterator>> {
    _as_js_string_iterator(obj.base.ptr())
}

pub unsafe fn _as_js_string_iterator(ptr: usize) -> Ptr<Ptr<JSStringIterator>> {
    let tagged = unchecked_cast::<Tagged<JSStringIterator>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_STRING_ITERATOR_RESULT_GUARD.begin() {
        *AS_JS_STRING_ITERATOR_RESULT.p().m() = tagged.arrow();
        AS_JS_STRING_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JS_STRING_ITERATOR_RESULT.p().m() = tagged.arrow();
    AS_JS_STRING_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_sync_disposable_stack_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSSyncDisposableStack>> {
    _as_js_sync_disposable_stack(obj.base.ptr())
}

pub unsafe fn _as_js_sync_disposable_stack(ptr: usize) -> Ptr<Ptr<JSSyncDisposableStack>> {
    let tagged = unchecked_cast::<Tagged<JSSyncDisposableStack>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_SYNC_DISPOSABLE_STACK_RESULT_GUARD.begin() {
        *AS_JS_SYNC_DISPOSABLE_STACK_RESULT.p().m() = tagged.arrow();
        AS_JS_SYNC_DISPOSABLE_STACK_RESULT_GUARD.end();
    }
    *AS_JS_SYNC_DISPOSABLE_STACK_RESULT.p().m() = tagged.arrow();
    AS_JS_SYNC_DISPOSABLE_STACK_RESULT.p()
}

pub unsafe fn _as_js_temporal_duration_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSTemporalDuration>> {
    _as_js_temporal_duration(obj.base.ptr())
}

pub unsafe fn _as_js_temporal_duration(ptr: usize) -> Ptr<Ptr<JSTemporalDuration>> {
    let tagged = unchecked_cast::<Tagged<JSTemporalDuration>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_TEMPORAL_DURATION_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_DURATION_RESULT.p().m() = tagged.arrow();
        AS_JS_TEMPORAL_DURATION_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_DURATION_RESULT.p().m() = tagged.arrow();
    AS_JS_TEMPORAL_DURATION_RESULT.p()
}

pub unsafe fn _as_js_temporal_instant_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSTemporalInstant>> {
    _as_js_temporal_instant(obj.base.ptr())
}

pub unsafe fn _as_js_temporal_instant(ptr: usize) -> Ptr<Ptr<JSTemporalInstant>> {
    let tagged = unchecked_cast::<Tagged<JSTemporalInstant>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_TEMPORAL_INSTANT_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_INSTANT_RESULT.p().m() = tagged.arrow();
        AS_JS_TEMPORAL_INSTANT_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_INSTANT_RESULT.p().m() = tagged.arrow();
    AS_JS_TEMPORAL_INSTANT_RESULT.p()
}

pub unsafe fn _as_js_temporal_plain_date_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSTemporalPlainDate>> {
    _as_js_temporal_plain_date(obj.base.ptr())
}

pub unsafe fn _as_js_temporal_plain_date(ptr: usize) -> Ptr<Ptr<JSTemporalPlainDate>> {
    let tagged = unchecked_cast::<Tagged<JSTemporalPlainDate>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_TEMPORAL_PLAIN_DATE_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_PLAIN_DATE_RESULT.p().m() = tagged.arrow();
        AS_JS_TEMPORAL_PLAIN_DATE_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_PLAIN_DATE_RESULT.p().m() = tagged.arrow();
    AS_JS_TEMPORAL_PLAIN_DATE_RESULT.p()
}

pub unsafe fn _as_js_temporal_plain_date_time_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSTemporalPlainDateTime>> {
    _as_js_temporal_plain_date_time(obj.base.ptr())
}

pub unsafe fn _as_js_temporal_plain_date_time(ptr: usize) -> Ptr<Ptr<JSTemporalPlainDateTime>> {
    let tagged =
        unchecked_cast::<Tagged<JSTemporalPlainDateTime>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT.p().m() = tagged.arrow();
        AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT.p().m() = tagged.arrow();
    AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT.p()
}

pub unsafe fn _as_js_temporal_plain_month_day_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSTemporalPlainMonthDay>> {
    _as_js_temporal_plain_month_day(obj.base.ptr())
}

pub unsafe fn _as_js_temporal_plain_month_day(ptr: usize) -> Ptr<Ptr<JSTemporalPlainMonthDay>> {
    let tagged =
        unchecked_cast::<Tagged<JSTemporalPlainMonthDay>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT.p().m() = tagged.arrow();
        AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT.p().m() = tagged.arrow();
    AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT.p()
}

pub unsafe fn _as_js_temporal_plain_time_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSTemporalPlainTime>> {
    _as_js_temporal_plain_time(obj.base.ptr())
}

pub unsafe fn _as_js_temporal_plain_time(ptr: usize) -> Ptr<Ptr<JSTemporalPlainTime>> {
    let tagged = unchecked_cast::<Tagged<JSTemporalPlainTime>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_TEMPORAL_PLAIN_TIME_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_PLAIN_TIME_RESULT.p().m() = tagged.arrow();
        AS_JS_TEMPORAL_PLAIN_TIME_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_PLAIN_TIME_RESULT.p().m() = tagged.arrow();
    AS_JS_TEMPORAL_PLAIN_TIME_RESULT.p()
}

pub unsafe fn _as_js_temporal_plain_year_month_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSTemporalPlainYearMonth>> {
    _as_js_temporal_plain_year_month(obj.base.ptr())
}

pub unsafe fn _as_js_temporal_plain_year_month(ptr: usize) -> Ptr<Ptr<JSTemporalPlainYearMonth>> {
    let tagged =
        unchecked_cast::<Tagged<JSTemporalPlainYearMonth>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT.p().m() = tagged.arrow();
        AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT.p().m() = tagged.arrow();
    AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT.p()
}

pub unsafe fn _as_js_temporal_zoned_date_time_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSTemporalZonedDateTime>> {
    _as_js_temporal_zoned_date_time(obj.base.ptr())
}

pub unsafe fn _as_js_temporal_zoned_date_time(ptr: usize) -> Ptr<Ptr<JSTemporalZonedDateTime>> {
    let tagged =
        unchecked_cast::<Tagged<JSTemporalZonedDateTime>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT_GUARD.begin() {
        *AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT.p().m() = tagged.arrow();
        AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT_GUARD.end();
    }
    *AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT.p().m() = tagged.arrow();
    AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT.p()
}

pub unsafe fn _as_js_typed_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSTypedArray>> {
    _as_js_typed_array(obj.base.ptr())
}

pub unsafe fn _as_js_typed_array(ptr: usize) -> Ptr<Ptr<JSTypedArray>> {
    let tagged = unchecked_cast::<Tagged<JSTypedArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_TYPED_ARRAY_RESULT_GUARD.begin() {
        *AS_JS_TYPED_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_JS_TYPED_ARRAY_RESULT_GUARD.end();
    }
    *AS_JS_TYPED_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_JS_TYPED_ARRAY_RESULT.p()
}

pub unsafe fn _as_jsv8_break_iterator_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSV8BreakIterator>> {
    _as_jsv8_break_iterator(obj.base.ptr())
}

pub unsafe fn _as_jsv8_break_iterator(ptr: usize) -> Ptr<Ptr<JSV8BreakIterator>> {
    let tagged = unchecked_cast::<Tagged<JSV8BreakIterator>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JSV8_BREAK_ITERATOR_RESULT_GUARD.begin() {
        *AS_JSV8_BREAK_ITERATOR_RESULT.p().m() = tagged.arrow();
        AS_JSV8_BREAK_ITERATOR_RESULT_GUARD.end();
    }
    *AS_JSV8_BREAK_ITERATOR_RESULT.p().m() = tagged.arrow();
    AS_JSV8_BREAK_ITERATOR_RESULT.p()
}

pub unsafe fn _as_js_valid_iterator_wrapper_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<JSValidIteratorWrapper>> {
    _as_js_valid_iterator_wrapper(obj.base.ptr())
}

pub unsafe fn _as_js_valid_iterator_wrapper(ptr: usize) -> Ptr<Ptr<JSValidIteratorWrapper>> {
    let tagged =
        unchecked_cast::<Tagged<JSValidIteratorWrapper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_VALID_ITERATOR_WRAPPER_RESULT_GUARD.begin() {
        *AS_JS_VALID_ITERATOR_WRAPPER_RESULT.p().m() = tagged.arrow();
        AS_JS_VALID_ITERATOR_WRAPPER_RESULT_GUARD.end();
    }
    *AS_JS_VALID_ITERATOR_WRAPPER_RESULT.p().m() = tagged.arrow();
    AS_JS_VALID_ITERATOR_WRAPPER_RESULT.p()
}

pub unsafe fn _as_js_weak_collection_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSWeakCollection>> {
    _as_js_weak_collection(obj.base.ptr())
}

pub unsafe fn _as_js_weak_collection(ptr: usize) -> Ptr<Ptr<JSWeakCollection>> {
    let tagged = unchecked_cast::<Tagged<JSWeakCollection>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_WEAK_COLLECTION_RESULT_GUARD.begin() {
        *AS_JS_WEAK_COLLECTION_RESULT.p().m() = tagged.arrow();
        AS_JS_WEAK_COLLECTION_RESULT_GUARD.end();
    }
    *AS_JS_WEAK_COLLECTION_RESULT.p().m() = tagged.arrow();
    AS_JS_WEAK_COLLECTION_RESULT.p()
}

pub unsafe fn _as_js_weak_map_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSWeakMap>> {
    _as_js_weak_map(obj.base.ptr())
}

pub unsafe fn _as_js_weak_map(ptr: usize) -> Ptr<Ptr<JSWeakMap>> {
    let tagged = unchecked_cast::<Tagged<JSWeakMap>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_WEAK_MAP_RESULT_GUARD.begin() {
        *AS_JS_WEAK_MAP_RESULT.p().m() = tagged.arrow();
        AS_JS_WEAK_MAP_RESULT_GUARD.end();
    }
    *AS_JS_WEAK_MAP_RESULT.p().m() = tagged.arrow();
    AS_JS_WEAK_MAP_RESULT.p()
}

pub unsafe fn _as_js_weak_ref_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSWeakRef>> {
    _as_js_weak_ref(obj.base.ptr())
}

pub unsafe fn _as_js_weak_ref(ptr: usize) -> Ptr<Ptr<JSWeakRef>> {
    let tagged = unchecked_cast::<Tagged<JSWeakRef>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_WEAK_REF_RESULT_GUARD.begin() {
        *AS_JS_WEAK_REF_RESULT.p().m() = tagged.arrow();
        AS_JS_WEAK_REF_RESULT_GUARD.end();
    }
    *AS_JS_WEAK_REF_RESULT.p().m() = tagged.arrow();
    AS_JS_WEAK_REF_RESULT.p()
}

pub unsafe fn _as_js_weak_set_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSWeakSet>> {
    _as_js_weak_set(obj.base.ptr())
}

pub unsafe fn _as_js_weak_set(ptr: usize) -> Ptr<Ptr<JSWeakSet>> {
    let tagged = unchecked_cast::<Tagged<JSWeakSet>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_WEAK_SET_RESULT_GUARD.begin() {
        *AS_JS_WEAK_SET_RESULT.p().m() = tagged.arrow();
        AS_JS_WEAK_SET_RESULT_GUARD.end();
    }
    *AS_JS_WEAK_SET_RESULT.p().m() = tagged.arrow();
    AS_JS_WEAK_SET_RESULT.p()
}

pub unsafe fn _as_js_wrapped_function_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<JSWrappedFunction>> {
    _as_js_wrapped_function(obj.base.ptr())
}

pub unsafe fn _as_js_wrapped_function(ptr: usize) -> Ptr<Ptr<JSWrappedFunction>> {
    let tagged = unchecked_cast::<Tagged<JSWrappedFunction>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_JS_WRAPPED_FUNCTION_RESULT_GUARD.begin() {
        *AS_JS_WRAPPED_FUNCTION_RESULT.p().m() = tagged.arrow();
        AS_JS_WRAPPED_FUNCTION_RESULT_GUARD.end();
    }
    *AS_JS_WRAPPED_FUNCTION_RESULT.p().m() = tagged.arrow();
    AS_JS_WRAPPED_FUNCTION_RESULT.p()
}

pub unsafe fn _as_load_handler_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<LoadHandler>> {
    _as_load_handler(obj.base.ptr())
}

pub unsafe fn _as_load_handler(ptr: usize) -> Ptr<Ptr<LoadHandler>> {
    let tagged = unchecked_cast::<Tagged<LoadHandler>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_LOAD_HANDLER_RESULT_GUARD.begin() {
        *AS_LOAD_HANDLER_RESULT.p().m() = tagged.arrow();
        AS_LOAD_HANDLER_RESULT_GUARD.end();
    }
    *AS_LOAD_HANDLER_RESULT.p().m() = tagged.arrow();
    AS_LOAD_HANDLER_RESULT.p()
}

pub unsafe fn _as_map_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Map>> { _as_map(obj.base.ptr()) }

pub unsafe fn _as_map(ptr: usize) -> Ptr<Ptr<Map>> {
    let tagged = unchecked_cast::<Tagged<Map>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_MAP_RESULT_GUARD.begin() {
        *AS_MAP_RESULT.p().m() = tagged.arrow();
        AS_MAP_RESULT_GUARD.end();
    }
    *AS_MAP_RESULT.p().m() = tagged.arrow();
    AS_MAP_RESULT.p()
}

pub unsafe fn _as_mega_dom_handler_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<MegaDomHandler>> {
    _as_mega_dom_handler(obj.base.ptr())
}

pub unsafe fn _as_mega_dom_handler(ptr: usize) -> Ptr<Ptr<MegaDomHandler>> {
    let tagged = unchecked_cast::<Tagged<MegaDomHandler>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_MEGA_DOM_HANDLER_RESULT_GUARD.begin() {
        *AS_MEGA_DOM_HANDLER_RESULT.p().m() = tagged.arrow();
        AS_MEGA_DOM_HANDLER_RESULT_GUARD.end();
    }
    *AS_MEGA_DOM_HANDLER_RESULT.p().m() = tagged.arrow();
    AS_MEGA_DOM_HANDLER_RESULT.p()
}

pub unsafe fn _as_microtask_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Microtask>> {
    _as_microtask(obj.base.ptr())
}

pub unsafe fn _as_microtask(ptr: usize) -> Ptr<Ptr<Microtask>> {
    let tagged = unchecked_cast::<Tagged<Microtask>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_MICROTASK_RESULT_GUARD.begin() {
        *AS_MICROTASK_RESULT.p().m() = tagged.arrow();
        AS_MICROTASK_RESULT_GUARD.end();
    }
    *AS_MICROTASK_RESULT.p().m() = tagged.arrow();
    AS_MICROTASK_RESULT.p()
}

pub unsafe fn _as_module_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Module>> { _as_module(obj.base.ptr()) }

pub unsafe fn _as_module(ptr: usize) -> Ptr<Ptr<Module>> {
    let tagged = unchecked_cast::<Tagged<Module>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_MODULE_RESULT_GUARD.begin() {
        *AS_MODULE_RESULT.p().m() = tagged.arrow();
        AS_MODULE_RESULT_GUARD.end();
    }
    *AS_MODULE_RESULT.p().m() = tagged.arrow();
    AS_MODULE_RESULT.p()
}

pub unsafe fn _as_name_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Name>> { _as_name(obj.base.ptr()) }

pub unsafe fn _as_name(ptr: usize) -> Ptr<Ptr<Name>> {
    let tagged = unchecked_cast::<Tagged<Name>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_NAME_RESULT_GUARD.begin() {
        *AS_NAME_RESULT.p().m() = tagged.arrow();
        AS_NAME_RESULT_GUARD.end();
    }
    *AS_NAME_RESULT.p().m() = tagged.arrow();
    AS_NAME_RESULT.p()
}

pub unsafe fn _as_name_dictionary_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<NameDictionary>> {
    _as_name_dictionary(obj.base.ptr())
}

pub unsafe fn _as_name_dictionary(ptr: usize) -> Ptr<Ptr<NameDictionary>> {
    let tagged = unchecked_cast::<Tagged<NameDictionary>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_NAME_DICTIONARY_RESULT_GUARD.begin() {
        *AS_NAME_DICTIONARY_RESULT.p().m() = tagged.arrow();
        AS_NAME_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_NAME_DICTIONARY_RESULT.p().m() = tagged.arrow();
    AS_NAME_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_name_to_index_hash_table_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<NameToIndexHashTable>> {
    _as_name_to_index_hash_table(obj.base.ptr())
}

pub unsafe fn _as_name_to_index_hash_table(ptr: usize) -> Ptr<Ptr<NameToIndexHashTable>> {
    let tagged = unchecked_cast::<Tagged<NameToIndexHashTable>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_NAME_TO_INDEX_HASH_TABLE_RESULT_GUARD.begin() {
        *AS_NAME_TO_INDEX_HASH_TABLE_RESULT.p().m() = tagged.arrow();
        AS_NAME_TO_INDEX_HASH_TABLE_RESULT_GUARD.end();
    }
    *AS_NAME_TO_INDEX_HASH_TABLE_RESULT.p().m() = tagged.arrow();
    AS_NAME_TO_INDEX_HASH_TABLE_RESULT.p()
}

pub unsafe fn _as_native_context_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<NativeContext>> {
    _as_native_context(obj.base.ptr())
}

pub unsafe fn _as_native_context(ptr: usize) -> Ptr<Ptr<NativeContext>> {
    let tagged = unchecked_cast::<Tagged<NativeContext>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_NATIVE_CONTEXT_RESULT_GUARD.begin() {
        *AS_NATIVE_CONTEXT_RESULT.p().m() = tagged.arrow();
        AS_NATIVE_CONTEXT_RESULT_GUARD.end();
    }
    *AS_NATIVE_CONTEXT_RESULT.p().m() = tagged.arrow();
    AS_NATIVE_CONTEXT_RESULT.p()
}

pub unsafe fn _as_normalized_map_cache_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<NormalizedMapCache>> {
    _as_normalized_map_cache(obj.base.ptr())
}

pub unsafe fn _as_normalized_map_cache(ptr: usize) -> Ptr<Ptr<NormalizedMapCache>> {
    let tagged = unchecked_cast::<Tagged<NormalizedMapCache>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_NORMALIZED_MAP_CACHE_RESULT_GUARD.begin() {
        *AS_NORMALIZED_MAP_CACHE_RESULT.p().m() = tagged.arrow();
        AS_NORMALIZED_MAP_CACHE_RESULT_GUARD.end();
    }
    *AS_NORMALIZED_MAP_CACHE_RESULT.p().m() = tagged.arrow();
    AS_NORMALIZED_MAP_CACHE_RESULT.p()
}

pub unsafe fn _as_number_dictionary_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<NumberDictionary>> {
    _as_number_dictionary(obj.base.ptr())
}

pub unsafe fn _as_number_dictionary(ptr: usize) -> Ptr<Ptr<NumberDictionary>> {
    let tagged = unchecked_cast::<Tagged<NumberDictionary>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_NUMBER_DICTIONARY_RESULT_GUARD.begin() {
        *AS_NUMBER_DICTIONARY_RESULT.p().m() = tagged.arrow();
        AS_NUMBER_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_NUMBER_DICTIONARY_RESULT.p().m() = tagged.arrow();
    AS_NUMBER_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_object_boilerplate_description_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<ObjectBoilerplateDescription>> {
    _as_object_boilerplate_description(obj.base.ptr())
}

pub unsafe fn _as_object_boilerplate_description(ptr: usize) -> Ptr<Ptr<ObjectBoilerplateDescription>> {
    let tagged =
        unchecked_cast::<Tagged<ObjectBoilerplateDescription>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT_GUARD.begin() {
        *AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT.p().m() = tagged.arrow();
        AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT_GUARD.end();
    }
    *AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT.p().m() = tagged.arrow();
    AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT.p()
}

pub unsafe fn _as_object_hash_set_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ObjectHashSet>> {
    _as_object_hash_set(obj.base.ptr())
}

pub unsafe fn _as_object_hash_set(ptr: usize) -> Ptr<Ptr<ObjectHashSet>> {
    let tagged = unchecked_cast::<Tagged<ObjectHashSet>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_OBJECT_HASH_SET_RESULT_GUARD.begin() {
        *AS_OBJECT_HASH_SET_RESULT.p().m() = tagged.arrow();
        AS_OBJECT_HASH_SET_RESULT_GUARD.end();
    }
    *AS_OBJECT_HASH_SET_RESULT.p().m() = tagged.arrow();
    AS_OBJECT_HASH_SET_RESULT.p()
}

pub unsafe fn _as_object_hash_table_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ObjectHashTable>> {
    _as_object_hash_table(obj.base.ptr())
}

pub unsafe fn _as_object_hash_table(ptr: usize) -> Ptr<Ptr<ObjectHashTable>> {
    let tagged = unchecked_cast::<Tagged<ObjectHashTable>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_OBJECT_HASH_TABLE_RESULT_GUARD.begin() {
        *AS_OBJECT_HASH_TABLE_RESULT.p().m() = tagged.arrow();
        AS_OBJECT_HASH_TABLE_RESULT_GUARD.end();
    }
    *AS_OBJECT_HASH_TABLE_RESULT.p().m() = tagged.arrow();
    AS_OBJECT_HASH_TABLE_RESULT.p()
}

pub unsafe fn _as_object_template_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ObjectTemplateInfo>> {
    _as_object_template_info(obj.base.ptr())
}

pub unsafe fn _as_object_template_info(ptr: usize) -> Ptr<Ptr<ObjectTemplateInfo>> {
    let tagged = unchecked_cast::<Tagged<ObjectTemplateInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_OBJECT_TEMPLATE_INFO_RESULT_GUARD.begin() {
        *AS_OBJECT_TEMPLATE_INFO_RESULT.p().m() = tagged.arrow();
        AS_OBJECT_TEMPLATE_INFO_RESULT_GUARD.end();
    }
    *AS_OBJECT_TEMPLATE_INFO_RESULT.p().m() = tagged.arrow();
    AS_OBJECT_TEMPLATE_INFO_RESULT.p()
}

pub unsafe fn _as_object_two_hash_table_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ObjectTwoHashTable>> {
    _as_object_two_hash_table(obj.base.ptr())
}

pub unsafe fn _as_object_two_hash_table(ptr: usize) -> Ptr<Ptr<ObjectTwoHashTable>> {
    let tagged = unchecked_cast::<Tagged<ObjectTwoHashTable>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_OBJECT_TWO_HASH_TABLE_RESULT_GUARD.begin() {
        *AS_OBJECT_TWO_HASH_TABLE_RESULT.p().m() = tagged.arrow();
        AS_OBJECT_TWO_HASH_TABLE_RESULT_GUARD.end();
    }
    *AS_OBJECT_TWO_HASH_TABLE_RESULT.p().m() = tagged.arrow();
    AS_OBJECT_TWO_HASH_TABLE_RESULT.p()
}

pub unsafe fn _as_oddball_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Oddball>> { _as_oddball(obj.base.ptr()) }

pub unsafe fn _as_oddball(ptr: usize) -> Ptr<Ptr<Oddball>> {
    let tagged = unchecked_cast::<Tagged<Oddball>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_ODDBALL_RESULT_GUARD.begin() {
        *AS_ODDBALL_RESULT.p().m() = tagged.arrow();
        AS_ODDBALL_RESULT_GUARD.end();
    }
    *AS_ODDBALL_RESULT.p().m() = tagged.arrow();
    AS_ODDBALL_RESULT.p()
}

pub unsafe fn _as_on_heap_basic_block_profiler_data_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<OnHeapBasicBlockProfilerData>> {
    _as_on_heap_basic_block_profiler_data(obj.base.ptr())
}

pub unsafe fn _as_on_heap_basic_block_profiler_data(ptr: usize) -> Ptr<Ptr<OnHeapBasicBlockProfilerData>> {
    let tagged =
        unchecked_cast::<Tagged<OnHeapBasicBlockProfilerData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT_GUARD.begin() {
        *AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT.p().m() = tagged.arrow();
        AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT_GUARD.end();
    }
    *AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT.p().m() = tagged.arrow();
    AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT.p()
}

pub unsafe fn _as_ordered_hash_map_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<OrderedHashMap>> {
    _as_ordered_hash_map(obj.base.ptr())
}

pub unsafe fn _as_ordered_hash_map(ptr: usize) -> Ptr<Ptr<OrderedHashMap>> {
    let tagged = unchecked_cast::<Tagged<OrderedHashMap>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_ORDERED_HASH_MAP_RESULT_GUARD.begin() {
        *AS_ORDERED_HASH_MAP_RESULT.p().m() = tagged.arrow();
        AS_ORDERED_HASH_MAP_RESULT_GUARD.end();
    }
    *AS_ORDERED_HASH_MAP_RESULT.p().m() = tagged.arrow();
    AS_ORDERED_HASH_MAP_RESULT.p()
}

pub unsafe fn _as_ordered_hash_set_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<OrderedHashSet>> {
    _as_ordered_hash_set(obj.base.ptr())
}

pub unsafe fn _as_ordered_hash_set(ptr: usize) -> Ptr<Ptr<OrderedHashSet>> {
    let tagged = unchecked_cast::<Tagged<OrderedHashSet>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_ORDERED_HASH_SET_RESULT_GUARD.begin() {
        *AS_ORDERED_HASH_SET_RESULT.p().m() = tagged.arrow();
        AS_ORDERED_HASH_SET_RESULT_GUARD.end();
    }
    *AS_ORDERED_HASH_SET_RESULT.p().m() = tagged.arrow();
    AS_ORDERED_HASH_SET_RESULT.p()
}

pub unsafe fn _as_ordered_name_dictionary_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<OrderedNameDictionary>> {
    _as_ordered_name_dictionary(obj.base.ptr())
}

pub unsafe fn _as_ordered_name_dictionary(ptr: usize) -> Ptr<Ptr<OrderedNameDictionary>> {
    let tagged = unchecked_cast::<Tagged<OrderedNameDictionary>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_ORDERED_NAME_DICTIONARY_RESULT_GUARD.begin() {
        *AS_ORDERED_NAME_DICTIONARY_RESULT.p().m() = tagged.arrow();
        AS_ORDERED_NAME_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_ORDERED_NAME_DICTIONARY_RESULT.p().m() = tagged.arrow();
    AS_ORDERED_NAME_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_preparse_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<PreparseData>> {
    _as_preparse_data(obj.base.ptr())
}

pub unsafe fn _as_preparse_data(ptr: usize) -> Ptr<Ptr<PreparseData>> {
    let tagged = unchecked_cast::<Tagged<PreparseData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_PREPARSE_DATA_RESULT_GUARD.begin() {
        *AS_PREPARSE_DATA_RESULT.p().m() = tagged.arrow();
        AS_PREPARSE_DATA_RESULT_GUARD.end();
    }
    *AS_PREPARSE_DATA_RESULT.p().m() = tagged.arrow();
    AS_PREPARSE_DATA_RESULT.p()
}

pub unsafe fn _as_primitive_heap_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<PrimitiveHeapObject>> {
    _as_primitive_heap_object(obj.base.ptr())
}

pub unsafe fn _as_primitive_heap_object(ptr: usize) -> Ptr<Ptr<PrimitiveHeapObject>> {
    let tagged = unchecked_cast::<Tagged<PrimitiveHeapObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_PRIMITIVE_HEAP_OBJECT_RESULT_GUARD.begin() {
        *AS_PRIMITIVE_HEAP_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_PRIMITIVE_HEAP_OBJECT_RESULT_GUARD.end();
    }
    *AS_PRIMITIVE_HEAP_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_PRIMITIVE_HEAP_OBJECT_RESULT.p()
}

pub unsafe fn _as_promise_reaction_job_task_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<PromiseReactionJobTask>> {
    _as_promise_reaction_job_task(obj.base.ptr())
}

pub unsafe fn _as_promise_reaction_job_task(ptr: usize) -> Ptr<Ptr<PromiseReactionJobTask>> {
    let tagged =
        unchecked_cast::<Tagged<PromiseReactionJobTask>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_PROMISE_REACTION_JOB_TASK_RESULT_GUARD.begin() {
        *AS_PROMISE_REACTION_JOB_TASK_RESULT.p().m() = tagged.arrow();
        AS_PROMISE_REACTION_JOB_TASK_RESULT_GUARD.end();
    }
    *AS_PROMISE_REACTION_JOB_TASK_RESULT.p().m() = tagged.arrow();
    AS_PROMISE_REACTION_JOB_TASK_RESULT.p()
}

pub unsafe fn _as_property_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<PropertyArray>> {
    _as_property_array(obj.base.ptr())
}

pub unsafe fn _as_property_array(ptr: usize) -> Ptr<Ptr<PropertyArray>> {
    let tagged = unchecked_cast::<Tagged<PropertyArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_PROPERTY_ARRAY_RESULT_GUARD.begin() {
        *AS_PROPERTY_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_PROPERTY_ARRAY_RESULT_GUARD.end();
    }
    *AS_PROPERTY_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_PROPERTY_ARRAY_RESULT.p()
}

pub unsafe fn _as_property_cell_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<PropertyCell>> {
    _as_property_cell(obj.base.ptr())
}

pub unsafe fn _as_property_cell(ptr: usize) -> Ptr<Ptr<PropertyCell>> {
    let tagged = unchecked_cast::<Tagged<PropertyCell>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_PROPERTY_CELL_RESULT_GUARD.begin() {
        *AS_PROPERTY_CELL_RESULT.p().m() = tagged.arrow();
        AS_PROPERTY_CELL_RESULT_GUARD.end();
    }
    *AS_PROPERTY_CELL_RESULT.p().m() = tagged.arrow();
    AS_PROPERTY_CELL_RESULT.p()
}

pub unsafe fn _as_regexp_match_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<RegExpMatchInfo>> {
    _as_regexp_match_info(obj.base.ptr())
}

pub unsafe fn _as_regexp_match_info(ptr: usize) -> Ptr<Ptr<RegExpMatchInfo>> {
    let tagged = unchecked_cast::<Tagged<RegExpMatchInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_REGEXP_MATCH_INFO_RESULT_GUARD.begin() {
        *AS_REGEXP_MATCH_INFO_RESULT.p().m() = tagged.arrow();
        AS_REGEXP_MATCH_INFO_RESULT_GUARD.end();
    }
    *AS_REGEXP_MATCH_INFO_RESULT.p().m() = tagged.arrow();
    AS_REGEXP_MATCH_INFO_RESULT.p()
}

pub unsafe fn _as_registered_symbol_table_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<RegisteredSymbolTable>> {
    _as_registered_symbol_table(obj.base.ptr())
}

pub unsafe fn _as_registered_symbol_table(ptr: usize) -> Ptr<Ptr<RegisteredSymbolTable>> {
    let tagged = unchecked_cast::<Tagged<RegisteredSymbolTable>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_REGISTERED_SYMBOL_TABLE_RESULT_GUARD.begin() {
        *AS_REGISTERED_SYMBOL_TABLE_RESULT.p().m() = tagged.arrow();
        AS_REGISTERED_SYMBOL_TABLE_RESULT_GUARD.end();
    }
    *AS_REGISTERED_SYMBOL_TABLE_RESULT.p().m() = tagged.arrow();
    AS_REGISTERED_SYMBOL_TABLE_RESULT.p()
}

pub unsafe fn _as_scope_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ScopeInfo>> {
    _as_scope_info(obj.base.ptr())
}

pub unsafe fn _as_scope_info(ptr: usize) -> Ptr<Ptr<ScopeInfo>> {
    let tagged = unchecked_cast::<Tagged<ScopeInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SCOPE_INFO_RESULT_GUARD.begin() {
        *AS_SCOPE_INFO_RESULT.p().m() = tagged.arrow();
        AS_SCOPE_INFO_RESULT_GUARD.end();
    }
    *AS_SCOPE_INFO_RESULT.p().m() = tagged.arrow();
    AS_SCOPE_INFO_RESULT.p()
}

pub unsafe fn _as_script_context_table_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ScriptContextTable>> {
    _as_script_context_table(obj.base.ptr())
}

pub unsafe fn _as_script_context_table(ptr: usize) -> Ptr<Ptr<ScriptContextTable>> {
    let tagged = unchecked_cast::<Tagged<ScriptContextTable>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SCRIPT_CONTEXT_TABLE_RESULT_GUARD.begin() {
        *AS_SCRIPT_CONTEXT_TABLE_RESULT.p().m() = tagged.arrow();
        AS_SCRIPT_CONTEXT_TABLE_RESULT_GUARD.end();
    }
    *AS_SCRIPT_CONTEXT_TABLE_RESULT.p().m() = tagged.arrow();
    AS_SCRIPT_CONTEXT_TABLE_RESULT.p()
}

pub unsafe fn _as_seq_one_byte_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SeqOneByteString>> {
    _as_seq_one_byte_string(obj.base.ptr())
}

pub unsafe fn _as_seq_one_byte_string(ptr: usize) -> Ptr<Ptr<SeqOneByteString>> {
    let tagged = unchecked_cast::<Tagged<SeqOneByteString>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SEQ_ONE_BYTE_STRING_RESULT_GUARD.begin() {
        *AS_SEQ_ONE_BYTE_STRING_RESULT.p().m() = tagged.arrow();
        AS_SEQ_ONE_BYTE_STRING_RESULT_GUARD.end();
    }
    *AS_SEQ_ONE_BYTE_STRING_RESULT.p().m() = tagged.arrow();
    AS_SEQ_ONE_BYTE_STRING_RESULT.p()
}

pub unsafe fn _as_seq_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SeqString>> {
    _as_seq_string(obj.base.ptr())
}

pub unsafe fn _as_seq_string(ptr: usize) -> Ptr<Ptr<SeqString>> {
    let tagged = unchecked_cast::<Tagged<SeqString>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SEQ_STRING_RESULT_GUARD.begin() {
        *AS_SEQ_STRING_RESULT.p().m() = tagged.arrow();
        AS_SEQ_STRING_RESULT_GUARD.end();
    }
    *AS_SEQ_STRING_RESULT.p().m() = tagged.arrow();
    AS_SEQ_STRING_RESULT.p()
}

pub unsafe fn _as_seq_two_byte_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SeqTwoByteString>> {
    _as_seq_two_byte_string(obj.base.ptr())
}

pub unsafe fn _as_seq_two_byte_string(ptr: usize) -> Ptr<Ptr<SeqTwoByteString>> {
    let tagged = unchecked_cast::<Tagged<SeqTwoByteString>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SEQ_TWO_BYTE_STRING_RESULT_GUARD.begin() {
        *AS_SEQ_TWO_BYTE_STRING_RESULT.p().m() = tagged.arrow();
        AS_SEQ_TWO_BYTE_STRING_RESULT_GUARD.end();
    }
    *AS_SEQ_TWO_BYTE_STRING_RESULT.p().m() = tagged.arrow();
    AS_SEQ_TWO_BYTE_STRING_RESULT.p()
}

pub unsafe fn _as_shared_function_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SharedFunctionInfo>> {
    _as_shared_function_info(obj.base.ptr())
}

pub unsafe fn _as_shared_function_info(ptr: usize) -> Ptr<Ptr<SharedFunctionInfo>> {
    let tagged = unchecked_cast::<Tagged<SharedFunctionInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SHARED_FUNCTION_INFO_RESULT_GUARD.begin() {
        *AS_SHARED_FUNCTION_INFO_RESULT.p().m() = tagged.arrow();
        AS_SHARED_FUNCTION_INFO_RESULT_GUARD.end();
    }
    *AS_SHARED_FUNCTION_INFO_RESULT.p().m() = tagged.arrow();
    AS_SHARED_FUNCTION_INFO_RESULT.p()
}

pub unsafe fn _as_simple_name_dictionary_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SimpleNameDictionary>> {
    _as_simple_name_dictionary(obj.base.ptr())
}

pub unsafe fn _as_simple_name_dictionary(ptr: usize) -> Ptr<Ptr<SimpleNameDictionary>> {
    let tagged = unchecked_cast::<Tagged<SimpleNameDictionary>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SIMPLE_NAME_DICTIONARY_RESULT_GUARD.begin() {
        *AS_SIMPLE_NAME_DICTIONARY_RESULT.p().m() = tagged.arrow();
        AS_SIMPLE_NAME_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_SIMPLE_NAME_DICTIONARY_RESULT.p().m() = tagged.arrow();
    AS_SIMPLE_NAME_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_simple_number_dictionary_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SimpleNumberDictionary>> {
    _as_simple_number_dictionary(obj.base.ptr())
}

pub unsafe fn _as_simple_number_dictionary(ptr: usize) -> Ptr<Ptr<SimpleNumberDictionary>> {
    let tagged =
        unchecked_cast::<Tagged<SimpleNumberDictionary>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SIMPLE_NUMBER_DICTIONARY_RESULT_GUARD.begin() {
        *AS_SIMPLE_NUMBER_DICTIONARY_RESULT.p().m() = tagged.arrow();
        AS_SIMPLE_NUMBER_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_SIMPLE_NUMBER_DICTIONARY_RESULT.p().m() = tagged.arrow();
    AS_SIMPLE_NUMBER_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_sliced_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SlicedString>> {
    _as_sliced_string(obj.base.ptr())
}

pub unsafe fn _as_sliced_string(ptr: usize) -> Ptr<Ptr<SlicedString>> {
    let tagged = unchecked_cast::<Tagged<SlicedString>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SLICED_STRING_RESULT_GUARD.begin() {
        *AS_SLICED_STRING_RESULT.p().m() = tagged.arrow();
        AS_SLICED_STRING_RESULT_GUARD.end();
    }
    *AS_SLICED_STRING_RESULT.p().m() = tagged.arrow();
    AS_SLICED_STRING_RESULT.p()
}

pub unsafe fn _as_sloppy_arguments_elements_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<SloppyArgumentsElements>> {
    _as_sloppy_arguments_elements(obj.base.ptr())
}

pub unsafe fn _as_sloppy_arguments_elements(ptr: usize) -> Ptr<Ptr<SloppyArgumentsElements>> {
    let tagged =
        unchecked_cast::<Tagged<SloppyArgumentsElements>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT_GUARD.begin() {
        *AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT.p().m() = tagged.arrow();
        AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT_GUARD.end();
    }
    *AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT.p().m() = tagged.arrow();
    AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT.p()
}

pub unsafe fn _as_small_ordered_hash_map_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SmallOrderedHashMap>> {
    _as_small_ordered_hash_map(obj.base.ptr())
}

pub unsafe fn _as_small_ordered_hash_map(ptr: usize) -> Ptr<Ptr<SmallOrderedHashMap>> {
    let tagged = unchecked_cast::<Tagged<SmallOrderedHashMap>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SMALL_ORDERED_HASH_MAP_RESULT_GUARD.begin() {
        *AS_SMALL_ORDERED_HASH_MAP_RESULT.p().m() = tagged.arrow();
        AS_SMALL_ORDERED_HASH_MAP_RESULT_GUARD.end();
    }
    *AS_SMALL_ORDERED_HASH_MAP_RESULT.p().m() = tagged.arrow();
    AS_SMALL_ORDERED_HASH_MAP_RESULT.p()
}

pub unsafe fn _as_small_ordered_hash_set_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SmallOrderedHashSet>> {
    _as_small_ordered_hash_set(obj.base.ptr())
}

pub unsafe fn _as_small_ordered_hash_set(ptr: usize) -> Ptr<Ptr<SmallOrderedHashSet>> {
    let tagged = unchecked_cast::<Tagged<SmallOrderedHashSet>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SMALL_ORDERED_HASH_SET_RESULT_GUARD.begin() {
        *AS_SMALL_ORDERED_HASH_SET_RESULT.p().m() = tagged.arrow();
        AS_SMALL_ORDERED_HASH_SET_RESULT_GUARD.end();
    }
    *AS_SMALL_ORDERED_HASH_SET_RESULT.p().m() = tagged.arrow();
    AS_SMALL_ORDERED_HASH_SET_RESULT.p()
}

pub unsafe fn _as_small_ordered_name_dictionary_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<SmallOrderedNameDictionary>> {
    _as_small_ordered_name_dictionary(obj.base.ptr())
}

pub unsafe fn _as_small_ordered_name_dictionary(ptr: usize) -> Ptr<Ptr<SmallOrderedNameDictionary>> {
    let tagged =
        unchecked_cast::<Tagged<SmallOrderedNameDictionary>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT_GUARD.begin() {
        *AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT.p().m() = tagged.arrow();
        AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT.p().m() = tagged.arrow();
    AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_sort_state_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SortState>> {
    _as_sort_state(obj.base.ptr())
}

pub unsafe fn _as_sort_state(ptr: usize) -> Ptr<Ptr<SortState>> {
    let tagged = unchecked_cast::<Tagged<SortState>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SORT_STATE_RESULT_GUARD.begin() {
        *AS_SORT_STATE_RESULT.p().m() = tagged.arrow();
        AS_SORT_STATE_RESULT_GUARD.end();
    }
    *AS_SORT_STATE_RESULT.p().m() = tagged.arrow();
    AS_SORT_STATE_RESULT.p()
}

pub unsafe fn _as_source_text_module_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SourceTextModule>> {
    _as_source_text_module(obj.base.ptr())
}

pub unsafe fn _as_source_text_module(ptr: usize) -> Ptr<Ptr<SourceTextModule>> {
    let tagged = unchecked_cast::<Tagged<SourceTextModule>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SOURCE_TEXT_MODULE_RESULT_GUARD.begin() {
        *AS_SOURCE_TEXT_MODULE_RESULT.p().m() = tagged.arrow();
        AS_SOURCE_TEXT_MODULE_RESULT_GUARD.end();
    }
    *AS_SOURCE_TEXT_MODULE_RESULT.p().m() = tagged.arrow();
    AS_SOURCE_TEXT_MODULE_RESULT.p()
}

pub unsafe fn _as_source_text_module_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SourceTextModuleInfo>> {
    _as_source_text_module_info(obj.base.ptr())
}

pub unsafe fn _as_source_text_module_info(ptr: usize) -> Ptr<Ptr<SourceTextModuleInfo>> {
    let tagged = unchecked_cast::<Tagged<SourceTextModuleInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SOURCE_TEXT_MODULE_INFO_RESULT_GUARD.begin() {
        *AS_SOURCE_TEXT_MODULE_INFO_RESULT.p().m() = tagged.arrow();
        AS_SOURCE_TEXT_MODULE_INFO_RESULT_GUARD.end();
    }
    *AS_SOURCE_TEXT_MODULE_INFO_RESULT.p().m() = tagged.arrow();
    AS_SOURCE_TEXT_MODULE_INFO_RESULT.p()
}

pub unsafe fn _as_store_handler_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<StoreHandler>> {
    _as_store_handler(obj.base.ptr())
}

pub unsafe fn _as_store_handler(ptr: usize) -> Ptr<Ptr<StoreHandler>> {
    let tagged = unchecked_cast::<Tagged<StoreHandler>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_STORE_HANDLER_RESULT_GUARD.begin() {
        *AS_STORE_HANDLER_RESULT.p().m() = tagged.arrow();
        AS_STORE_HANDLER_RESULT_GUARD.end();
    }
    *AS_STORE_HANDLER_RESULT.p().m() = tagged.arrow();
    AS_STORE_HANDLER_RESULT.p()
}

pub unsafe fn _as_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<String>> { _as_string(obj.base.ptr()) }

pub unsafe fn _as_string(ptr: usize) -> Ptr<Ptr<String>> {
    let tagged = unchecked_cast::<Tagged<String>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_STRING_RESULT_GUARD.begin() {
        *AS_STRING_RESULT.p().m() = tagged.arrow();
        AS_STRING_RESULT_GUARD.end();
    }
    *AS_STRING_RESULT.p().m() = tagged.arrow();
    AS_STRING_RESULT.p()
}

pub unsafe fn _as_string_set_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<StringSet>> {
    _as_string_set(obj.base.ptr())
}

pub unsafe fn _as_string_set(ptr: usize) -> Ptr<Ptr<StringSet>> {
    let tagged = unchecked_cast::<Tagged<StringSet>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_STRING_SET_RESULT_GUARD.begin() {
        *AS_STRING_SET_RESULT.p().m() = tagged.arrow();
        AS_STRING_SET_RESULT_GUARD.end();
    }
    *AS_STRING_SET_RESULT.p().m() = tagged.arrow();
    AS_STRING_SET_RESULT.p()
}

pub unsafe fn _as_struct_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Struct>> { _as_struct(obj.base.ptr()) }

pub unsafe fn _as_struct(ptr: usize) -> Ptr<Ptr<Struct>> {
    let tagged = unchecked_cast::<Tagged<Struct>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_STRUCT_RESULT_GUARD.begin() {
        *AS_STRUCT_RESULT.p().m() = tagged.arrow();
        AS_STRUCT_RESULT_GUARD.end();
    }
    *AS_STRUCT_RESULT.p().m() = tagged.arrow();
    AS_STRUCT_RESULT.p()
}

pub unsafe fn _as_swiss_name_dictionary_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SwissNameDictionary>> {
    _as_swiss_name_dictionary(obj.base.ptr())
}

pub unsafe fn _as_swiss_name_dictionary(ptr: usize) -> Ptr<Ptr<SwissNameDictionary>> {
    let tagged = unchecked_cast::<Tagged<SwissNameDictionary>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SWISS_NAME_DICTIONARY_RESULT_GUARD.begin() {
        *AS_SWISS_NAME_DICTIONARY_RESULT.p().m() = tagged.arrow();
        AS_SWISS_NAME_DICTIONARY_RESULT_GUARD.end();
    }
    *AS_SWISS_NAME_DICTIONARY_RESULT.p().m() = tagged.arrow();
    AS_SWISS_NAME_DICTIONARY_RESULT.p()
}

pub unsafe fn _as_symbol_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Symbol>> { _as_symbol(obj.base.ptr()) }

pub unsafe fn _as_symbol(ptr: usize) -> Ptr<Ptr<Symbol>> {
    let tagged = unchecked_cast::<Tagged<Symbol>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SYMBOL_RESULT_GUARD.begin() {
        *AS_SYMBOL_RESULT.p().m() = tagged.arrow();
        AS_SYMBOL_RESULT_GUARD.end();
    }
    *AS_SYMBOL_RESULT.p().m() = tagged.arrow();
    AS_SYMBOL_RESULT.p()
}

pub unsafe fn _as_synthetic_module_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<SyntheticModule>> {
    _as_synthetic_module(obj.base.ptr())
}

pub unsafe fn _as_synthetic_module(ptr: usize) -> Ptr<Ptr<SyntheticModule>> {
    let tagged = unchecked_cast::<Tagged<SyntheticModule>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SYNTHETIC_MODULE_RESULT_GUARD.begin() {
        *AS_SYNTHETIC_MODULE_RESULT.p().m() = tagged.arrow();
        AS_SYNTHETIC_MODULE_RESULT_GUARD.end();
    }
    *AS_SYNTHETIC_MODULE_RESULT.p().m() = tagged.arrow();
    AS_SYNTHETIC_MODULE_RESULT.p()
}

pub unsafe fn _as_template_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TemplateInfo>> {
    _as_template_info(obj.base.ptr())
}

pub unsafe fn _as_template_info(ptr: usize) -> Ptr<Ptr<TemplateInfo>> {
    let tagged = unchecked_cast::<Tagged<TemplateInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TEMPLATE_INFO_RESULT_GUARD.begin() {
        *AS_TEMPLATE_INFO_RESULT.p().m() = tagged.arrow();
        AS_TEMPLATE_INFO_RESULT_GUARD.end();
    }
    *AS_TEMPLATE_INFO_RESULT.p().m() = tagged.arrow();
    AS_TEMPLATE_INFO_RESULT.p()
}

pub unsafe fn _as_template_info_with_properties_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<TemplateInfoWithProperties>> {
    _as_template_info_with_properties(obj.base.ptr())
}

pub unsafe fn _as_template_info_with_properties(ptr: usize) -> Ptr<Ptr<TemplateInfoWithProperties>> {
    let tagged =
        unchecked_cast::<Tagged<TemplateInfoWithProperties>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT_GUARD.begin() {
        *AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT.p().m() = tagged.arrow();
        AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT_GUARD.end();
    }
    *AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT.p().m() = tagged.arrow();
    AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT.p()
}

pub unsafe fn _as_template_literal_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TemplateLiteralObject>> {
    _as_template_literal_object(obj.base.ptr())
}

pub unsafe fn _as_template_literal_object(ptr: usize) -> Ptr<Ptr<TemplateLiteralObject>> {
    let tagged = unchecked_cast::<Tagged<TemplateLiteralObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TEMPLATE_LITERAL_OBJECT_RESULT_GUARD.begin() {
        *AS_TEMPLATE_LITERAL_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_TEMPLATE_LITERAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_TEMPLATE_LITERAL_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_TEMPLATE_LITERAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_thin_string_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ThinString>> {
    _as_thin_string(obj.base.ptr())
}

pub unsafe fn _as_thin_string(ptr: usize) -> Ptr<Ptr<ThinString>> {
    let tagged = unchecked_cast::<Tagged<ThinString>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_THIN_STRING_RESULT_GUARD.begin() {
        *AS_THIN_STRING_RESULT.p().m() = tagged.arrow();
        AS_THIN_STRING_RESULT_GUARD.end();
    }
    *AS_THIN_STRING_RESULT.p().m() = tagged.arrow();
    AS_THIN_STRING_RESULT.p()
}

pub unsafe fn _as_transition_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TransitionArray>> {
    _as_transition_array(obj.base.ptr())
}

pub unsafe fn _as_transition_array(ptr: usize) -> Ptr<Ptr<TransitionArray>> {
    let tagged = unchecked_cast::<Tagged<TransitionArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TRANSITION_ARRAY_RESULT_GUARD.begin() {
        *AS_TRANSITION_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_TRANSITION_ARRAY_RESULT_GUARD.end();
    }
    *AS_TRANSITION_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_TRANSITION_ARRAY_RESULT.p()
}

pub unsafe fn _as_turbofan_bitset_type_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TurbofanBitsetType>> {
    _as_turbofan_bitset_type(obj.base.ptr())
}

pub unsafe fn _as_turbofan_bitset_type(ptr: usize) -> Ptr<Ptr<TurbofanBitsetType>> {
    let tagged = unchecked_cast::<Tagged<TurbofanBitsetType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOFAN_BITSET_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_BITSET_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOFAN_BITSET_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_BITSET_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOFAN_BITSET_TYPE_RESULT.p()
}

pub unsafe fn _as_turbofan_heap_constant_type_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<TurbofanHeapConstantType>> {
    _as_turbofan_heap_constant_type(obj.base.ptr())
}

pub unsafe fn _as_turbofan_heap_constant_type(ptr: usize) -> Ptr<Ptr<TurbofanHeapConstantType>> {
    let tagged =
        unchecked_cast::<Tagged<TurbofanHeapConstantType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT.p()
}

pub unsafe fn _as_turbofan_other_number_constant_type_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<TurbofanOtherNumberConstantType>> {
    _as_turbofan_other_number_constant_type(obj.base.ptr())
}

pub unsafe fn _as_turbofan_other_number_constant_type(ptr: usize) -> Ptr<Ptr<TurbofanOtherNumberConstantType>> {
    let tagged = unchecked_cast::<Tagged<TurbofanOtherNumberConstantType>>(get_object_from_raw(Ptr::new(
        ptr as *mut rt::c_void,
    )));
    if AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT.p()
}

pub unsafe fn _as_turbofan_range_type_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TurbofanRangeType>> {
    _as_turbofan_range_type(obj.base.ptr())
}

pub unsafe fn _as_turbofan_range_type(ptr: usize) -> Ptr<Ptr<TurbofanRangeType>> {
    let tagged = unchecked_cast::<Tagged<TurbofanRangeType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOFAN_RANGE_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_RANGE_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOFAN_RANGE_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_RANGE_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOFAN_RANGE_TYPE_RESULT.p()
}

pub unsafe fn _as_turbofan_type_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TurbofanType>> {
    _as_turbofan_type(obj.base.ptr())
}

pub unsafe fn _as_turbofan_type(ptr: usize) -> Ptr<Ptr<TurbofanType>> {
    let tagged = unchecked_cast::<Tagged<TurbofanType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOFAN_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOFAN_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOFAN_TYPE_RESULT.p()
}

pub unsafe fn _as_turbofan_union_type_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TurbofanUnionType>> {
    _as_turbofan_union_type(obj.base.ptr())
}

pub unsafe fn _as_turbofan_union_type(ptr: usize) -> Ptr<Ptr<TurbofanUnionType>> {
    let tagged = unchecked_cast::<Tagged<TurbofanUnionType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOFAN_UNION_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOFAN_UNION_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOFAN_UNION_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOFAN_UNION_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOFAN_UNION_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_float64_range_type_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<TurboshaftFloat64RangeType>> {
    _as_turboshaft_float64_range_type(obj.base.ptr())
}

pub unsafe fn _as_turboshaft_float64_range_type(ptr: usize) -> Ptr<Ptr<TurboshaftFloat64RangeType>> {
    let tagged =
        unchecked_cast::<Tagged<TurboshaftFloat64RangeType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_float64_set_type_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<TurboshaftFloat64SetType>> {
    _as_turboshaft_float64_set_type(obj.base.ptr())
}

pub unsafe fn _as_turboshaft_float64_set_type(ptr: usize) -> Ptr<Ptr<TurboshaftFloat64SetType>> {
    let tagged =
        unchecked_cast::<Tagged<TurboshaftFloat64SetType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_float64_type_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TurboshaftFloat64Type>> {
    _as_turboshaft_float64_type(obj.base.ptr())
}

pub unsafe fn _as_turboshaft_float64_type(ptr: usize) -> Ptr<Ptr<TurboshaftFloat64Type>> {
    let tagged = unchecked_cast::<Tagged<TurboshaftFloat64Type>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOSHAFT_FLOAT64_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_FLOAT64_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOSHAFT_FLOAT64_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_FLOAT64_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOSHAFT_FLOAT64_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_type_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TurboshaftType>> {
    _as_turboshaft_type(obj.base.ptr())
}

pub unsafe fn _as_turboshaft_type(ptr: usize) -> Ptr<Ptr<TurboshaftType>> {
    let tagged = unchecked_cast::<Tagged<TurboshaftType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOSHAFT_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOSHAFT_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOSHAFT_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word32_range_type_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<TurboshaftWord32RangeType>> {
    _as_turboshaft_word32_range_type(obj.base.ptr())
}

pub unsafe fn _as_turboshaft_word32_range_type(ptr: usize) -> Ptr<Ptr<TurboshaftWord32RangeType>> {
    let tagged =
        unchecked_cast::<Tagged<TurboshaftWord32RangeType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word32_set_type_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<TurboshaftWord32SetType>> {
    _as_turboshaft_word32_set_type(obj.base.ptr())
}

pub unsafe fn _as_turboshaft_word32_set_type(ptr: usize) -> Ptr<Ptr<TurboshaftWord32SetType>> {
    let tagged =
        unchecked_cast::<Tagged<TurboshaftWord32SetType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word32_type_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TurboshaftWord32Type>> {
    _as_turboshaft_word32_type(obj.base.ptr())
}

pub unsafe fn _as_turboshaft_word32_type(ptr: usize) -> Ptr<Ptr<TurboshaftWord32Type>> {
    let tagged = unchecked_cast::<Tagged<TurboshaftWord32Type>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOSHAFT_WORD32_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD32_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOSHAFT_WORD32_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD32_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOSHAFT_WORD32_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word64_range_type_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<TurboshaftWord64RangeType>> {
    _as_turboshaft_word64_range_type(obj.base.ptr())
}

pub unsafe fn _as_turboshaft_word64_range_type(ptr: usize) -> Ptr<Ptr<TurboshaftWord64RangeType>> {
    let tagged =
        unchecked_cast::<Tagged<TurboshaftWord64RangeType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word64_set_type_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<TurboshaftWord64SetType>> {
    _as_turboshaft_word64_set_type(obj.base.ptr())
}

pub unsafe fn _as_turboshaft_word64_set_type(ptr: usize) -> Ptr<Ptr<TurboshaftWord64SetType>> {
    let tagged =
        unchecked_cast::<Tagged<TurboshaftWord64SetType>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT.p()
}

pub unsafe fn _as_turboshaft_word64_type_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TurboshaftWord64Type>> {
    _as_turboshaft_word64_type(obj.base.ptr())
}

pub unsafe fn _as_turboshaft_word64_type(ptr: usize) -> Ptr<Ptr<TurboshaftWord64Type>> {
    let tagged = unchecked_cast::<Tagged<TurboshaftWord64Type>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TURBOSHAFT_WORD64_TYPE_RESULT_GUARD.begin() {
        *AS_TURBOSHAFT_WORD64_TYPE_RESULT.p().m() = tagged.arrow();
        AS_TURBOSHAFT_WORD64_TYPE_RESULT_GUARD.end();
    }
    *AS_TURBOSHAFT_WORD64_TYPE_RESULT.p().m() = tagged.arrow();
    AS_TURBOSHAFT_WORD64_TYPE_RESULT.p()
}

pub unsafe fn _as_uninitialized_heap_number_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<UninitializedHeapNumber>> {
    _as_uninitialized_heap_number(obj.base.ptr())
}

pub unsafe fn _as_uninitialized_heap_number(ptr: usize) -> Ptr<Ptr<UninitializedHeapNumber>> {
    let tagged =
        unchecked_cast::<Tagged<UninitializedHeapNumber>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_UNINITIALIZED_HEAP_NUMBER_RESULT_GUARD.begin() {
        *AS_UNINITIALIZED_HEAP_NUMBER_RESULT.p().m() = tagged.arrow();
        AS_UNINITIALIZED_HEAP_NUMBER_RESULT_GUARD.end();
    }
    *AS_UNINITIALIZED_HEAP_NUMBER_RESULT.p().m() = tagged.arrow();
    AS_UNINITIALIZED_HEAP_NUMBER_RESULT.p()
}

pub unsafe fn _as_wasm_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmArray>> {
    _as_wasm_array(obj.base.ptr())
}

pub unsafe fn _as_wasm_array(ptr: usize) -> Ptr<Ptr<WasmArray>> {
    let tagged = unchecked_cast::<Tagged<WasmArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_ARRAY_RESULT_GUARD.begin() {
        *AS_WASM_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_WASM_ARRAY_RESULT_GUARD.end();
    }
    *AS_WASM_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_WASM_ARRAY_RESULT.p()
}

pub unsafe fn _as_wasm_continuation_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmContinuationObject>> {
    _as_wasm_continuation_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_continuation_object(ptr: usize) -> Ptr<Ptr<WasmContinuationObject>> {
    let tagged =
        unchecked_cast::<Tagged<WasmContinuationObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_CONTINUATION_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_CONTINUATION_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_CONTINUATION_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_CONTINUATION_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_CONTINUATION_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_custom_map_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmCustomMap>> {
    _as_wasm_custom_map(obj.base.ptr())
}

pub unsafe fn _as_wasm_custom_map(ptr: usize) -> Ptr<Ptr<WasmCustomMap>> {
    let tagged = unchecked_cast::<Tagged<WasmCustomMap>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_CUSTOM_MAP_RESULT_GUARD.begin() {
        *AS_WASM_CUSTOM_MAP_RESULT.p().m() = tagged.arrow();
        AS_WASM_CUSTOM_MAP_RESULT_GUARD.end();
    }
    *AS_WASM_CUSTOM_MAP_RESULT.p().m() = tagged.arrow();
    AS_WASM_CUSTOM_MAP_RESULT.p()
}

pub unsafe fn _as_wasm_custom_map_wrapper_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmCustomMapWrapper>> {
    _as_wasm_custom_map_wrapper(obj.base.ptr())
}

pub unsafe fn _as_wasm_custom_map_wrapper(ptr: usize) -> Ptr<Ptr<WasmCustomMapWrapper>> {
    let tagged = unchecked_cast::<Tagged<WasmCustomMapWrapper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_CUSTOM_MAP_WRAPPER_RESULT_GUARD.begin() {
        *AS_WASM_CUSTOM_MAP_WRAPPER_RESULT.p().m() = tagged.arrow();
        AS_WASM_CUSTOM_MAP_WRAPPER_RESULT_GUARD.end();
    }
    *AS_WASM_CUSTOM_MAP_WRAPPER_RESULT.p().m() = tagged.arrow();
    AS_WASM_CUSTOM_MAP_WRAPPER_RESULT.p()
}

pub unsafe fn _as_wasm_exception_package_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmExceptionPackage>> {
    _as_wasm_exception_package(obj.base.ptr())
}

pub unsafe fn _as_wasm_exception_package(ptr: usize) -> Ptr<Ptr<WasmExceptionPackage>> {
    let tagged = unchecked_cast::<Tagged<WasmExceptionPackage>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_EXCEPTION_PACKAGE_RESULT_GUARD.begin() {
        *AS_WASM_EXCEPTION_PACKAGE_RESULT.p().m() = tagged.arrow();
        AS_WASM_EXCEPTION_PACKAGE_RESULT_GUARD.end();
    }
    *AS_WASM_EXCEPTION_PACKAGE_RESULT.p().m() = tagged.arrow();
    AS_WASM_EXCEPTION_PACKAGE_RESULT.p()
}

pub unsafe fn _as_wasm_fast_api_call_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmFastApiCallData>> {
    _as_wasm_fast_api_call_data(obj.base.ptr())
}

pub unsafe fn _as_wasm_fast_api_call_data(ptr: usize) -> Ptr<Ptr<WasmFastApiCallData>> {
    let tagged = unchecked_cast::<Tagged<WasmFastApiCallData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_FAST_API_CALL_DATA_RESULT_GUARD.begin() {
        *AS_WASM_FAST_API_CALL_DATA_RESULT.p().m() = tagged.arrow();
        AS_WASM_FAST_API_CALL_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_FAST_API_CALL_DATA_RESULT.p().m() = tagged.arrow();
    AS_WASM_FAST_API_CALL_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_func_ref_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmFuncRef>> {
    _as_wasm_func_ref(obj.base.ptr())
}

pub unsafe fn _as_wasm_func_ref(ptr: usize) -> Ptr<Ptr<WasmFuncRef>> {
    let tagged = unchecked_cast::<Tagged<WasmFuncRef>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_FUNC_REF_RESULT_GUARD.begin() {
        *AS_WASM_FUNC_REF_RESULT.p().m() = tagged.arrow();
        AS_WASM_FUNC_REF_RESULT_GUARD.end();
    }
    *AS_WASM_FUNC_REF_RESULT.p().m() = tagged.arrow();
    AS_WASM_FUNC_REF_RESULT.p()
}

pub unsafe fn _as_wasm_global_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmGlobalObject>> {
    _as_wasm_global_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_global_object(ptr: usize) -> Ptr<Ptr<WasmGlobalObject>> {
    let tagged = unchecked_cast::<Tagged<WasmGlobalObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_GLOBAL_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_GLOBAL_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_GLOBAL_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_GLOBAL_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_GLOBAL_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_instance_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmInstanceObject>> {
    _as_wasm_instance_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_instance_object(ptr: usize) -> Ptr<Ptr<WasmInstanceObject>> {
    let tagged = unchecked_cast::<Tagged<WasmInstanceObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_INSTANCE_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_INSTANCE_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_INSTANCE_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_INSTANCE_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_INSTANCE_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_memory_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmMemoryObject>> {
    _as_wasm_memory_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_memory_object(ptr: usize) -> Ptr<Ptr<WasmMemoryObject>> {
    let tagged = unchecked_cast::<Tagged<WasmMemoryObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_MEMORY_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_MEMORY_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_MEMORY_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_MEMORY_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_MEMORY_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_module_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmModuleObject>> {
    _as_wasm_module_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_module_object(ptr: usize) -> Ptr<Ptr<WasmModuleObject>> {
    let tagged = unchecked_cast::<Tagged<WasmModuleObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_MODULE_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_MODULE_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_MODULE_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_MODULE_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_MODULE_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_null_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmNull>> {
    _as_wasm_null(obj.base.ptr())
}

pub unsafe fn _as_wasm_null(ptr: usize) -> Ptr<Ptr<WasmNull>> {
    let tagged = unchecked_cast::<Tagged<WasmNull>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_NULL_RESULT_GUARD.begin() {
        *AS_WASM_NULL_RESULT.p().m() = tagged.arrow();
        AS_WASM_NULL_RESULT_GUARD.end();
    }
    *AS_WASM_NULL_RESULT.p().m() = tagged.arrow();
    AS_WASM_NULL_RESULT.p()
}

pub unsafe fn _as_wasm_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmObject>> {
    _as_wasm_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_object(ptr: usize) -> Ptr<Ptr<WasmObject>> {
    let tagged = unchecked_cast::<Tagged<WasmObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_resume_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmResumeData>> {
    _as_wasm_resume_data(obj.base.ptr())
}

pub unsafe fn _as_wasm_resume_data(ptr: usize) -> Ptr<Ptr<WasmResumeData>> {
    let tagged = unchecked_cast::<Tagged<WasmResumeData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_RESUME_DATA_RESULT_GUARD.begin() {
        *AS_WASM_RESUME_DATA_RESULT.p().m() = tagged.arrow();
        AS_WASM_RESUME_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_RESUME_DATA_RESULT.p().m() = tagged.arrow();
    AS_WASM_RESUME_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_stack_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmStackObject>> {
    _as_wasm_stack_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_stack_object(ptr: usize) -> Ptr<Ptr<WasmStackObject>> {
    let tagged = unchecked_cast::<Tagged<WasmStackObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_STACK_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_STACK_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_STACK_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_STACK_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_STACK_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_string_view_iter_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmStringViewIter>> {
    _as_wasm_string_view_iter(obj.base.ptr())
}

pub unsafe fn _as_wasm_string_view_iter(ptr: usize) -> Ptr<Ptr<WasmStringViewIter>> {
    let tagged = unchecked_cast::<Tagged<WasmStringViewIter>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_STRING_VIEW_ITER_RESULT_GUARD.begin() {
        *AS_WASM_STRING_VIEW_ITER_RESULT.p().m() = tagged.arrow();
        AS_WASM_STRING_VIEW_ITER_RESULT_GUARD.end();
    }
    *AS_WASM_STRING_VIEW_ITER_RESULT.p().m() = tagged.arrow();
    AS_WASM_STRING_VIEW_ITER_RESULT.p()
}

pub unsafe fn _as_wasm_struct_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmStruct>> {
    _as_wasm_struct(obj.base.ptr())
}

pub unsafe fn _as_wasm_struct(ptr: usize) -> Ptr<Ptr<WasmStruct>> {
    let tagged = unchecked_cast::<Tagged<WasmStruct>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_STRUCT_RESULT_GUARD.begin() {
        *AS_WASM_STRUCT_RESULT.p().m() = tagged.arrow();
        AS_WASM_STRUCT_RESULT_GUARD.end();
    }
    *AS_WASM_STRUCT_RESULT.p().m() = tagged.arrow();
    AS_WASM_STRUCT_RESULT.p()
}

pub unsafe fn _as_wasm_suspending_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmSuspendingObject>> {
    _as_wasm_suspending_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_suspending_object(ptr: usize) -> Ptr<Ptr<WasmSuspendingObject>> {
    let tagged = unchecked_cast::<Tagged<WasmSuspendingObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_SUSPENDING_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_SUSPENDING_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_SUSPENDING_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_SUSPENDING_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_SUSPENDING_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_table_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmTableObject>> {
    _as_wasm_table_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_table_object(ptr: usize) -> Ptr<Ptr<WasmTableObject>> {
    let tagged = unchecked_cast::<Tagged<WasmTableObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_TABLE_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_TABLE_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_TABLE_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_TABLE_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_TABLE_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_tag_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmTagObject>> {
    _as_wasm_tag_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_tag_object(ptr: usize) -> Ptr<Ptr<WasmTagObject>> {
    let tagged = unchecked_cast::<Tagged<WasmTagObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_TAG_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_TAG_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_TAG_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_TAG_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_TAG_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_type_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmTypeInfo>> {
    _as_wasm_type_info(obj.base.ptr())
}

pub unsafe fn _as_wasm_type_info(ptr: usize) -> Ptr<Ptr<WasmTypeInfo>> {
    let tagged = unchecked_cast::<Tagged<WasmTypeInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_TYPE_INFO_RESULT_GUARD.begin() {
        *AS_WASM_TYPE_INFO_RESULT.p().m() = tagged.arrow();
        AS_WASM_TYPE_INFO_RESULT_GUARD.end();
    }
    *AS_WASM_TYPE_INFO_RESULT.p().m() = tagged.arrow();
    AS_WASM_TYPE_INFO_RESULT.p()
}

pub unsafe fn _as_wasm_value_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmValueObject>> {
    _as_wasm_value_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_value_object(ptr: usize) -> Ptr<Ptr<WasmValueObject>> {
    let tagged = unchecked_cast::<Tagged<WasmValueObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_VALUE_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_VALUE_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_VALUE_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_VALUE_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_VALUE_OBJECT_RESULT.p()
}

pub unsafe fn _as_weak_array_list_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WeakArrayList>> {
    _as_weak_array_list(obj.base.ptr())
}

pub unsafe fn _as_weak_array_list(ptr: usize) -> Ptr<Ptr<WeakArrayList>> {
    let tagged = unchecked_cast::<Tagged<WeakArrayList>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WEAK_ARRAY_LIST_RESULT_GUARD.begin() {
        *AS_WEAK_ARRAY_LIST_RESULT.p().m() = tagged.arrow();
        AS_WEAK_ARRAY_LIST_RESULT_GUARD.end();
    }
    *AS_WEAK_ARRAY_LIST_RESULT.p().m() = tagged.arrow();
    AS_WEAK_ARRAY_LIST_RESULT.p()
}

pub unsafe fn _as_weak_cell_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WeakCell>> {
    _as_weak_cell(obj.base.ptr())
}

pub unsafe fn _as_weak_cell(ptr: usize) -> Ptr<Ptr<WeakCell>> {
    let tagged = unchecked_cast::<Tagged<WeakCell>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WEAK_CELL_RESULT_GUARD.begin() {
        *AS_WEAK_CELL_RESULT.p().m() = tagged.arrow();
        AS_WEAK_CELL_RESULT_GUARD.end();
    }
    *AS_WEAK_CELL_RESULT.p().m() = tagged.arrow();
    AS_WEAK_CELL_RESULT.p()
}

pub unsafe fn _as_weak_fixed_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WeakFixedArray>> {
    _as_weak_fixed_array(obj.base.ptr())
}

pub unsafe fn _as_weak_fixed_array(ptr: usize) -> Ptr<Ptr<WeakFixedArray>> {
    let tagged = unchecked_cast::<Tagged<WeakFixedArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WEAK_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_WEAK_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_WEAK_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_WEAK_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_WEAK_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_weak_homomorphic_fixed_array_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<WeakHomomorphicFixedArray>> {
    _as_weak_homomorphic_fixed_array(obj.base.ptr())
}

pub unsafe fn _as_weak_homomorphic_fixed_array(ptr: usize) -> Ptr<Ptr<WeakHomomorphicFixedArray>> {
    let tagged =
        unchecked_cast::<Tagged<WeakHomomorphicFixedArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT.p()
}

pub static AS_SEQ_ONE_BYTE_STRING_RESULT: rt::Global<Ptr<SeqOneByteString>> = rt::Global::zeroed();

pub static AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT: rt::Global<Ptr<ClosureFeedbackCellArray>> = rt::Global::zeroed();

pub static AS_JS_SYNC_DISPOSABLE_STACK_RESULT: rt::Global<Ptr<JSSyncDisposableStack>> = rt::Global::zeroed();

pub static AS_ODDBALL_RESULT: rt::Global<Ptr<Oddball>> = rt::Global::zeroed();

pub static AS_JS_WEAK_MAP_RESULT: rt::Global<Ptr<JSWeakMap>> = rt::Global::zeroed();

pub static AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT: rt::Global<Ptr<JSSegmentDataObjectWithIsWordLike>> =
    rt::Global::zeroed();

pub static AS_TEMPLATE_LITERAL_OBJECT_RESULT: rt::Global<Ptr<TemplateLiteralObject>> = rt::Global::zeroed();

pub static AS_SEQ_TWO_BYTE_STRING_RESULT: rt::Global<Ptr<SeqTwoByteString>> = rt::Global::zeroed();

pub static AS_BOOLEAN_RESULT: rt::Global<Ptr<Boolean>> = rt::Global::zeroed();

pub static AS_JS_EXTERNAL_OBJECT_RESULT: rt::Global<Ptr<JSExternalObject>> = rt::Global::zeroed();

pub static AS_FUNCTION_TEMPLATE_INFO_RESULT: rt::Global<Ptr<FunctionTemplateInfo>> = rt::Global::zeroed();

pub static AS_SLICED_STRING_RESULT: rt::Global<Ptr<SlicedString>> = rt::Global::zeroed();

pub static AS_COMPILATION_CACHE_TABLE_RESULT: rt::Global<Ptr<CompilationCacheTable>> = rt::Global::zeroed();

pub static AS_PREPARSE_DATA_RESULT: rt::Global<Ptr<PreparseData>> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT: rt::Global<Ptr<TurboshaftWord32SetType>> = rt::Global::zeroed();

pub static AS_ARRAY_LIST_RESULT: rt::Global<Ptr<ArrayList>> = rt::Global::zeroed();

pub static AS_CELL_RESULT: rt::Global<Ptr<Cell>> = rt::Global::zeroed();

pub static AS_WASM_TABLE_OBJECT_RESULT: rt::Global<Ptr<WasmTableObject>> = rt::Global::zeroed();

pub static AS_WASM_TAG_OBJECT_RESULT: rt::Global<Ptr<WasmTagObject>> = rt::Global::zeroed();

pub static AS_WEAK_CELL_RESULT: rt::Global<Ptr<WeakCell>> = rt::Global::zeroed();

pub static AS_EXTERNAL_STRING_RESULT: rt::Global<Ptr<ExternalString>> = rt::Global::zeroed();

pub static AS_JS_WRAPPED_FUNCTION_RESULT: rt::Global<Ptr<JSWrappedFunction>> = rt::Global::zeroed();

pub static AS_JS_PRIMITIVE_WRAPPER_RESULT: rt::Global<Ptr<JSPrimitiveWrapper>> = rt::Global::zeroed();

pub static AS_HEAP_NUMBER_RESULT: rt::Global<Ptr<HeapNumber>> = rt::Global::zeroed();

pub static AS_JS_OBJECT_RESULT: rt::Global<Ptr<JSObject>> = rt::Global::zeroed();

pub static AS_JS_LOCALE_RESULT: rt::Global<Ptr<JSLocale>> = rt::Global::zeroed();

pub static AS_JS_PROXY_RESULT: rt::Global<Ptr<JSProxy>> = rt::Global::zeroed();

pub static AS_JS_GENERATOR_OBJECT_RESULT: rt::Global<Ptr<JSGeneratorObject>> = rt::Global::zeroed();

pub static AS_JS_SHADOW_REALM_RESULT: rt::Global<Ptr<JSShadowRealm>> = rt::Global::zeroed();

pub static AS_JS_ARRAY_ITERATOR_RESULT: rt::Global<Ptr<JSArrayIterator>> = rt::Global::zeroed();

pub static AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT: rt::Global<Ptr<JSCustomElementsObject>> = rt::Global::zeroed();

pub static AS_JS_MODULE_NAMESPACE_RESULT: rt::Global<Ptr<JSModuleNamespace>> = rt::Global::zeroed();

pub static AS_EXTERNAL_ONE_BYTE_STRING_RESULT: rt::Global<Ptr<ExternalOneByteString>> = rt::Global::zeroed();

pub static AS_JS_ARRAY_BUFFER_VIEW_RESULT: rt::Global<Ptr<JSArrayBufferView>> = rt::Global::zeroed();

pub static AS_MAP_RESULT: rt::Global<Ptr<Map>> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT: rt::Global<Ptr<JSIteratorZipKeyedHelper>> = rt::Global::zeroed();

pub static AS_STRING_RESULT: rt::Global<Ptr<String>> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_HELPER_RESULT: rt::Global<Ptr<JSIteratorHelper>> = rt::Global::zeroed();

pub static AS_JS_DATE_TIME_FORMAT_RESULT: rt::Global<Ptr<JSDateTimeFormat>> = rt::Global::zeroed();

pub static AS_TURBOFAN_RANGE_TYPE_RESULT: rt::Global<Ptr<TurbofanRangeType>> = rt::Global::zeroed();

pub static AS_JS_SEGMENTER_RESULT: rt::Global<Ptr<JSSegmenter>> = rt::Global::zeroed();

pub static AS_SMALL_ORDERED_HASH_SET_RESULT: rt::Global<Ptr<SmallOrderedHashSet>> = rt::Global::zeroed();

pub static AS_DEPENDENT_CODE_RESULT: rt::Global<Ptr<DependentCode>> = rt::Global::zeroed();

pub static AS_NATIVE_CONTEXT_RESULT: rt::Global<Ptr<NativeContext>> = rt::Global::zeroed();

pub static AS_WASM_STRING_VIEW_ITER_RESULT: rt::Global<Ptr<WasmStringViewIter>> = rt::Global::zeroed();

pub static AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT: rt::Global<
    Ptr<JSFunctionOrBoundFunctionOrWrappedFunction>,
> = rt::Global::zeroed();

pub static AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT: rt::Global<Ptr<SmallOrderedNameDictionary>> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT: rt::Global<Ptr<JSTemporalPlainYearMonth>> = rt::Global::zeroed();

pub static AS_SORT_STATE_RESULT: rt::Global<Ptr<SortState>> = rt::Global::zeroed();

pub static AS_DICTIONARY_TEMPLATE_INFO_RESULT: rt::Global<Ptr<DictionaryTemplateInfo>> = rt::Global::zeroed();

pub static AS_JS_MAP_RESULT: rt::Global<Ptr<JSMap>> = rt::Global::zeroed();

pub static AS_JS_BOUND_FUNCTION_RESULT: rt::Global<Ptr<JSBoundFunction>> = rt::Global::zeroed();

pub static AS_JS_RAW_JSON_RESULT: rt::Global<Ptr<JSRawJson>> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_TAKE_HELPER_RESULT: rt::Global<Ptr<JSIteratorTakeHelper>> = rt::Global::zeroed();

pub static AS_PROPERTY_ARRAY_RESULT: rt::Global<Ptr<PropertyArray>> = rt::Global::zeroed();

pub static AS_JS_SEGMENT_DATA_OBJECT_RESULT: rt::Global<Ptr<JSSegmentDataObject>> = rt::Global::zeroed();

pub static AS_UNINITIALIZED_HEAP_NUMBER_RESULT: rt::Global<Ptr<UninitializedHeapNumber>> = rt::Global::zeroed();

pub static AS_JS_DATE_RESULT: rt::Global<Ptr<JSDate>> = rt::Global::zeroed();

pub static AS_DEOPTIMIZATION_DATA_RESULT: rt::Global<Ptr<DeoptimizationData>> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_INSTANT_RESULT: rt::Global<Ptr<JSTemporalInstant>> = rt::Global::zeroed();

pub static AS_NUMBER_DICTIONARY_RESULT: rt::Global<Ptr<NumberDictionary>> = rt::Global::zeroed();

pub static AS_WASM_CONTINUATION_OBJECT_RESULT: rt::Global<Ptr<WasmContinuationObject>> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_DROP_HELPER_RESULT: rt::Global<Ptr<JSIteratorDropHelper>> = rt::Global::zeroed();

pub static AS_SEQ_STRING_RESULT: rt::Global<Ptr<SeqString>> = rt::Global::zeroed();

pub static AS_CONS_STRING_RESULT: rt::Global<Ptr<ConsString>> = rt::Global::zeroed();

pub static AS_STRUCT_RESULT: rt::Global<Ptr<Struct>> = rt::Global::zeroed();

pub static AS_SOURCE_TEXT_MODULE_INFO_RESULT: rt::Global<Ptr<SourceTextModuleInfo>> = rt::Global::zeroed();

pub static AS_STRING_SET_RESULT: rt::Global<Ptr<StringSet>> = rt::Global::zeroed();

pub static AS_PROMISE_REACTION_JOB_TASK_RESULT: rt::Global<Ptr<PromiseReactionJobTask>> = rt::Global::zeroed();

pub static AS_JS_COLLECTION_ITERATOR_RESULT: rt::Global<Ptr<JSCollectionIterator>> = rt::Global::zeroed();

pub static AS_INTERCEPTOR_INFO_RESULT: rt::Global<Ptr<InterceptorInfo>> = rt::Global::zeroed();

pub static AS_SMALL_ORDERED_HASH_MAP_RESULT: rt::Global<Ptr<SmallOrderedHashMap>> = rt::Global::zeroed();

pub static AS_TURBOFAN_TYPE_RESULT: rt::Global<Ptr<TurbofanType>> = rt::Global::zeroed();

pub static AS_JS_ARGUMENTS_OBJECT_RESULT: rt::Global<Ptr<JSArgumentsObject>> = rt::Global::zeroed();

pub static AS_THIN_STRING_RESULT: rt::Global<Ptr<ThinString>> = rt::Global::zeroed();

pub static AS_NAME_DICTIONARY_RESULT: rt::Global<Ptr<NameDictionary>> = rt::Global::zeroed();

pub static AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT: rt::Global<Ptr<TemplateInfoWithProperties>> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT: rt::Global<Ptr<JSIteratorFlatMapHelper>> = rt::Global::zeroed();

pub static AS_FEEDBACK_VECTOR_RESULT: rt::Global<Ptr<FeedbackVector>> = rt::Global::zeroed();

pub static AS_JS_ASYNC_DISPOSABLE_STACK_RESULT: rt::Global<Ptr<JSAsyncDisposableStack>> = rt::Global::zeroed();

pub static AS_JS_PLURAL_RULES_RESULT: rt::Global<Ptr<JSPluralRules>> = rt::Global::zeroed();

pub static AS_JS_GLOBAL_OBJECT_RESULT: rt::Global<Ptr<JSGlobalObject>> = rt::Global::zeroed();

pub static AS_JS_FUNCTION_RESULT: rt::Global<Ptr<JSFunction>> = rt::Global::zeroed();

pub static AS_JS_MESSAGE_OBJECT_RESULT: rt::Global<Ptr<JSMessageObject>> = rt::Global::zeroed();

pub static AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT: rt::Global<Ptr<SloppyArgumentsElements>> = rt::Global::zeroed();

pub static AS_JS_MAP_ITERATOR_RESULT: rt::Global<Ptr<JSMapIterator>> = rt::Global::zeroed();

pub static AS_DESCRIPTOR_ARRAY_RESULT: rt::Global<Ptr<DescriptorArray>> = rt::Global::zeroed();

pub static AS_JS_PROMISE_RESULT: rt::Global<Ptr<JSPromise>> = rt::Global::zeroed();

pub static AS_SCRIPT_CONTEXT_TABLE_RESULT: rt::Global<Ptr<ScriptContextTable>> = rt::Global::zeroed();

pub static AS_EXTERNAL_TWO_BYTE_STRING_RESULT: rt::Global<Ptr<ExternalTwoByteString>> = rt::Global::zeroed();

pub static AS_JS_RAB_GSAB_DATA_VIEW_RESULT: rt::Global<Ptr<JSRabGsabDataView>> = rt::Global::zeroed();

pub static AS_EMBEDDER_DATA_ARRAY_RESULT: rt::Global<Ptr<EmbedderDataArray>> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_MAP_HELPER_RESULT: rt::Global<Ptr<JSIteratorMapHelper>> = rt::Global::zeroed();

pub static AS_JS_DETACHED_TYPED_ARRAY_RESULT: rt::Global<Ptr<JSDetachedTypedArray>> = rt::Global::zeroed();

pub static AS_ABSTRACT_CODE_RESULT: rt::Global<Ptr<AbstractCode>> = rt::Global::zeroed();

pub static AS_WASM_EXCEPTION_PACKAGE_RESULT: rt::Global<Ptr<WasmExceptionPackage>> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_FLOAT64_TYPE_RESULT: rt::Global<Ptr<TurboshaftFloat64Type>> = rt::Global::zeroed();

pub static AS_WASM_ARRAY_RESULT: rt::Global<Ptr<WasmArray>> = rt::Global::zeroed();

pub static AS_SCOPE_INFO_RESULT: rt::Global<Ptr<ScopeInfo>> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT: rt::Global<Ptr<JSTemporalPlainMonthDay>> = rt::Global::zeroed();

pub static AS_BIGINT_BASE_RESULT: rt::Global<Ptr<BigIntBase>> = rt::Global::zeroed();

pub static AS_TEMPLATE_INFO_RESULT: rt::Global<Ptr<TemplateInfo>> = rt::Global::zeroed();

pub static AS_WASM_MODULE_OBJECT_RESULT: rt::Global<Ptr<WasmModuleObject>> = rt::Global::zeroed();

pub static AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT: rt::Global<Ptr<JSFunctionWithPrototype>> = rt::Global::zeroed();

pub static AS_BIGINT_RESULT: rt::Global<Ptr<BigInt>> = rt::Global::zeroed();

pub static AS_STORE_HANDLER_RESULT: rt::Global<Ptr<StoreHandler>> = rt::Global::zeroed();

pub static AS_JS_REGEXP_RESULT: rt::Global<Ptr<JSRegExp>> = rt::Global::zeroed();

pub static AS_OBJECT_HASH_SET_RESULT: rt::Global<Ptr<ObjectHashSet>> = rt::Global::zeroed();

pub static AS_EPHEMERON_HASH_TABLE_RESULT: rt::Global<Ptr<EphemeronHashTable>> = rt::Global::zeroed();

pub static AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT: rt::Global<Ptr<JSFunctionWithoutPrototype>> = rt::Global::zeroed();

pub static AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT: rt::Global<Ptr<OnHeapBasicBlockProfilerData>> =
    rt::Global::zeroed();

pub static AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT: rt::Global<Ptr<TurboshaftFloat64SetType>> = rt::Global::zeroed();

pub static AS_ORDERED_NAME_DICTIONARY_RESULT: rt::Global<Ptr<OrderedNameDictionary>> = rt::Global::zeroed();

pub static AS_ORDERED_HASH_SET_RESULT: rt::Global<Ptr<OrderedHashSet>> = rt::Global::zeroed();

pub static AS_WASM_CUSTOM_MAP_RESULT: rt::Global<Ptr<WasmCustomMap>> = rt::Global::zeroed();

pub static AS_OBJECT_TWO_HASH_TABLE_RESULT: rt::Global<Ptr<ObjectTwoHashTable>> = rt::Global::zeroed();

pub static AS_FIXED_ARRAY_BASE_RESULT: rt::Global<Ptr<FixedArrayBase>> = rt::Global::zeroed();

pub static AS_CPP_GC_MANAGED_BASE_RESULT: rt::Global<Ptr<CppGCManagedBase>> = rt::Global::zeroed();

pub static AS_JS_WEAK_SET_RESULT: rt::Global<Ptr<JSWeakSet>> = rt::Global::zeroed();

pub static AS_TURBOFAN_UNION_TYPE_RESULT: rt::Global<Ptr<TurbofanUnionType>> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_FILTER_HELPER_RESULT: rt::Global<Ptr<JSIteratorFilterHelper>> = rt::Global::zeroed();

pub static AS_JS_SET_RESULT: rt::Global<Ptr<JSSet>> = rt::Global::zeroed();

pub static AS_NORMALIZED_MAP_CACHE_RESULT: rt::Global<Ptr<NormalizedMapCache>> = rt::Global::zeroed();

pub static AS_WASM_FAST_API_CALL_DATA_RESULT: rt::Global<Ptr<WasmFastApiCallData>> = rt::Global::zeroed();

pub static AS_JS_DISPLAY_NAMES_RESULT: rt::Global<Ptr<JSDisplayNames>> = rt::Global::zeroed();

pub static AS_CONTEXT_CELL_RESULT: rt::Global<Ptr<ContextCell>> = rt::Global::zeroed();

pub static AS_JS_VALID_ITERATOR_WRAPPER_RESULT: rt::Global<Ptr<JSValidIteratorWrapper>> = rt::Global::zeroed();

pub static AS_JS_NUMBER_FORMAT_RESULT: rt::Global<Ptr<JSNumberFormat>> = rt::Global::zeroed();

pub static AS_FREE_SPACE_RESULT: rt::Global<Ptr<FreeSpace>> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT: rt::Global<Ptr<TurboshaftWord32RangeType>> = rt::Global::zeroed();

pub static AS_NAME_RESULT: rt::Global<Ptr<Name>> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_PLAIN_DATE_RESULT: rt::Global<Ptr<JSTemporalPlainDate>> = rt::Global::zeroed();

pub static AS_JS_GLOBAL_PROXY_RESULT: rt::Global<Ptr<JSGlobalProxy>> = rt::Global::zeroed();

pub static AS_JS_LIST_FORMAT_RESULT: rt::Global<Ptr<JSListFormat>> = rt::Global::zeroed();

pub static AS_TURBOFAN_BITSET_TYPE_RESULT: rt::Global<Ptr<TurbofanBitsetType>> = rt::Global::zeroed();

pub static AS_SYMBOL_RESULT: rt::Global<Ptr<Symbol>> = rt::Global::zeroed();

pub static AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT: rt::Global<Ptr<JSDataViewOrRabGsabDataView>> =
    rt::Global::zeroed();

pub static AS_OBJECT_HASH_TABLE_RESULT: rt::Global<Ptr<ObjectHashTable>> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT: rt::Global<Ptr<TurboshaftWord64RangeType>> = rt::Global::zeroed();

pub static AS_FOREIGN_RESULT: rt::Global<Ptr<Foreign>> = rt::Global::zeroed();

pub static AS_TRANSITION_ARRAY_RESULT: rt::Global<Ptr<TransitionArray>> = rt::Global::zeroed();

pub static AS_JS_SEGMENTS_RESULT: rt::Global<Ptr<JSSegments>> = rt::Global::zeroed();

pub static AS_CONTEXT_RESULT: rt::Global<Ptr<Context>> = rt::Global::zeroed();

pub static AS_GC_SAFE_CODE_RESULT: rt::Global<Ptr<GcSafeCode>> = rt::Global::zeroed();

pub static AS_DOUBLE_STRING_CACHE_RESULT: rt::Global<Ptr<DoubleStringCache>> = rt::Global::zeroed();

pub static AS_PRIMITIVE_HEAP_OBJECT_RESULT: rt::Global<Ptr<PrimitiveHeapObject>> = rt::Global::zeroed();

pub static AS_SYNTHETIC_MODULE_RESULT: rt::Global<Ptr<SyntheticModule>> = rt::Global::zeroed();

pub static AS_JS_FINALIZATION_REGISTRY_RESULT: rt::Global<Ptr<JSFinalizationRegistry>> = rt::Global::zeroed();

pub static AS_DATA_HANDLER_RESULT: rt::Global<Ptr<DataHandler>> = rt::Global::zeroed();

pub static AS_WASM_OBJECT_RESULT: rt::Global<Ptr<WasmObject>> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT: rt::Global<Ptr<JSTemporalZonedDateTime>> = rt::Global::zeroed();

pub static AS_LOAD_HANDLER_RESULT: rt::Global<Ptr<LoadHandler>> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_HELPER_SIMPLE_RESULT: rt::Global<Ptr<JSIteratorHelperSimple>> = rt::Global::zeroed();

pub static AS_SWISS_NAME_DICTIONARY_RESULT: rt::Global<Ptr<SwissNameDictionary>> = rt::Global::zeroed();

pub static AS_WASM_TYPE_INFO_RESULT: rt::Global<Ptr<WasmTypeInfo>> = rt::Global::zeroed();

pub static AS_REGEXP_MATCH_INFO_RESULT: rt::Global<Ptr<RegExpMatchInfo>> = rt::Global::zeroed();

pub static AS_SIMPLE_NAME_DICTIONARY_RESULT: rt::Global<Ptr<SimpleNameDictionary>> = rt::Global::zeroed();

pub static AS_PROPERTY_CELL_RESULT: rt::Global<Ptr<PropertyCell>> = rt::Global::zeroed();

pub static AS_SOURCE_TEXT_MODULE_RESULT: rt::Global<Ptr<SourceTextModule>> = rt::Global::zeroed();

pub static AS_FEEDBACK_CELL_RESULT: rt::Global<Ptr<FeedbackCell>> = rt::Global::zeroed();

pub static AS_MODULE_RESULT: rt::Global<Ptr<Module>> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD64_TYPE_RESULT: rt::Global<Ptr<TurboshaftWord64Type>> = rt::Global::zeroed();

pub static AS_JS_RECEIVER_RESULT: rt::Global<Ptr<JSReceiver>> = rt::Global::zeroed();

pub static AS_JS_WEAK_REF_RESULT: rt::Global<Ptr<JSWeakRef>> = rt::Global::zeroed();

pub static AS_JS_ARRAY_BUFFER_RESULT: rt::Global<Ptr<JSArrayBuffer>> = rt::Global::zeroed();

pub static AS_FEEDBACK_METADATA_RESULT: rt::Global<Ptr<FeedbackMetadata>> = rt::Global::zeroed();

pub static AS_JS_DISPOSABLE_STACK_BASE_RESULT: rt::Global<Ptr<JSDisposableStackBase>> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD32_TYPE_RESULT: rt::Global<Ptr<TurboshaftWord32Type>> = rt::Global::zeroed();

pub static AS_ACCESSOR_INFO_RESULT: rt::Global<Ptr<AccessorInfo>> = rt::Global::zeroed();

pub static AS_WASM_VALUE_OBJECT_RESULT: rt::Global<Ptr<WasmValueObject>> = rt::Global::zeroed();

pub static AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT: rt::Global<Ptr<ObjectBoilerplateDescription>> =
    rt::Global::zeroed();

pub static AS_FIXED_ARRAY_RESULT: rt::Global<Ptr<FixedArray>> = rt::Global::zeroed();

pub static AS_ORDERED_HASH_MAP_RESULT: rt::Global<Ptr<OrderedHashMap>> = rt::Global::zeroed();

pub static AS_HOLE_RESULT: rt::Global<Ptr<Hole>> = rt::Global::zeroed();

pub static AS_JS_ASYNC_FUNCTION_OBJECT_RESULT: rt::Global<Ptr<JSAsyncFunctionObject>> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT: rt::Global<Ptr<JSTemporalPlainDateTime>> = rt::Global::zeroed();

pub static AS_WEAK_ARRAY_LIST_RESULT: rt::Global<Ptr<WeakArrayList>> = rt::Global::zeroed();

pub static AS_JS_WEAK_COLLECTION_RESULT: rt::Global<Ptr<JSWeakCollection>> = rt::Global::zeroed();

pub static AS_MEGA_DOM_HANDLER_RESULT: rt::Global<Ptr<MegaDomHandler>> = rt::Global::zeroed();

pub static AS_JS_ARRAY_RESULT: rt::Global<Ptr<JSArray>> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_ZIP_HELPER_RESULT: rt::Global<Ptr<JSIteratorZipHelper>> = rt::Global::zeroed();

pub static AS_WASM_NULL_RESULT: rt::Global<Ptr<WasmNull>> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_DURATION_RESULT: rt::Global<Ptr<JSTemporalDuration>> = rt::Global::zeroed();

pub static AS_ALLOCATION_SITE_RESULT: rt::Global<Ptr<AllocationSite>> = rt::Global::zeroed();

pub static AS_WASM_GLOBAL_OBJECT_RESULT: rt::Global<Ptr<WasmGlobalObject>> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT: rt::Global<Ptr<TurboshaftFloat64RangeType>> = rt::Global::zeroed();

pub static AS_COVERAGE_INFO_RESULT: rt::Global<Ptr<CoverageInfo>> = rt::Global::zeroed();

pub static AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT: rt::Global<Ptr<TurbofanHeapConstantType>> = rt::Global::zeroed();

pub static AS_JS_ASYNC_GENERATOR_OBJECT_RESULT: rt::Global<Ptr<JSAsyncGeneratorObject>> = rt::Global::zeroed();

pub static AS_JS_TEMPORAL_PLAIN_TIME_RESULT: rt::Global<Ptr<JSTemporalPlainTime>> = rt::Global::zeroed();

pub static AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT: rt::Global<Ptr<CppHeapExternalObject>> = rt::Global::zeroed();

pub static AS_WASM_MEMORY_OBJECT_RESULT: rt::Global<Ptr<WasmMemoryObject>> = rt::Global::zeroed();

pub static AS_WASM_CUSTOM_MAP_WRAPPER_RESULT: rt::Global<Ptr<WasmCustomMapWrapper>> = rt::Global::zeroed();

pub static AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT: rt::Global<Ptr<JSAsyncFromSyncIterator>> = rt::Global::zeroed();

pub static AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT: rt::Global<Ptr<TurbofanOtherNumberConstantType>> =
    rt::Global::zeroed();

pub static AS_REGISTERED_SYMBOL_TABLE_RESULT: rt::Global<Ptr<RegisteredSymbolTable>> = rt::Global::zeroed();

pub static AS_JS_SEGMENT_ITERATOR_RESULT: rt::Global<Ptr<JSSegmentIterator>> = rt::Global::zeroed();

pub static AS_WASM_FUNC_REF_RESULT: rt::Global<Ptr<WasmFuncRef>> = rt::Global::zeroed();

pub static AS_JS_DATA_VIEW_RESULT: rt::Global<Ptr<JSDataView>> = rt::Global::zeroed();

pub static AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT: rt::Global<Ptr<JSObjectWithEmbedderSlots>> = rt::Global::zeroed();

pub static AS_JS_REGEXP_STRING_ITERATOR_RESULT: rt::Global<Ptr<JSRegExpStringIterator>> = rt::Global::zeroed();

pub static AS_WASM_INSTANCE_OBJECT_RESULT: rt::Global<Ptr<WasmInstanceObject>> = rt::Global::zeroed();

pub static AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT: rt::Global<Ptr<JSDeferredModuleNamespace>> = rt::Global::zeroed();

pub static AS_HASH_SEED_WRAPPER_RESULT: rt::Global<Ptr<HashSeedWrapper>> = rt::Global::zeroed();

pub static AS_WASM_STRUCT_RESULT: rt::Global<Ptr<WasmStruct>> = rt::Global::zeroed();

pub static AS_JS_COLLATOR_RESULT: rt::Global<Ptr<JSCollator>> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_TYPE_RESULT: rt::Global<Ptr<TurboshaftType>> = rt::Global::zeroed();

pub static AS_JS_RELATIVE_TIME_FORMAT_RESULT: rt::Global<Ptr<JSRelativeTimeFormat>> = rt::Global::zeroed();

pub static AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT: rt::Global<Ptr<JSAPIObjectWithEmbedderSlots>> =
    rt::Global::zeroed();

pub static AS_SHARED_FUNCTION_INFO_RESULT: rt::Global<Ptr<SharedFunctionInfo>> = rt::Global::zeroed();

pub static AS_JS_COLLECTION_RESULT: rt::Global<Ptr<JSCollection>> = rt::Global::zeroed();

pub static AS_JS_STRING_ITERATOR_RESULT: rt::Global<Ptr<JSStringIterator>> = rt::Global::zeroed();

pub static AS_JS_SPECIAL_OBJECT_RESULT: rt::Global<Ptr<JSSpecialObject>> = rt::Global::zeroed();

pub static AS_INTERNALIZED_STRING_RESULT: rt::Global<Ptr<InternalizedString>> = rt::Global::zeroed();

pub static AS_MICROTASK_RESULT: rt::Global<Ptr<Microtask>> = rt::Global::zeroed();

pub static AS_NAME_TO_INDEX_HASH_TABLE_RESULT: rt::Global<Ptr<NameToIndexHashTable>> = rt::Global::zeroed();

pub static AS_WEAK_FIXED_ARRAY_RESULT: rt::Global<Ptr<WeakFixedArray>> = rt::Global::zeroed();

pub static AS_JSV8_BREAK_ITERATOR_RESULT: rt::Global<Ptr<JSV8BreakIterator>> = rt::Global::zeroed();

pub static AS_BYTE_ARRAY_RESULT: rt::Global<Ptr<ByteArray>> = rt::Global::zeroed();

pub static AS_FIXED_DOUBLE_ARRAY_RESULT: rt::Global<Ptr<FixedDoubleArray>> = rt::Global::zeroed();

pub static AS_FIXED_ARRAY_EXACT_RESULT: rt::Global<Ptr<FixedArrayExact>> = rt::Global::zeroed();

pub static AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT: rt::Global<Ptr<TurboshaftWord64SetType>> = rt::Global::zeroed();

pub static AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT: rt::Global<Ptr<WeakHomomorphicFixedArray>> = rt::Global::zeroed();

pub static AS_JS_TYPED_ARRAY_RESULT: rt::Global<Ptr<JSTypedArray>> = rt::Global::zeroed();

pub static AS_JS_SET_ITERATOR_RESULT: rt::Global<Ptr<JSSetIterator>> = rt::Global::zeroed();

pub static AS_SIMPLE_NUMBER_DICTIONARY_RESULT: rt::Global<Ptr<SimpleNumberDictionary>> = rt::Global::zeroed();

pub static AS_JS_ITERATOR_CONCAT_HELPER_RESULT: rt::Global<Ptr<JSIteratorConcatHelper>> = rt::Global::zeroed();

pub static AS_WASM_RESUME_DATA_RESULT: rt::Global<Ptr<WasmResumeData>> = rt::Global::zeroed();

pub static AS_WASM_STACK_OBJECT_RESULT: rt::Global<Ptr<WasmStackObject>> = rt::Global::zeroed();

pub static AS_OBJECT_TEMPLATE_INFO_RESULT: rt::Global<Ptr<ObjectTemplateInfo>> = rt::Global::zeroed();

pub static AS_WASM_SUSPENDING_OBJECT_RESULT: rt::Global<Ptr<WasmSuspendingObject>> = rt::Global::zeroed();

pub static AS_GLOBAL_DICTIONARY_RESULT: rt::Global<Ptr<GlobalDictionary>> = rt::Global::zeroed();

pub static AS_JS_DURATION_FORMAT_RESULT: rt::Global<Ptr<JSDurationFormat>> = rt::Global::zeroed();

pub static AS_JS_RAB_GSAB_DATA_VIEW_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_RAW_JSON_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FEEDBACK_METADATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_MEGA_DOM_HANDLER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_HASH_SEED_WRAPPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JSV8_BREAK_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_HEAP_CONSTANT_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_CUSTOM_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SEGMENTS_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ALLOCATION_SITE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FEEDBACK_VECTOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SEGMENT_DATA_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ABSTRACT_CODE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_COLLATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRANSITION_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_RELATIVE_TIME_FORMAT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_REGEXP_STRING_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_PLAIN_DATE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SORT_STATE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SPECIAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_STORE_HANDLER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_GLOBAL_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SMALL_ORDERED_NAME_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_LOCALE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_STRUCT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ASYNC_GENERATOR_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_STRING_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_BOUND_FUNCTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DATA_HANDLER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_CUSTOM_MAP_WRAPPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_FLOAT64_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SEQ_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_MEMORY_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_RECEIVER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SET_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_COMPILATION_CACHE_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SYNTHETIC_MODULE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DETACHED_TYPED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NAME_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_STRING_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD32_SET_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WEAK_CELL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_ZIP_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NAME_TO_INDEX_HASH_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_TYPE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SHARED_FUNCTION_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CPP_HEAP_EXTERNAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_FUNC_REF_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNINITIALIZED_HEAP_NUMBER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_SUSPENDING_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TEMPLATE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_INSTANT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ORDERED_NAME_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ORDERED_HASH_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SCRIPT_CONTEXT_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WEAK_HOMOMORPHIC_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PRIMITIVE_HEAP_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_MAP_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NAME_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FIXED_DOUBLE_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EXTERNAL_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DURATION_FORMAT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_EXCEPTION_PACKAGE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_MODULE_NAMESPACE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FUNCTION_TEMPLATE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FIXED_ARRAY_EXACT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_CONCAT_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ORDERED_HASH_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD32_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PROPERTY_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SMALL_ORDERED_HASH_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_BOOLEAN_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_OBJECT_TWO_HASH_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WEAK_ARRAY_LIST_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ASYNC_FROM_SYNC_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_FLOAT64_SET_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD32_RANGE_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD64_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_FLOAT64_RANGE_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_GENERATOR_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_WEAK_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_PLURAL_RULES_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TEMPLATE_INFO_WITH_PROPERTIES_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SHADOW_REALM_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DEFERRED_MODULE_NAMESPACE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_OBJECT_HASH_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_FINALIZATION_REGISTRY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DATA_VIEW_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ARRAY_BUFFER_VIEW_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DICTIONARY_TEMPLATE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CONTEXT_CELL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_GLOBAL_PROXY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_NULL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_STACK_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WEAK_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ACCESSOR_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_PRIMITIVE_WRAPPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_FILTER_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TYPED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_EXTERNAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_BIGINT_BASE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CLOSURE_FEEDBACK_CELL_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_LOAD_HANDLER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SEGMENT_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_FUNCTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_NUMBER_FORMAT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FIXED_ARRAY_BASE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SOURCE_TEXT_MODULE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SIMPLE_NUMBER_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SEGMENT_DATA_OBJECT_WITH_IS_WORD_LIKE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_REGISTERED_SYMBOL_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_MAP_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FEEDBACK_CELL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_MODULE_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_INSTANCE_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_OBJECT_WITH_EMBEDDER_SLOTS_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SIMPLE_NAME_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DESCRIPTOR_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_LIST_FORMAT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_DURATION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DOUBLE_STRING_CACHE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EXTERNAL_ONE_BYTE_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CPP_GC_MANAGED_BASE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_STRING_VIEW_ITER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_REGEXP_MATCH_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CONS_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DATE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_PLAIN_MONTH_DAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_VALUE_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_REGEXP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_HOLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_FUNCTION_WITH_PROTOTYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PROPERTY_CELL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NUMBER_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SCOPE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_PLAIN_YEAR_MONTH_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ARRAY_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_BIGINT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_OBJECT_HASH_SET_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ODDBALL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_WEAK_COLLECTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_TAG_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EXTERNAL_TWO_BYTE_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_OBJECT_TEMPLATE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_RANGE_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_DROP_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_TAKE_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SOURCE_TEXT_MODULE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SLOPPY_ARGUMENTS_ELEMENTS_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DISPOSABLE_STACK_BASE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ARGUMENTS_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ASYNC_FUNCTION_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SEGMENTER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DEPENDENT_CODE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_GLOBAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_COLLECTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_ZONED_DATE_TIME_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_ZIP_KEYED_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_FLAT_MAP_HELPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_TABLE_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_HEAP_NUMBER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DISPLAY_NAMES_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_RESUME_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ON_HEAP_BASIC_BLOCK_PROFILER_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_THIN_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NATIVE_CONTEXT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SWISS_NAME_DICTIONARY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ARRAY_BUFFER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_WRAPPED_FUNCTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_MODULE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_PROMISE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ITERATOR_HELPER_SIMPLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_GLOBAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD64_RANGE_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_MICROTASK_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_INTERCEPTOR_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_PROXY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_STRUCT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_UNION_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PROMISE_REACTION_JOB_TASK_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_PLAIN_TIME_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DEOPTIMIZATION_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SEQ_TWO_BYTE_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_FAST_API_CALL_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_MESSAGE_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FOREIGN_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SYMBOL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_BYTE_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_COVERAGE_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SEQ_ONE_BYTE_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_ASYNC_DISPOSABLE_STACK_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_SYNC_DISPOSABLE_STACK_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_VALID_ITERATOR_WRAPPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_COLLECTION_ITERATOR_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_GC_SAFE_CODE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CELL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_OBJECT_BOILERPLATE_DESCRIPTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FREE_SPACE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CONTEXT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EPHEMERON_HASH_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_WORD64_SET_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_CUSTOM_ELEMENTS_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PREPARSE_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_TEMPORAL_PLAIN_DATE_TIME_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_DATE_TIME_FORMAT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_WEAK_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOFAN_BITSET_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_INTERNALIZED_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TEMPLATE_LITERAL_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NORMALIZED_MAP_CACHE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SMALL_ORDERED_HASH_MAP_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SLICED_STRING_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_WEAK_REF_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_CONTINUATION_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ARRAY_LIST_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_JS_FUNCTION_WITHOUT_PROTOTYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TURBOSHAFT_TYPE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EMBEDDER_DATA_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn _as_atom_regexp_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<AtomRegExpData>> {
    _as_atom_regexp_data(obj.base.ptr())
}

pub unsafe fn _as_atom_regexp_data(ptr: usize) -> Ptr<Ptr<AtomRegExpData>> {
    let tagged = unchecked_cast::<Tagged<AtomRegExpData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_ATOM_REGEXP_DATA_RESULT_GUARD.begin() {
        *AS_ATOM_REGEXP_DATA_RESULT.p().m() = tagged.arrow();
        AS_ATOM_REGEXP_DATA_RESULT_GUARD.end();
    }
    *AS_ATOM_REGEXP_DATA_RESULT.p().m() = tagged.arrow();
    AS_ATOM_REGEXP_DATA_RESULT.p()
}

pub unsafe fn _as_bytecode_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<BytecodeArray>> {
    _as_bytecode_array(obj.base.ptr())
}

pub unsafe fn _as_bytecode_array(ptr: usize) -> Ptr<Ptr<BytecodeArray>> {
    let tagged = unchecked_cast::<Tagged<BytecodeArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_BYTECODE_ARRAY_RESULT_GUARD.begin() {
        *AS_BYTECODE_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_BYTECODE_ARRAY_RESULT_GUARD.end();
    }
    *AS_BYTECODE_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_BYTECODE_ARRAY_RESULT.p()
}

pub unsafe fn _as_code_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Code>> { _as_code(obj.base.ptr()) }

pub unsafe fn _as_code(ptr: usize) -> Ptr<Ptr<Code>> {
    let tagged = unchecked_cast::<Tagged<Code>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_CODE_RESULT_GUARD.begin() {
        *AS_CODE_RESULT.p().m() = tagged.arrow();
        AS_CODE_RESULT_GUARD.end();
    }
    *AS_CODE_RESULT.p().m() = tagged.arrow();
    AS_CODE_RESULT.p()
}

pub unsafe fn _as_debug_info_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<DebugInfo>> {
    _as_debug_info(obj.base.ptr())
}

pub unsafe fn _as_debug_info(ptr: usize) -> Ptr<Ptr<DebugInfo>> {
    let tagged = unchecked_cast::<Tagged<DebugInfo>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_DEBUG_INFO_RESULT_GUARD.begin() {
        *AS_DEBUG_INFO_RESULT.p().m() = tagged.arrow();
        AS_DEBUG_INFO_RESULT_GUARD.end();
    }
    *AS_DEBUG_INFO_RESULT.p().m() = tagged.arrow();
    AS_DEBUG_INFO_RESULT.p()
}

pub unsafe fn _as_exposed_trusted_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ExposedTrustedObject>> {
    _as_exposed_trusted_object(obj.base.ptr())
}

pub unsafe fn _as_exposed_trusted_object(ptr: usize) -> Ptr<Ptr<ExposedTrustedObject>> {
    let tagged = unchecked_cast::<Tagged<ExposedTrustedObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_EXPOSED_TRUSTED_OBJECT_RESULT_GUARD.begin() {
        *AS_EXPOSED_TRUSTED_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_EXPOSED_TRUSTED_OBJECT_RESULT_GUARD.end();
    }
    *AS_EXPOSED_TRUSTED_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_EXPOSED_TRUSTED_OBJECT_RESULT.p()
}

pub unsafe fn _as_instruction_stream_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<InstructionStream>> {
    _as_instruction_stream(obj.base.ptr())
}

pub unsafe fn _as_instruction_stream(ptr: usize) -> Ptr<Ptr<InstructionStream>> {
    let tagged = unchecked_cast::<Tagged<InstructionStream>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_INSTRUCTION_STREAM_RESULT_GUARD.begin() {
        *AS_INSTRUCTION_STREAM_RESULT.p().m() = tagged.arrow();
        AS_INSTRUCTION_STREAM_RESULT_GUARD.end();
    }
    *AS_INSTRUCTION_STREAM_RESULT.p().m() = tagged.arrow();
    AS_INSTRUCTION_STREAM_RESULT.p()
}

pub unsafe fn _as_interpreter_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<InterpreterData>> {
    _as_interpreter_data(obj.base.ptr())
}

pub unsafe fn _as_interpreter_data(ptr: usize) -> Ptr<Ptr<InterpreterData>> {
    let tagged = unchecked_cast::<Tagged<InterpreterData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_INTERPRETER_DATA_RESULT_GUARD.begin() {
        *AS_INTERPRETER_DATA_RESULT.p().m() = tagged.arrow();
        AS_INTERPRETER_DATA_RESULT_GUARD.end();
    }
    *AS_INTERPRETER_DATA_RESULT.p().m() = tagged.arrow();
    AS_INTERPRETER_DATA_RESULT.p()
}

pub unsafe fn _as_ir_regexp_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<IrRegExpData>> {
    _as_ir_regexp_data(obj.base.ptr())
}

pub unsafe fn _as_ir_regexp_data(ptr: usize) -> Ptr<Ptr<IrRegExpData>> {
    let tagged = unchecked_cast::<Tagged<IrRegExpData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_IR_REGEXP_DATA_RESULT_GUARD.begin() {
        *AS_IR_REGEXP_DATA_RESULT.p().m() = tagged.arrow();
        AS_IR_REGEXP_DATA_RESULT_GUARD.end();
    }
    *AS_IR_REGEXP_DATA_RESULT.p().m() = tagged.arrow();
    AS_IR_REGEXP_DATA_RESULT.p()
}

pub unsafe fn _as_protected_fixed_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<ProtectedFixedArray>> {
    _as_protected_fixed_array(obj.base.ptr())
}

pub unsafe fn _as_protected_fixed_array(ptr: usize) -> Ptr<Ptr<ProtectedFixedArray>> {
    let tagged = unchecked_cast::<Tagged<ProtectedFixedArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_PROTECTED_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_PROTECTED_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_PROTECTED_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_PROTECTED_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_PROTECTED_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_protected_weak_fixed_array_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<ProtectedWeakFixedArray>> {
    _as_protected_weak_fixed_array(obj.base.ptr())
}

pub unsafe fn _as_protected_weak_fixed_array(ptr: usize) -> Ptr<Ptr<ProtectedWeakFixedArray>> {
    let tagged =
        unchecked_cast::<Tagged<ProtectedWeakFixedArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_regexp_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<RegExpData>> {
    _as_regexp_data(obj.base.ptr())
}

pub unsafe fn _as_regexp_data(ptr: usize) -> Ptr<Ptr<RegExpData>> {
    let tagged = unchecked_cast::<Tagged<RegExpData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_REGEXP_DATA_RESULT_GUARD.begin() {
        *AS_REGEXP_DATA_RESULT.p().m() = tagged.arrow();
        AS_REGEXP_DATA_RESULT_GUARD.end();
    }
    *AS_REGEXP_DATA_RESULT.p().m() = tagged.arrow();
    AS_REGEXP_DATA_RESULT.p()
}

pub unsafe fn _as_shared_function_info_wrapper_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<SharedFunctionInfoWrapper>> {
    _as_shared_function_info_wrapper(obj.base.ptr())
}

pub unsafe fn _as_shared_function_info_wrapper(ptr: usize) -> Ptr<Ptr<SharedFunctionInfoWrapper>> {
    let tagged =
        unchecked_cast::<Tagged<SharedFunctionInfoWrapper>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT_GUARD.begin() {
        *AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT.p().m() = tagged.arrow();
        AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT_GUARD.end();
    }
    *AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT.p().m() = tagged.arrow();
    AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT.p()
}

pub unsafe fn _as_trusted_byte_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TrustedByteArray>> {
    _as_trusted_byte_array(obj.base.ptr())
}

pub unsafe fn _as_trusted_byte_array(ptr: usize) -> Ptr<Ptr<TrustedByteArray>> {
    let tagged = unchecked_cast::<Tagged<TrustedByteArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TRUSTED_BYTE_ARRAY_RESULT_GUARD.begin() {
        *AS_TRUSTED_BYTE_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_TRUSTED_BYTE_ARRAY_RESULT_GUARD.end();
    }
    *AS_TRUSTED_BYTE_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_TRUSTED_BYTE_ARRAY_RESULT.p()
}

pub unsafe fn _as_trusted_fixed_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TrustedFixedArray>> {
    _as_trusted_fixed_array(obj.base.ptr())
}

pub unsafe fn _as_trusted_fixed_array(ptr: usize) -> Ptr<Ptr<TrustedFixedArray>> {
    let tagged = unchecked_cast::<Tagged<TrustedFixedArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TRUSTED_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_TRUSTED_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_TRUSTED_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_TRUSTED_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_TRUSTED_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_trusted_fixed_array_base_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TrustedFixedArrayBase>> {
    _as_trusted_fixed_array_base(obj.base.ptr())
}

pub unsafe fn _as_trusted_fixed_array_base(ptr: usize) -> Ptr<Ptr<TrustedFixedArrayBase>> {
    let tagged = unchecked_cast::<Tagged<TrustedFixedArrayBase>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TRUSTED_FIXED_ARRAY_BASE_RESULT_GUARD.begin() {
        *AS_TRUSTED_FIXED_ARRAY_BASE_RESULT.p().m() = tagged.arrow();
        AS_TRUSTED_FIXED_ARRAY_BASE_RESULT_GUARD.end();
    }
    *AS_TRUSTED_FIXED_ARRAY_BASE_RESULT.p().m() = tagged.arrow();
    AS_TRUSTED_FIXED_ARRAY_BASE_RESULT.p()
}

pub unsafe fn _as_trusted_foreign_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TrustedForeign>> {
    _as_trusted_foreign(obj.base.ptr())
}

pub unsafe fn _as_trusted_foreign(ptr: usize) -> Ptr<Ptr<TrustedForeign>> {
    let tagged = unchecked_cast::<Tagged<TrustedForeign>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TRUSTED_FOREIGN_RESULT_GUARD.begin() {
        *AS_TRUSTED_FOREIGN_RESULT.p().m() = tagged.arrow();
        AS_TRUSTED_FOREIGN_RESULT_GUARD.end();
    }
    *AS_TRUSTED_FOREIGN_RESULT.p().m() = tagged.arrow();
    AS_TRUSTED_FOREIGN_RESULT.p()
}

pub unsafe fn _as_trusted_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TrustedObject>> {
    _as_trusted_object(obj.base.ptr())
}

pub unsafe fn _as_trusted_object(ptr: usize) -> Ptr<Ptr<TrustedObject>> {
    let tagged = unchecked_cast::<Tagged<TrustedObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TRUSTED_OBJECT_RESULT_GUARD.begin() {
        *AS_TRUSTED_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_TRUSTED_OBJECT_RESULT_GUARD.end();
    }
    *AS_TRUSTED_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_TRUSTED_OBJECT_RESULT.p()
}

pub unsafe fn _as_trusted_weak_fixed_array_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<TrustedWeakFixedArray>> {
    _as_trusted_weak_fixed_array(obj.base.ptr())
}

pub unsafe fn _as_trusted_weak_fixed_array(ptr: usize) -> Ptr<Ptr<TrustedWeakFixedArray>> {
    let tagged = unchecked_cast::<Tagged<TrustedWeakFixedArray>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT_GUARD.begin() {
        *AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
        AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT_GUARD.end();
    }
    *AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT.p().m() = tagged.arrow();
    AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT.p()
}

pub unsafe fn _as_uncompiled_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<UncompiledData>> {
    _as_uncompiled_data(obj.base.ptr())
}

pub unsafe fn _as_uncompiled_data(ptr: usize) -> Ptr<Ptr<UncompiledData>> {
    let tagged = unchecked_cast::<Tagged<UncompiledData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_UNCOMPILED_DATA_RESULT_GUARD.begin() {
        *AS_UNCOMPILED_DATA_RESULT.p().m() = tagged.arrow();
        AS_UNCOMPILED_DATA_RESULT_GUARD.end();
    }
    *AS_UNCOMPILED_DATA_RESULT.p().m() = tagged.arrow();
    AS_UNCOMPILED_DATA_RESULT.p()
}

pub unsafe fn _as_uncompiled_data_with_preparse_data_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<UncompiledDataWithPreparseData>> {
    _as_uncompiled_data_with_preparse_data(obj.base.ptr())
}

pub unsafe fn _as_uncompiled_data_with_preparse_data(ptr: usize) -> Ptr<Ptr<UncompiledDataWithPreparseData>> {
    let tagged =
        unchecked_cast::<Tagged<UncompiledDataWithPreparseData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT_GUARD.begin() {
        *AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT.p().m() = tagged.arrow();
        AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT_GUARD.end();
    }
    *AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT.p().m() = tagged.arrow();
    AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT.p()
}

pub unsafe fn _as_uncompiled_data_with_preparse_data_and_job_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<UncompiledDataWithPreparseDataAndJob>> {
    _as_uncompiled_data_with_preparse_data_and_job(obj.base.ptr())
}

pub unsafe fn _as_uncompiled_data_with_preparse_data_and_job(
    ptr: usize,
) -> Ptr<Ptr<UncompiledDataWithPreparseDataAndJob>> {
    let tagged = unchecked_cast::<Tagged<UncompiledDataWithPreparseDataAndJob>>(get_object_from_raw(Ptr::new(
        ptr as *mut rt::c_void,
    )));
    if AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT_GUARD.begin() {
        *AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT.p().m() = tagged.arrow();
        AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT_GUARD.end();
    }
    *AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT.p().m() = tagged.arrow();
    AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT.p()
}

pub unsafe fn _as_uncompiled_data_without_preparse_data_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<UncompiledDataWithoutPreparseData>> {
    _as_uncompiled_data_without_preparse_data(obj.base.ptr())
}

pub unsafe fn _as_uncompiled_data_without_preparse_data(ptr: usize) -> Ptr<Ptr<UncompiledDataWithoutPreparseData>> {
    let tagged = unchecked_cast::<Tagged<UncompiledDataWithoutPreparseData>>(get_object_from_raw(Ptr::new(
        ptr as *mut rt::c_void,
    )));
    if AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT_GUARD.begin() {
        *AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT.p().m() = tagged.arrow();
        AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT_GUARD.end();
    }
    *AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT.p().m() = tagged.arrow();
    AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT.p()
}

pub unsafe fn _as_uncompiled_data_without_preparse_data_with_job_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<UncompiledDataWithoutPreparseDataWithJob>> {
    _as_uncompiled_data_without_preparse_data_with_job(obj.base.ptr())
}

pub unsafe fn _as_uncompiled_data_without_preparse_data_with_job(
    ptr: usize,
) -> Ptr<Ptr<UncompiledDataWithoutPreparseDataWithJob>> {
    let tagged = unchecked_cast::<Tagged<UncompiledDataWithoutPreparseDataWithJob>>(get_object_from_raw(Ptr::new(
        ptr as *mut rt::c_void,
    )));
    if AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT_GUARD.begin() {
        *AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT.p().m() = tagged.arrow();
        AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT_GUARD.end();
    }
    *AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT.p().m() = tagged.arrow();
    AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT.p()
}

pub unsafe fn _as_wasm_capi_function_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmCapiFunctionData>> {
    _as_wasm_capi_function_data(obj.base.ptr())
}

pub unsafe fn _as_wasm_capi_function_data(ptr: usize) -> Ptr<Ptr<WasmCapiFunctionData>> {
    let tagged = unchecked_cast::<Tagged<WasmCapiFunctionData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_CAPI_FUNCTION_DATA_RESULT_GUARD.begin() {
        *AS_WASM_CAPI_FUNCTION_DATA_RESULT.p().m() = tagged.arrow();
        AS_WASM_CAPI_FUNCTION_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_CAPI_FUNCTION_DATA_RESULT.p().m() = tagged.arrow();
    AS_WASM_CAPI_FUNCTION_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_dispatch_table_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmDispatchTable>> {
    _as_wasm_dispatch_table(obj.base.ptr())
}

pub unsafe fn _as_wasm_dispatch_table(ptr: usize) -> Ptr<Ptr<WasmDispatchTable>> {
    let tagged = unchecked_cast::<Tagged<WasmDispatchTable>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_DISPATCH_TABLE_RESULT_GUARD.begin() {
        *AS_WASM_DISPATCH_TABLE_RESULT.p().m() = tagged.arrow();
        AS_WASM_DISPATCH_TABLE_RESULT_GUARD.end();
    }
    *AS_WASM_DISPATCH_TABLE_RESULT.p().m() = tagged.arrow();
    AS_WASM_DISPATCH_TABLE_RESULT.p()
}

pub unsafe fn _as_wasm_dispatch_table_for_imports_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<WasmDispatchTableForImports>> {
    _as_wasm_dispatch_table_for_imports(obj.base.ptr())
}

pub unsafe fn _as_wasm_dispatch_table_for_imports(ptr: usize) -> Ptr<Ptr<WasmDispatchTableForImports>> {
    let tagged =
        unchecked_cast::<Tagged<WasmDispatchTableForImports>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT_GUARD.begin() {
        *AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT.p().m() = tagged.arrow();
        AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT_GUARD.end();
    }
    *AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT.p().m() = tagged.arrow();
    AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT.p()
}

pub unsafe fn _as_wasm_exported_function_data_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<WasmExportedFunctionData>> {
    _as_wasm_exported_function_data(obj.base.ptr())
}

pub unsafe fn _as_wasm_exported_function_data(ptr: usize) -> Ptr<Ptr<WasmExportedFunctionData>> {
    let tagged =
        unchecked_cast::<Tagged<WasmExportedFunctionData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_EXPORTED_FUNCTION_DATA_RESULT_GUARD.begin() {
        *AS_WASM_EXPORTED_FUNCTION_DATA_RESULT.p().m() = tagged.arrow();
        AS_WASM_EXPORTED_FUNCTION_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_EXPORTED_FUNCTION_DATA_RESULT.p().m() = tagged.arrow();
    AS_WASM_EXPORTED_FUNCTION_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_function_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmFunctionData>> {
    _as_wasm_function_data(obj.base.ptr())
}

pub unsafe fn _as_wasm_function_data(ptr: usize) -> Ptr<Ptr<WasmFunctionData>> {
    let tagged = unchecked_cast::<Tagged<WasmFunctionData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_FUNCTION_DATA_RESULT_GUARD.begin() {
        *AS_WASM_FUNCTION_DATA_RESULT.p().m() = tagged.arrow();
        AS_WASM_FUNCTION_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_FUNCTION_DATA_RESULT.p().m() = tagged.arrow();
    AS_WASM_FUNCTION_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_import_data_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmImportData>> {
    _as_wasm_import_data(obj.base.ptr())
}

pub unsafe fn _as_wasm_import_data(ptr: usize) -> Ptr<Ptr<WasmImportData>> {
    let tagged = unchecked_cast::<Tagged<WasmImportData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_IMPORT_DATA_RESULT_GUARD.begin() {
        *AS_WASM_IMPORT_DATA_RESULT.p().m() = tagged.arrow();
        AS_WASM_IMPORT_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_IMPORT_DATA_RESULT.p().m() = tagged.arrow();
    AS_WASM_IMPORT_DATA_RESULT.p()
}

pub unsafe fn _as_wasm_internal_function_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmInternalFunction>> {
    _as_wasm_internal_function(obj.base.ptr())
}

pub unsafe fn _as_wasm_internal_function(ptr: usize) -> Ptr<Ptr<WasmInternalFunction>> {
    let tagged = unchecked_cast::<Tagged<WasmInternalFunction>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_INTERNAL_FUNCTION_RESULT_GUARD.begin() {
        *AS_WASM_INTERNAL_FUNCTION_RESULT.p().m() = tagged.arrow();
        AS_WASM_INTERNAL_FUNCTION_RESULT_GUARD.end();
    }
    *AS_WASM_INTERNAL_FUNCTION_RESULT.p().m() = tagged.arrow();
    AS_WASM_INTERNAL_FUNCTION_RESULT.p()
}

pub unsafe fn _as_wasm_suspender_object_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<WasmSuspenderObject>> {
    _as_wasm_suspender_object(obj.base.ptr())
}

pub unsafe fn _as_wasm_suspender_object(ptr: usize) -> Ptr<Ptr<WasmSuspenderObject>> {
    let tagged = unchecked_cast::<Tagged<WasmSuspenderObject>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_SUSPENDER_OBJECT_RESULT_GUARD.begin() {
        *AS_WASM_SUSPENDER_OBJECT_RESULT.p().m() = tagged.arrow();
        AS_WASM_SUSPENDER_OBJECT_RESULT_GUARD.end();
    }
    *AS_WASM_SUSPENDER_OBJECT_RESULT.p().m() = tagged.arrow();
    AS_WASM_SUSPENDER_OBJECT_RESULT.p()
}

pub unsafe fn _as_wasm_trusted_instance_data_heap_object(
    obj: Ptr<TaggedHeapObject>,
) -> Ptr<Ptr<WasmTrustedInstanceData>> {
    _as_wasm_trusted_instance_data(obj.base.ptr())
}

pub unsafe fn _as_wasm_trusted_instance_data(ptr: usize) -> Ptr<Ptr<WasmTrustedInstanceData>> {
    let tagged =
        unchecked_cast::<Tagged<WasmTrustedInstanceData>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_WASM_TRUSTED_INSTANCE_DATA_RESULT_GUARD.begin() {
        *AS_WASM_TRUSTED_INSTANCE_DATA_RESULT.p().m() = tagged.arrow();
        AS_WASM_TRUSTED_INSTANCE_DATA_RESULT_GUARD.end();
    }
    *AS_WASM_TRUSTED_INSTANCE_DATA_RESULT.p().m() = tagged.arrow();
    AS_WASM_TRUSTED_INSTANCE_DATA_RESULT.p()
}

pub static AS_PROTECTED_FIXED_ARRAY_RESULT: rt::Global<Ptr<ProtectedFixedArray>> = rt::Global::zeroed();

pub static AS_TRUSTED_OBJECT_RESULT: rt::Global<Ptr<TrustedObject>> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT: rt::Global<
    Ptr<UncompiledDataWithoutPreparseDataWithJob>,
> = rt::Global::zeroed();

pub static AS_EXPOSED_TRUSTED_OBJECT_RESULT: rt::Global<Ptr<ExposedTrustedObject>> = rt::Global::zeroed();

pub static AS_BYTECODE_ARRAY_RESULT: rt::Global<Ptr<BytecodeArray>> = rt::Global::zeroed();

pub static AS_TRUSTED_BYTE_ARRAY_RESULT: rt::Global<Ptr<TrustedByteArray>> = rt::Global::zeroed();

pub static AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT: rt::Global<Ptr<TrustedWeakFixedArray>> = rt::Global::zeroed();

pub static AS_IR_REGEXP_DATA_RESULT: rt::Global<Ptr<IrRegExpData>> = rt::Global::zeroed();

pub static AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT: rt::Global<Ptr<SharedFunctionInfoWrapper>> = rt::Global::zeroed();

pub static AS_INTERPRETER_DATA_RESULT: rt::Global<Ptr<InterpreterData>> = rt::Global::zeroed();

pub static AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT: rt::Global<Ptr<ProtectedWeakFixedArray>> = rt::Global::zeroed();

pub static AS_WASM_DISPATCH_TABLE_RESULT: rt::Global<Ptr<WasmDispatchTable>> = rt::Global::zeroed();

pub static AS_DEBUG_INFO_RESULT: rt::Global<Ptr<DebugInfo>> = rt::Global::zeroed();

pub static AS_CODE_RESULT: rt::Global<Ptr<Code>> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT: rt::Global<Ptr<UncompiledDataWithoutPreparseData>> =
    rt::Global::zeroed();

pub static AS_WASM_SUSPENDER_OBJECT_RESULT: rt::Global<Ptr<WasmSuspenderObject>> = rt::Global::zeroed();

pub static AS_WASM_INTERNAL_FUNCTION_RESULT: rt::Global<Ptr<WasmInternalFunction>> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT: rt::Global<Ptr<UncompiledDataWithPreparseData>> =
    rt::Global::zeroed();

pub static AS_ATOM_REGEXP_DATA_RESULT: rt::Global<Ptr<AtomRegExpData>> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_RESULT: rt::Global<Ptr<UncompiledData>> = rt::Global::zeroed();

pub static AS_TRUSTED_FIXED_ARRAY_RESULT: rt::Global<Ptr<TrustedFixedArray>> = rt::Global::zeroed();

pub static AS_WASM_FUNCTION_DATA_RESULT: rt::Global<Ptr<WasmFunctionData>> = rt::Global::zeroed();

pub static AS_WASM_IMPORT_DATA_RESULT: rt::Global<Ptr<WasmImportData>> = rt::Global::zeroed();

pub static AS_TRUSTED_FOREIGN_RESULT: rt::Global<Ptr<TrustedForeign>> = rt::Global::zeroed();

pub static AS_INSTRUCTION_STREAM_RESULT: rt::Global<Ptr<InstructionStream>> = rt::Global::zeroed();

pub static AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT: rt::Global<Ptr<WasmDispatchTableForImports>> =
    rt::Global::zeroed();

pub static AS_TRUSTED_FIXED_ARRAY_BASE_RESULT: rt::Global<Ptr<TrustedFixedArrayBase>> = rt::Global::zeroed();

pub static AS_WASM_CAPI_FUNCTION_DATA_RESULT: rt::Global<Ptr<WasmCapiFunctionData>> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT: rt::Global<Ptr<UncompiledDataWithPreparseDataAndJob>> =
    rt::Global::zeroed();

pub static AS_WASM_EXPORTED_FUNCTION_DATA_RESULT: rt::Global<Ptr<WasmExportedFunctionData>> = rt::Global::zeroed();

pub static AS_REGEXP_DATA_RESULT: rt::Global<Ptr<RegExpData>> = rt::Global::zeroed();

pub static AS_WASM_TRUSTED_INSTANCE_DATA_RESULT: rt::Global<Ptr<WasmTrustedInstanceData>> = rt::Global::zeroed();

pub static AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_REGEXP_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_WEAK_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_INTERNAL_FUNCTION_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_IMPORT_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_FOREIGN_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_CODE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PROTECTED_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_TRUSTED_INSTANCE_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_EXPORTED_FUNCTION_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_FUNCTION_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_BYTE_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_BYTECODE_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_IR_REGEXP_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_INSTRUCTION_STREAM_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_DEBUG_INFO_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNCOMPILED_DATA_WITH_PREPARSE_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUSTED_FIXED_ARRAY_BASE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_DISPATCH_TABLE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_EXPOSED_TRUSTED_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_SHARED_FUNCTION_INFO_WRAPPER_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_DISPATCH_TABLE_FOR_IMPORTS_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNCOMPILED_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_CAPI_FUNCTION_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_ATOM_REGEXP_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_INTERPRETER_DATA_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_WASM_SUSPENDER_OBJECT_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_PROTECTED_WEAK_FIXED_ARRAY_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn _as_false_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<False>> { _as_false(obj.base.ptr()) }

pub unsafe fn _as_false(ptr: usize) -> Ptr<Ptr<False>> {
    let tagged = unchecked_cast::<Tagged<False>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_FALSE_RESULT_GUARD.begin() {
        *AS_FALSE_RESULT.p().m() = tagged.arrow();
        AS_FALSE_RESULT_GUARD.end();
    }
    *AS_FALSE_RESULT.p().m() = tagged.arrow();
    AS_FALSE_RESULT.p()
}

pub unsafe fn _as_null_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Null>> { _as_null(obj.base.ptr()) }

pub unsafe fn _as_null(ptr: usize) -> Ptr<Ptr<Null>> {
    let tagged = unchecked_cast::<Tagged<Null>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_NULL_RESULT_GUARD.begin() {
        *AS_NULL_RESULT.p().m() = tagged.arrow();
        AS_NULL_RESULT_GUARD.end();
    }
    *AS_NULL_RESULT.p().m() = tagged.arrow();
    AS_NULL_RESULT.p()
}

pub unsafe fn _as_true_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<True>> { _as_true(obj.base.ptr()) }

pub unsafe fn _as_true(ptr: usize) -> Ptr<Ptr<True>> {
    let tagged = unchecked_cast::<Tagged<True>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_TRUE_RESULT_GUARD.begin() {
        *AS_TRUE_RESULT.p().m() = tagged.arrow();
        AS_TRUE_RESULT_GUARD.end();
    }
    *AS_TRUE_RESULT.p().m() = tagged.arrow();
    AS_TRUE_RESULT.p()
}

pub unsafe fn _as_undefined_heap_object(obj: Ptr<TaggedHeapObject>) -> Ptr<Ptr<Undefined>> {
    _as_undefined(obj.base.ptr())
}

pub unsafe fn _as_undefined(ptr: usize) -> Ptr<Ptr<Undefined>> {
    let tagged = unchecked_cast::<Tagged<Undefined>>(get_object_from_raw(Ptr::new(ptr as *mut rt::c_void)));
    if AS_UNDEFINED_RESULT_GUARD.begin() {
        *AS_UNDEFINED_RESULT.p().m() = tagged.arrow();
        AS_UNDEFINED_RESULT_GUARD.end();
    }
    *AS_UNDEFINED_RESULT.p().m() = tagged.arrow();
    AS_UNDEFINED_RESULT.p()
}

pub static AS_TRUE_RESULT: rt::Global<Ptr<True>> = rt::Global::zeroed();

pub static AS_UNDEFINED_RESULT: rt::Global<Ptr<Undefined>> = rt::Global::zeroed();

pub static AS_NULL_RESULT: rt::Global<Ptr<Null>> = rt::Global::zeroed();

pub static AS_FALSE_RESULT: rt::Global<Ptr<False>> = rt::Global::zeroed();

pub static AS_FALSE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_TRUE_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_UNDEFINED_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static AS_NULL_RESULT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_Object")]
pub unsafe extern "C" fn _v8_internal_print_object_c(p0: *mut rt::c_void) { _v8_internal_print_object(Ptr::new(p0)) }

pub unsafe fn _v8_internal_print_object(object: Ptr<rt::c_void>) { print(get_object_from_raw(object)); }

/// Used by lldb_visualizers.py to create a representation of a V8 object.
pub unsafe fn _v8_internal_print_object_to_string(ret: Ptr<string>, object: Ptr<rt::c_void>) {
    rt::object!(strm = stringstream::construct());
    print_with_os(get_object_from_raw(object), strm.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    strm.str(ret);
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
pub unsafe extern "C" fn _v8_internal_print_load_handler_c(p0: *mut rt::c_void) {
    _v8_internal_print_load_handler(Ptr::new(p0))
}

pub unsafe fn _v8_internal_print_load_handler(object: Ptr<rt::c_void>) {}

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
    _v8_internal_print_store_handler(Ptr::new(p0))
}

pub unsafe fn _v8_internal_print_store_handler(object: Ptr<rt::c_void>) {}

#[cfg(not(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
#[unsafe(export_name = "_v8_internal_Print_Code")]
pub unsafe extern "C" fn _v8_internal_print_code_c(p0: *mut rt::c_void) { _v8_internal_print_code(Ptr::new(p0)) }

pub unsafe fn _v8_internal_print_code(object: Ptr<rt::c_void>) {
    let address = object.raw() as usize;
    let isolate = Isolate::Current();
    let wasm_code = get_wasm_code_manager().lookup_code_isolate(isolate, address);
    if !wasm_code.is_null() {
        rt::object!(os = StdoutStream::construct());
        wasm_code.disassemble(Ptr::null(), os.cast(), address);
        return;
    }
    let lookup_result = isolate.heap_mut().try_find_code_for_inner_pointer_for_printing(address);
    if !lookup_result.base.base.base.base.base.has_value() {
        printf(c"%p is not within the current isolate's code or embedded spaces\n".p(), rt::va!(object));
        return;
    }
    tagged_impl::print(lookup_result.value_mut().base.base);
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
    Isolate::Current().js_dispatch_table().print_entry(JSDispatchHandle::from_copy(handle));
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
    _v8_internal_print_only_code(Ptr::new(p0), p1)
}

pub unsafe fn _v8_internal_print_only_code(object: Ptr<rt::c_void>, range_limit: usize) {
    let address = object.raw() as usize;
    let isolate = Isolate::Current();
    if !get_wasm_code_manager().lookup_code_isolate(isolate, address).is_null() {
        printf(c"Not supported on wasm code".p(), rt::va!());
        return;
    }
    let lookup_result = isolate.heap_mut().try_find_code_for_inner_pointer_for_printing(address);
    if !lookup_result.base.base.base.base.base.has_value() {
        printf(c"%p is not within the current isolate's code or embedded spaces\n".p(), rt::va!(object));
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
    isolate.print_stack(*stdout.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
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
    isolate.print_stack(*stdout.p(), PrintStackMode::PrintStackConcise, AllowAllocation::new(true));
}

/// This class is easy to navigate in a GUI debugger and not intended for
/// use elsewhere.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceDebugDetails {
    pub type_: StackFrameType,
    pub summary: string,
    pub functions: VectorSharedFunctionInfoTagged,
    pub expressions: vector<TaggedObject, allocator<TaggedObject>>,
}

impl StackTraceDebugDetails {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: 0,
            summary: string::new(),
            functions: VectorSharedFunctionInfoTagged::new(),
            expressions: vector::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            type_: other.type_,
            summary: string::new_move(other.summary.p()),
            functions: VectorSharedFunctionInfoTagged::new_move(other.functions.p()),
            expressions: vector::new_move(other.expressions.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.expressions.destroy();
        self.functions.destroy();
        self.summary.destroy();
    }
}

rt::forward!(StackTraceDebugDetails as NewWithZone<Ptr<StackTraceDebugDetails>, false, (), (), (), false>: new(other: Ptr<StackTraceDebugDetails>) -> Self = Self::new_move);

impl rt::Destroy for StackTraceDebugDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTraceDebugDetails) { StackTraceDebugDetails::destroy(&*this) }
}

/// Used by lldb_visualizers.py to create a representation of the V8 stack.
pub unsafe fn _v8_internal_expand_stack_trace(
    ret: Ptr<vector<StackTraceDebugDetails, allocator<StackTraceDebugDetails>>>,
    isolate: Ptr<Isolate>,
) {
    *ret.m() = vector::new();
    let _stack = rt::guard(ret);
    let mut frame_index: i32 = 0;
    {
        rt::local!(it = StackFrameIterator::construct(isolate));
        while !it.done() {
            {
                let frame = CommonFrame::cast(it.frame());
                rt::scoped!(StackTraceDebugDetails, details = StackTraceDebugDetails::new());
                details.type_ = frame.type_();
                if frame.is_javascript() {
                    JavaScriptFrame::cast(frame.cast()).dyn_get_functions(details.functions.p());
                    if !frame.is_optimized_js() {
                        let exprcount = frame.compute_expressions_count();
                        for i in 0..exprcount {
                            details.expressions.push_back_move(frame.get_expression(i));
                        }
                    }
                }
                let _scope = rt::scoped(HandleScope::new(isolate));
                StringStream::clear_mentioned_object_cache(isolate);
                rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
                let mut accumulator = StringStream::new(allocator.p().cast(), ObjectPrintMode::PrintObjectVerbose);
                frame.dyn_print(
                    accumulator.p(),
                    StackFramePrintMode::OVERVIEW,
                    frame_index,
                    AllowAllocation::new(true),
                );
                frame_index = frame_index.wrapping_add(1);
                rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, overview = accumulator.to_c_string());
                details.summary.assign_str_2(overview.get());
                ret.push_back_move_2(details.p());
            }
            it.advance();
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
    _v8_internal_print_transition_tree(Ptr::new(p0), p1)
}

pub unsafe fn _v8_internal_print_transition_tree(object: Ptr<rt::c_void>, start_at_root: bool) {
    let o = get_object_from_raw(object);
    if !is_map(o) {
        rt::printf(c"Please provide a valid Map\n".p(), rt::va!());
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
    _v8_internal_print_object_mark_bit(Ptr::new(p0))
}

pub unsafe fn _v8_internal_print_object_mark_bit(object: Ptr<rt::c_void>) {}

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
    _v8_internal_print_function_callback_info(Ptr::new(p0))
}

pub unsafe fn _v8_internal_print_function_callback_info(function_callback_info: Ptr<rt::c_void>) {}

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
    _v8_internal_print_property_callback_info(Ptr::new(p0))
}

pub unsafe fn _v8_internal_print_property_callback_info(property_callback_info: Ptr<rt::c_void>) {}
