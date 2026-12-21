// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-inl.h, src/api/api.cc, src/api/api.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::{
    v8_array_buffer, v8_data, v8_function_callback, v8_initialization, v8_isolate, v8_local_handle, v8_object,
    v8_primitive, v8_profiler, v8_script, v8_value_serializer, v8_wasm,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferBase, ArrayBufferView, BackingStore, BackingStoreInitializationMode,
    BackingStoreOnFailureMode, DataView, SharedArrayBuffer,
};
use crate::include::v8_callbacks::{
    GCCallbackFlags, GCType, GC_CALLBACK_FLAG_FORCED, JitCodeEvent, JitCodeEventOptions, ModuleImportPhase, OOMDetails,
};
use crate::include::v8_container::{Array, CallbackResult, Map, Set};
use crate::include::v8_context::{BackupIncumbentScope, Context, ContextScope, DeepFreezeDelegate, ExtensionConfiguration};
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_data::Data;
use crate::include::v8_date::Date;
use crate::include::v8_debug::{ScriptIdAndContext, StackFrame, StackTrace, StackTraceOptions, StackTraceScriptData};
use crate::include::v8_embedder_heap::EmbedderRootsHandler;
use crate::include::v8_embedder_state_scope::{EmbedderStateScope, EmbedderStateTag};
use crate::include::v8_exception::{Exception, ExceptionContext, TryCatch};
use crate::include::v8_extension::{EXTENSION_VTABLE, Extension};
use crate::include::v8_external::External;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_fast_api_calls::{CFunction, CFunctionInfo, CTypeInfo, Int64Representation};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_initialization::{SandboxMode, WasmMemoryType};
use crate::include::v8_internal::{
    API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG, API_ACCESS_CHECK_CALLBACK_TAG,
    API_TEMPORAL_HOST_SYSTEM_UTC_EPOCH_NANOSECONDS_CALLBACK_TAG, BackingStoreBase, C_FUNCTION_TAG,
    CppHeapPointerTagRange, ExternalPointerTag, FIRST_EMBEDDER_DATA_TAG, FIRST_EXTERNAL_TYPE_TAG, GB, Internals,
    LAST_EMBEDDER_DATA_TAG, LAST_EXTERNAL_TYPE_TAG, MESSAGE_LISTENER_TAG, MICROTASK_CALLBACK_DATA_TAG,
    MICROTASK_CALLBACK_TAG, SMI_VALUE_SIZE, VALUE_HELPER_EMPTY, ValueHelper,
};
use crate::include::v8_isolate::{
    AllowJavascriptExecutionScope, ContextDependants, CreateParams, DisallowJavascriptExecutionScope,
    GarbageCollectionType, IsolatePriority, IsolateScope, IsolateTimeZoneDetection, MemoryPressureLevel, OnFailure,
    ResourceConstraints, SuppressMicrotaskExecutionScope,
};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{EscapableHandleScopeBase, Local, LocalVector, MaybeLocal, SealHandleScope};
use crate::include::v8_maybe::{Maybe, MaybeVoid, NULL_MAYBE, New, just, just_copy, just_void, nothing};
use crate::include::v8_message::{Message, ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_metrics::{LongTaskStats, Recorder, RecorderContextId};
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{
    DONT_DELETE, DONT_ENUM, IndexFilter, IntegrityLevel, KeyCollectionMode, KeyConversionMode, ONLY_ENUMERABLE,
    ObjectWrappable, Private, PropertyAttribute, PropertyDescriptor, PropertyFilter, READ_ONLY, SKIP_SYMBOLS,
    SideEffectType,
};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{Allocator, PageAllocator, Platform, VirtualAddressSpace};
use crate::include::v8_primitive::{
    Boolean, ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, Int32, Integer,
    NewStringType, Numeric, Primitive, PrimitiveArray, SharedMemoryUsageRecorder, StringEncoding, StringValue, Uint32,
    Utf8Value, ValueView, WriteFlags, undefined,
};
use crate::include::v8_primitive_object::{BigIntObject, BooleanObject, NumberObject, StringObject, SymbolObject};
use crate::include::v8_profiler::{
    ActivityControl, AllocationProfile, AllocationProfileSample, CODE_EVENT_HANDLER_VTABLE, CodeEvent,
    CodeEventHandler, CodeEventType, CpuProfile, CpuProfileDeoptInfo, CpuProfileNode, CpuProfileNodeSourceType,
    CpuProfileSerializationFormat, CpuProfileSource, CpuProfilingLoggingMode, CpuProfilingMode, CpuProfilingNamingMode,
    CpuProfilingOptions, CpuProfilingResult, CpuProfilingStatus, DiscardedSamplesDelegate, EmbedderGraph,
    EmbedderGraphNode, HeapGraphEdge, HeapGraphEdgeType, HeapGraphNode, HeapGraphNodeType, HeapProfiler,
    HeapProfilerContextNameResolver, HeapSnapshot, HeapSnapshotMode, HeapSnapshotOptions,
    HeapSnapshotSerializationFormat, LineTick, NumericsMode, OutputStream, QueryObjectPredicate, SamplingFlags,
};
use crate::include::v8_promise::{Promise, PromiseRejectEvent, PromiseResolver, PromiseState};
use crate::include::v8_proxy::Proxy;
use crate::include::v8_regexp::{RegExp, RegExpFlags};
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_script::{
    BufferPolicy, CachedData, CompatibilityCheckResult, CompilationDetails, CompileHintsCollector,
    ConsumeCodeCacheTask, ExternalSourceStream, ExternalSourceStreamBase, FlexibleExternalSourceStream, Location,
    ModuleRequest, ModuleStatus, NoCacheReason, ScriptCompiler, ScriptCompilerCompileOptions, ScriptCompilerSource,
    ScriptOrModule, ScriptStreamingTask, StreamedSource, StreamedSourceEncoding, UnboundModuleScript, UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
    FunctionCodeHandling, SerializeAPIWrapperCallback, SerializeContextDataCallback, SerializeInternalFieldsCallback,
    SnapshotCreator, StartupData,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{
    HeapCodeStatistics, HeapObjectStatistics, HeapSpaceStatistics, HeapStatistics, MeasureMemoryDelegate,
    MeasureMemoryExecution, MeasureMemoryMode, SharedMemoryStatistics,
};
use crate::include::v8_template::{
    ConstructorBehavior, DictionaryTemplate, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    Intrinsic, NamedPropertyHandlerConfiguration, ObjectTemplate, PropertyHandlerFlags, Signature, Template,
    property_handler_flags,
};
use crate::include::v8_traced_handle::{TracedReferenceBase, TracedReferenceHandling, TracedReferenceStoreMode};
use crate::include::v8_typed_array::{
    BigInt64Array, BigUint64Array, Float16Array, Float32Array, Float64Array, Int16Array, Int32Array, Int8Array,
    TypedArray, Uint16Array, Uint32Array, Uint8Array, Uint8ClampedArray,
};
use crate::include::v8_unwinder::{JSEntryStub, JSEntryStubs, MemoryRange, RegisterState, SampleInfo, StateTag};
use crate::include::v8_unwinder_state::CalleeSavedRegisters;
use crate::include::v8_value::{TypecheckWitness, Value};
use crate::include::v8_value_serializer::{
    SharedImmutableArrayBufferMode, SharedValueConveyor, ValueDeserializerDelegate, ValueSerializerDelegate,
};
use crate::include::v8_wasm::{
    CompileOptionsBuiltins, CompiledWasmModule, OwnedBuffer, WasmMemoryMapDescriptor, WasmModuleObjectCompileOptions,
};
use crate::include::v8_weak_callback_info::{INTERNAL_FIELDS_IN_WEAK_CALLBACK, WeakCallbackType};
use crate::lib::algorithm::{__unwrap_iter_impl, max, sort_with_comp_2};
use crate::lib::array::array;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::iterator::__wrap_iter;
use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, allocator, default_delete, eq_value_ptrrtcvoid, make_unique, shared_ptr,
    static_pointer_cast, unique_ptr,
};
use crate::lib::optional::{
    OptionalDestructBaseTrue, OptionalEmbedderStackStateScope, OptionalScriptDetails, OptionalScriptOrigin,
    __optional_storage_base, optional_2, optional_3,
};
use crate::lib::ostream::{ostream, shl_2, shl_4};
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::string::{CharTraitsU16, strchr, string};
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetObject;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorBackingStore, VectorBackingStore_2, VectorCustomSpaceBase, VectorObjectGlobal, VectorValueLocal, vector,
};
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::api::api_arguments::{FunctionCallbackArguments, PropertyCallbackArguments};
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::atomicops::{
    acquire_load_isize, relaxed_load_i8, relaxed_memcpy, relaxed_memmove, release_store_isize,
};
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_4, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4,
    BitField,
};
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::{Flags, GCFlags, bitand_4};
use crate::src::base::hashing::hash_combine_with_2_args;
use crate::src::base::logging::{
    OOMType, check, check_3, check_4, check_eq, check_eq_3, check_eq_5, check_ge, check_implies, check_le, check_lt,
    check_ne, check_not_null, cmp_lt_impl, fatal, fatal_oom, set_dcheck_function, set_fatal_function, unreachable,
    v8_fatal,
};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::numerics::safe_conversions::{
    SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, checked_cast_i32_u32, saturated_cast,
};
use crate::src::base::numerics::safe_conversions_impl::{DstRangeRelationToSrcRangeImpl_2, IntegerRepresentation};
use crate::src::base::platform::memory::{free, realloc};
use crate::src::base::platform::platform::{OS, Stack};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{
    AllowAllocation, CreateSourcePositions, HasGuardRegions, InitializedFlag, PerformHeapLimitCheck,
    PerformIneffectiveMarkCompactCheck, SharedFlag,
};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::timezone_cache::TimezoneCacheTimeZoneDetection;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{Vector, vector_of_2};
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::compiler::{
    BackgroundCompileTask, BackgroundDeserializeTask, ClearExceptionFlag, Compiler, ScriptStreamingData,
};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::{
    AllowJavascriptExecution, DisallowExceptionsDebugOnly, DisallowGarbageCollection,
    DisallowGarbageCollectionInRelease, DisallowJavascriptExecution, DisallowJavascriptExecutionDebugOnly,
    DumpOnJavascriptExecution, NoDumpOnJavascriptExecution, NoThrowOnJavascriptExecution, ThrowOnJavascriptExecution,
};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationSpace, AllocationType, BlockingBehavior, CallApiCallbackMode,
    EMBEDDER_DATA_SLOT_SIZE, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY,
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY,
    GLOBAL_HANDLE_ZAP_VALUE, GarbageCollectionReason, InterceptorKind, LanguageMode, MAXIMAL_CODE_RANGE_SIZE,
    MAX_UINT32, MinimumCapacity, NativesFlag, NewJSObjectType, PLATFORM_REQUIRES_CODE_RANGE, PtrComprCageBase,
    RELEASE_STORE, ShouldThrow, StoreOrigin, ToPrimitiveHint, TrustedPointerMode, WhereToStart,
    is_immutable_lexical_variable_mode, to_string,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::memory::{
    make_unique_aligned_cached_data, make_unique_background_compile_task, make_unique_shared_object_conveyor_handles,
    make_unique_with_args_background_deserialize_task,
};
use crate::src::copies::lib::utility::swap_mut_accessor_pair;
use crate::src::date::date::{ToDateStringMode, parse_date_time_string, to_date_string};
use crate::src::debug::debug_interface;
use crate::src::debug::debug_interface::{AccessorPair, EphemeronTable, GeneratorObject, ScriptSource, WasmScript};
use crate::src::execution::{frames, microtask_queue};
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{ICUObjectCacheType, Isolate, SetCurrentIsolateScope};
use crate::src::execution::messages::{ErrorUtils, FrameSkipMode, MessageHandler};
use crate::src::execution::simulator::SimulatorStack;
use crate::src::execution::vm_state::{ExternalCallbackScope, VMState};
use crate::src::flags::flags::{ExitBehavior, FlagList, HelpOptions, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmiForeign, DirectHandleUndefinedUnionAccessCheckInfo,
    DirectHandleUndefinedUnionFunctionTemplateInfo, DirectHandleUndefinedUnionInterceptorInfo,
    DirectHandleUndefinedUnionObjectTemplateInfo, DirectHandleVector, Handle, HandleScope, Handle_2,
    direct_handle_tagged, handle, indirect_handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::cppgc_internal::platform::{initialize_process, is_initialized};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{EmbedderStackStateOrigin, GCFlag, Heap, HeapStats};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::visit_object::visit_object;
use crate::src::heap::zapping::should_zap_garbage;
use crate::src::init::icu_util::{initialize_icu, initialize_icu_default_location};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::startup_data_util::{initialize_external_startup_data, initialize_external_startup_data_from_file};
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::json::json_parser::JsonParser;
use crate::src::json::json_stringifier::json_stringify;
use crate::src::logging::log;
use crate::src::logging::counters::AggregatingHistogramTimerScope;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::{ExternalLogEventListener, TimerEventExecute, TimerEventScope};
use crate::src::logging::runtime_call_stats::RuntimeCallCounterId;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::numbers::conversions::{
    double_to_float32, double_to_int32, double_to_uint32, double_to_web_idl_int64, double_to_web_idl_uint64,
    fast_d2_ui, fast_ui2_d, is_int32_double, is_minus_zero, number_to_int32, number_to_int64, number_to_uint32,
};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::{
    backing_store, contexts, instance_type, keys, module, property_descriptor, property_details, source_text_module,
    struct_,
};
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::backing_store::WasmMemoryFlag;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    CastTraitsImpl, CastTraitsImplUnion, cast, try_cast_direct_handle, try_cast_direct_handle_2, try_cast_object,
};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::debug_objects::{StackFrameInfo, StackTraceInfo};
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, NameDictionary, NameDictionaryShape,
    NumberDictionary, NumberDictionaryShape,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::embedder_data_array::{EMBEDDER_DATA_ARRAY_MAX_LENGTH, EmbedderDataArray};
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::function_kind::{is_async_function, is_generator_function};
use crate::src::objects::hash_table::{BaseShape, EphemeronHashTable, HashTable, MAX_CAPACITY};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_bigint, is_code_heap_object, is_context, is_cpp_heap_external_object, is_dictionary_template_info,
    is_fixed_array, is_function_template_info, is_js_api_wrapper_object, is_js_arguments_object, is_js_array,
    is_js_array_buffer, is_js_array_buffer_view, is_js_bound_function_heap_object, is_js_data_view,
    is_js_data_view_heap_object, is_js_date, is_js_deferred_module_namespace, is_js_error, is_js_external_object,
    is_js_function, is_js_function_heap_object, is_js_generator_object, is_js_global_object,
    is_js_global_object_heap_object, is_js_global_proxy, is_js_global_proxy_heap_object, is_js_map, is_js_map_iterator,
    is_js_map_iterator_heap_object, is_js_module_namespace, is_js_object, is_js_object_heap_object, is_js_promise,
    is_js_promise_heap_object, is_js_proxy, is_js_proxy_heap_object, is_js_rab_gsab_data_view,
    is_js_rab_gsab_data_view_heap_object, is_js_receiver, is_js_receiver_heap_object, is_js_regexp, is_js_set,
    is_js_set_iterator, is_js_set_iterator_heap_object, is_js_special_object, is_js_typed_array,
    is_js_typed_array_heap_object, is_js_weak_collection_heap_object, is_js_weak_map, is_js_weak_map_heap_object,
    is_js_weak_ref, is_js_weak_set, is_module, is_module_request, is_name, is_native_context_heap_object,
    is_number_dictionary_heap_object, is_object_template_info, is_primitive_heap_object, is_script_heap_object,
    is_source_text_module_heap_object, is_stack_trace_info, is_string, is_string_heap_object, is_symbol,
    is_symbol_heap_object, is_synthetic_module, is_template_info, is_thin_string_heap_object, is_wasm_memory_object,
    is_wasm_module_object, is_wasm_object_heap_object,
};
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{
    InstanceType, is_accessor_pair, is_js_api_object, is_jsapi_object_with_embedder_slots, is_shared_function_info,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSDataView, JSDataViewOrRabGsabDataView, JSRabGsabDataView, JSTypedArray,
};
use crate::src::objects::js_collection::{JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakCollection};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{
    AccessorInfoHandling, JSDate, JSExternalObject, JSGlobalProxy, JSMessageObject, JSObject, JSPrimitiveWrapper,
    JSReceiver, JSSpecialObject,
};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{JSRegExp, JSRegExpFlag};
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::is_primitive;
use crate::src::objects::module::{Module, UnorderedModuleSet, UserResolveCallbacks};
use crate::src::objects::name::{Name, Symbol, is_private_symbol, is_public_symbol, is_unique_name_name};
use crate::src::objects::object_predicates::{is_number, is_numeric, is_smi_object};
use crate::src::objects::objects::{
    AccessorComponent, CastTraitsJSReceiver, CastTraitsSyntheticModule, EnforceDefineSemantics, Object,
    WriteBarrierMode, get_should_throw, is_bigint_wrapper, is_boolean_wrapper, is_callable, is_callable_heap_object,
    is_constructor_heap_object, is_custom_elements_receiver_map, is_number_wrapper, is_string_wrapper,
    is_symbol_wrapper, is_undetectable_heap_object,
};
use crate::src::objects::oddball::{CastTraitsNull, Null, Undefined, is_boolean};
use crate::src::objects::oddball_predicates::{
    is_false_object, is_inaccessible, is_null_object, is_the_hole_object, is_true_object, is_undefined,
    is_undefined_object, is_wasm_null,
};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedHashTable};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::property_details::{
    ABSENT, FROZEN, NONE, PropertyAttributes, PropertyCellType, PropertyDetails, SEALED,
};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::scope_info::{ScopeInfo, ne};
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::slots::{ExternalPointerSlot, SLOT_DATA_SIZE_U32, TrustedPointerSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalString, ExternalTwoByteString, FlatContent, InternalizedString, String,
    StringShape, ThinString, Utf8EncodingFlag,
};
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionForeign, TaggedUnionInterceptorInfo,
};
use crate::src::objects::templates::{
    DictionaryTemplateInfo, FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfoWithProperties,
};
use crate::src::objects::union::{JSAny, JSCallable, JSPrototype, Number, Union, UnionStringFunctionTemplateInfo};
use crate::src::objects::value_serializer::{ValueDeserializer, ValueSerializer};
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::profiler::{heap_profiler, heap_snapshot_generator, profile_generator};
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapSnapshotJSONSerializer};
use crate::src::profiler::profile_generator::{CpuProfileJSONSerializer, ProfileNode};
use crate::src::profiler::tick_sample::{RecordCEntryFrame, TickSample};
use crate::src::regexp::regexp_utils;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox, get_current_isolate_for_sandbox};
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::snapshot::code_serializer::{AlignedCachedData, CodeSerializer, SerializedCodeData};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::serializer_deserializer::{DeserializeEmbedderFieldsCallback, SerializeEmbedderFieldsCallback};
use crate::src::snapshot::snapshot::{Snapshot, SnapshotCreatorImpl};
use crate::src::strings::string_hasher::is_only8_bit;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, add_trace_event,
};
use crate::src::trap_handler::handler_inside_posix::try_handle_signal;
use crate::src::trap_handler::handler_outside::enable_trap_handler;
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::version::Version;
use crate::src::wasm::wasm_memory_map_descriptor;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_js::{WasmJs, compile_time_imports_from_options};
use crate::src::wasm::wasm_limits::{max_mem32_bytes, max_mem64_bytes};
use crate::src::wasm::wasm_memory_map_descriptor::FdOwnership;
use crate::src::wasm::wasm_objects::{WasmMemoryObject, WasmModuleObject};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_serialization::WasmSerializer;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::cctest::{test_api_array_buffer, test_api_typed_array};
use crate::test_::cctest::test_api_array_buffer::Make_2;
use crate::test_::cctest::test_api_typed_array::Make;
use crate::test_::unittests::api::deserialize_unittest;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_callbacks::ModifyCodeGenerationFromStringsResult;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_exception::ExceptionPropagationMessage;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_promise::PromiseRejectMessage;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_weak_callback_info::WeakCallbackInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{__policy_storage, function_3, function_4, function_5};
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::EmbedderGraphImpl;
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::MAX_INT, src::objects::heap_object::is_js_array_buffer_heap_object,
    src::objects::heap_object::is_js_message_object, src::objects::oddball_predicates::is_the_hole_tagged,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiFunction {
    pub addr: usize,
}

impl ApiFunction {
    #[inline]
    pub unsafe fn new(addr: usize) -> Self { Self { addr } }

    #[inline]
    pub unsafe fn address(&self) -> usize { self.addr }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisteredExtension {
    pub extension: unique_ptr<Extension, default_delete<Extension>>,
    pub next: Ptr<RegisteredExtension>,
}

impl RegisteredExtension {
    #[inline]
    pub unsafe fn destroy(&self) { self.extension.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn extension(self) -> Ptr<Extension> { self.extension.get() }

    #[inline]
    pub unsafe fn next(self) -> Ptr<Self> { self.next }

    #[inline]
    pub unsafe fn first_extension() -> Ptr<Self> { *FIRST_EXTENSION.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utils {
    pub _empty: u8,
}

impl Utils {
    #[inline(always)]
    pub unsafe fn api_check(condition: bool, location: Ptr<i8>, message: Ptr<i8>) -> bool {
        if !condition {
            Self::report_api_failure(location, message);
        }
        condition
    }

    #[inline]
    pub unsafe fn message_to_local(obj: Handle_2<JSMessageObject>) -> Local<Message> {
        Self::message_to_local_object(DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_message_object(
            DirectHandle::from_handle(obj),
        ))
    }

    #[inline]
    pub unsafe fn stack_trace_to_local(obj: Handle_2<StackTraceInfo>) -> Local<StackTrace> {
        Self::stack_trace_to_local_direct_handle(DirectHandle::from_handle(obj))
    }

    #[inline]
    pub unsafe fn to_local<T_2: Copy, T: Copy, U: Copy>(obj: T) -> Local<U>
    where
        Self: ToLocal<T_2, T, U>,
    {
        <Self as ToLocal<T_2, T, U>>::to_local(DirectHandle::<T_2, T>::from_handle(obj))
    }

    #[inline]
    pub unsafe fn to_maybe<T: Copy>(value: Local<T>) -> MaybeLocal<T> { MaybeLocal::from_local(value) }

    #[inline]
    pub unsafe fn to_maybe_local_maybe_direct_handle<From: Copy, T: Copy, U: Copy>(
        maybe_obj_in: MaybeDirectHandle<From>,
    ) -> MaybeLocal<T>
    where
        U: New,
        MaybeDirectHandle<From>: ToHandle<From, U>,
        Self: ToLocal<From, U, T>,
    {
        let maybe_obj = maybe_obj_in;
        let mut obj = DirectHandle::<From, U>::new();
        if !<MaybeDirectHandle<From> as ToHandle<From, U>>::to_handle(&maybe_obj, obj.p()) {
            return MaybeLocal::new();
        }
        Self::to_maybe(<Self as ToLocal<From, U, T>>::to_local(obj))
    }

    #[inline]
    pub unsafe fn to_maybe_local<From: Copy, T: Copy, U: Copy>(maybe_obj_in: MaybeHandle<From>) -> MaybeLocal<T>
    where
        U: New,
        MaybeDirectHandle<From>: ToHandle<From, U>,
        Self: ToLocal<From, U, T>,
    {
        let maybe_obj = MaybeDirectHandle::from_maybe_handle(maybe_obj_in);
        let mut obj = DirectHandle::<From, U>::new();
        if !<MaybeDirectHandle<From> as ToHandle<From, U>>::to_handle(&maybe_obj, obj.p()) {
            return MaybeLocal::new();
        }
        Self::to_maybe(<Self as ToLocal<From, U, T>>::to_local(obj))
    }

    #[inline]
    pub unsafe fn open_persistent<T: Copy>(persistent: Ptr<PersistentBase<T>>) -> Handle<Object> {
        Handle::with_location(*persistent.slot())
    }

    #[inline]
    pub unsafe fn open_direct_handle<From: Copy, To: Copy, T: Copy>(handle: Local<From>) -> DirectHandle<To, T>
    where
        Self: OpenDirectHandle<From, To, T>,
    {
        <Self as OpenDirectHandle<From, To, T>>::open_direct_handle(handle.deref())
    }

    #[inline]
    pub unsafe fn convert<From: Copy, To: Copy>(obj: DirectHandle<From>) -> Local<To> {
        // DCHECK(obj.is_null() || is_smi(*obj) || !is_the_hole(*obj));
        // This simply uses the location of the indirect handle wrapped inside a
        // "fake" direct handle.
        Local::from_slot(indirect_handle(obj).base.location())
    }

    #[inline]
    pub unsafe fn convert_object<To: Copy>(obj: DirectHandle<Object, Handle<Object>>) -> Local<To> {
        // DCHECK(obj.is_null() || is_smi(*obj) || !is_the_hole(*obj));
        // This simply uses the location of the indirect handle wrapped inside a
        // "fake" direct handle.
        Local::from_slot(indirect_handle(obj).location())
    }

    #[inline]
    pub unsafe fn to_local_null(obj: Handle_2<Null>) -> Local<Value> {
        Self::to_local_object(DirectHandle::from_direct_handle_null(DirectHandle::from_handle(obj)))
    }

    #[inline]
    pub unsafe fn to_local_undefined(obj: Handle_2<Undefined>) -> Local<Value> {
        Self::to_local_object(DirectHandle::from_direct_handle_undefined(DirectHandle::from_handle(obj)))
    }

    #[inline]
    pub unsafe fn to_local_smi(obj: Handle<UnionStringFunctionTemplateInfo>) -> Local<Value> {
        Self::to_local_object(DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi_union_2(
            DirectHandle::from_handle(obj),
        ))
    }

    #[inline]
    pub unsafe fn to_local_js_any(obj: Handle<JSAny>) -> Local<Value> {
        Self::to_local_object(DirectHandle::from_direct_handle_js_any(DirectHandle::from_handle(obj)))
    }

    #[inline]
    pub unsafe fn to_maybe_local_number(maybe_obj_in: MaybeDirectHandle<Number>) -> MaybeLocal<Value> {
        let maybe_obj = maybe_obj_in;
        let mut obj = DirectHandle::<Number, Handle<Number>>::new();
        if !maybe_obj.to_handle_direct_handle_ptr(obj.p()) {
            return MaybeLocal::new();
        }
        Self::to_maybe(Self::to_local_object(DirectHandle::<Object, Handle<Object>>::from_direct_handle_number(obj)))
    }
}

pub trait ToLocal<T, U, V>: Sized {
    unsafe fn to_local(obj: DirectHandle<T, U>) -> Local<V>;
}

pub trait ToHandle<T, U>: Sized {
    unsafe fn to_handle(&self, out: Ptr<DirectHandle<T, U>>) -> bool;
}

impl<From: Copy, T: Copy, U: Copy> ToMaybeLocal<MaybeDirectHandle<From>, T, U> for Utils
where
    U: New,
    MaybeDirectHandle<From>: ToHandle<From, U>,
    Self: ToLocal<From, U, T>,
{
    #[inline(always)]
    unsafe fn to_maybe_local(maybe_obj_in: MaybeDirectHandle<From>) -> MaybeLocal<T> {
        Utils::to_maybe_local_maybe_direct_handle::<From, T, U>(maybe_obj_in)
    }
}

impl<From: Copy, T: Copy, U: Copy> ToMaybeLocal<MaybeHandle<From>, T, U> for Utils
where
    U: New,
    MaybeDirectHandle<From>: ToHandle<From, U>,
    Self: ToLocal<From, U, T>,
{
    #[inline(always)]
    unsafe fn to_maybe_local(maybe_obj_in: MaybeHandle<From>) -> MaybeLocal<T> {
        Utils::to_maybe_local::<From, T, U>(maybe_obj_in)
    }
}

pub trait OpenDirectHandle<T, U, V>: Sized {
    unsafe fn open_direct_handle(that: Ptr<T>) -> DirectHandle<U, V>;
}

/// Convert DirectHandle to Local w/o type inference or type checks.
/// To get type inference (translating from internal to API types), use
/// Utils::ToLocal.
#[inline]
pub unsafe fn to_api_handle<T: Copy>(obj: DirectHandle<Object, Handle<Object>>) -> Local<T> {
    Utils::convert_object::<T>(obj)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn invoke_accessor_getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    invoke_accessor_getter_callback(rt::same_bytes(p0), Ptr::new(p1))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn invoke_named_interceptor_getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    invoke_named_interceptor_getter_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn invoke_named_interceptor_setter_callback_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    invoke_named_interceptor_setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn invoke_function_callback_generic_plain(p0: *const FunctionCallbackInfo<Value>) {
    invoke_function_callback_generic(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn invoke_function_callback_optimized_plain(p0: *const FunctionCallbackInfo<Value>) {
    invoke_function_callback_optimized(Ptr::new(p0))
}

// Include the non-inl header before the rest of the headers.

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn to_c_data_api_access_check_callback_tag(
    isolate: Ptr<Isolate>,
    obj: TaggedObject,
) -> Option<unsafe fn(usize, usize, usize) -> bool> {
    if obj.eq(Smi::zero().base) {
        return None;
    }
    rt::fn_from_address(
        cast::<Foreign, Object, _, Tagged<Foreign>>(obj)
            .foreign_address_with_isolate::<{ API_ACCESS_CHECK_CALLBACK_TAG }>(IsolateForSandbox::from_isolate(
                isolate,
            )),
    )
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn to_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(
    isolate: Ptr<Isolate>,
    obj: TaggedObject,
) -> Option<unsafe fn(usize) -> isize> {
    if obj.eq(Smi::zero().base) {
        return None;
    }
    rt::fn_from_address(cast::<Foreign, Object, _, Tagged<Foreign>>(obj).foreign_address_with_isolate::<{
        API_TEMPORAL_HOST_SYSTEM_UTC_EPOCH_NANOSECONDS_CALLBACK_TAG
    }>(IsolateForSandbox::from_isolate(
        isolate,
    )))
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn to_c_data<const TAG: u16, T: Copy>(
    isolate: Ptr<Isolate>,
    obj: TaggedObject,
) -> Option<unsafe fn(T, usize)> {
    if obj.eq(Smi::zero().base) {
        return None;
    }
    rt::fn_from_address(
        cast::<Foreign, Object, _, Tagged<Foreign>>(obj)
            .foreign_address_with_isolate::<TAG>(IsolateForSandbox::from_isolate(isolate)),
    )
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn to_c_data_microtask_callback_tag<T: Copy>(
    isolate: Ptr<Isolate>,
    obj: TaggedObject,
) -> Option<unsafe fn(T)> {
    if obj.eq(Smi::zero().base) {
        return None;
    }
    rt::fn_from_address(
        cast::<Foreign, Object, _, Tagged<Foreign>>(obj)
            .foreign_address_with_isolate::<{ MICROTASK_CALLBACK_TAG }>(IsolateForSandbox::from_isolate(isolate)),
    )
}

#[inline]
pub unsafe fn to_c_data_microtask_callback_data_tag(isolate: Ptr<Isolate>, obj: TaggedObject) -> Ptr<rt::c_void> {
    if obj.eq(Smi::zero().base) {
        return Ptr::null();
    }
    Ptr::new(
        cast::<Foreign, Object, _, Tagged<Foreign>>(obj)
            .foreign_address_with_isolate::<{ MICROTASK_CALLBACK_DATA_TAG }>(IsolateForSandbox::from_isolate(isolate))
            as *mut rt::c_void,
    )
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn from_c_data<const TAG: u16, T: Copy>(
    isolate: Ptr<Isolate>,
    obj: Option<unsafe fn(T, usize)>,
) -> DirectHandleSmiForeign {
    if obj.is_none() {
        return DirectHandleSmiForeign::from_direct_handle_smi(direct_handle_tagged(Smi::zero(), isolate));
    }
    DirectHandleSmiForeign::from_handle_foreign(
        isolate.factory().new_foreign::<TAG>(rt::fn_address(obj), AllocationType::Young),
    )
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn from_c_data_api_access_check_callback_tag(
    isolate: Ptr<Isolate>,
    obj: Option<unsafe fn(usize, usize, usize) -> bool>,
) -> DirectHandleSmiForeign {
    if obj.is_none() {
        return DirectHandleSmiForeign::from_direct_handle_smi(direct_handle_tagged(Smi::zero(), isolate));
    }
    DirectHandleSmiForeign::from_handle_foreign(
        isolate.factory().new_foreign::<{ API_ACCESS_CHECK_CALLBACK_TAG }>(rt::fn_address(obj), AllocationType::Young),
    )
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn from_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(
    isolate: Ptr<Isolate>,
    obj: Option<unsafe fn(usize) -> isize>,
) -> DirectHandleSmiForeign {
    if obj.is_none() {
        return DirectHandleSmiForeign::from_direct_handle_smi(direct_handle_tagged(Smi::zero(), isolate));
    }
    DirectHandleSmiForeign::from_handle_foreign(isolate.factory().new_foreign::<{
        API_TEMPORAL_HOST_SYSTEM_UTC_EPOCH_NANOSECONDS_CALLBACK_TAG
    }>(rt::fn_address(obj), AllocationType::Young))
}

impl Utils {
    #[inline]
    pub unsafe fn callable_to_local(obj: DirectHandle<JSReceiver>) -> Local<Function> {
        Self::convert::<_, Function>(obj)
    }

    #[inline]
    pub unsafe fn cpp_heap_external_to_local(obj: DirectHandle<CppHeapExternalObject>) -> Local<CppHeapExternal> {
        Self::convert::<_, CppHeapExternal>(obj)
    }

    #[inline]
    pub unsafe fn external_to_local(obj: DirectHandle<JSObject>) -> Local<External> {
        Self::convert::<_, External>(obj)
    }

    #[inline]
    pub unsafe fn fixed_array_to_local_direct_handle(obj: DirectHandle<FixedArray>) -> Local<v8_data::FixedArray> {
        Self::convert::<_, v8_data::FixedArray>(obj)
    }

    #[inline]
    pub unsafe fn integer_to_local(obj: DirectHandle<Object, Handle<Object>>) -> Local<Integer> {
        Self::convert_object::<Integer>(obj)
    }

    #[inline]
    pub unsafe fn message_to_local_object(obj: DirectHandle<Object, Handle<Object>>) -> Local<Message> {
        Self::convert_object::<Message>(obj)
    }

    #[inline]
    pub unsafe fn number_to_local(obj: DirectHandle<Object, Handle<Object>>) -> Local<v8_primitive::Number> {
        Self::convert_object::<v8_primitive::Number>(obj)
    }

    #[inline]
    pub unsafe fn stack_frame_to_local(obj: DirectHandle<StackFrameInfo>) -> Local<StackFrame> {
        Self::convert::<_, StackFrame>(obj)
    }

    #[inline]
    pub unsafe fn stack_trace_to_local_direct_handle(obj: DirectHandle<StackTraceInfo>) -> Local<StackTrace> {
        Self::convert::<_, StackTrace>(obj)
    }

    #[inline]
    pub unsafe fn to_local_js_promise(obj: DirectHandle<JSPromise>) -> Local<Promise> {
        Self::convert::<_, Promise>(obj)
    }

    #[inline]
    pub unsafe fn to_local_js_receiver(obj: DirectHandle<JSReceiver>) -> Local<v8_object::Object> {
        Self::convert::<_, v8_object::Object>(obj)
    }

    #[inline]
    pub unsafe fn to_local_wasm_memory_object(obj: DirectHandle<WasmMemoryObject>) -> Local<v8_wasm::WasmMemoryObject> {
        Self::convert::<_, v8_wasm::WasmMemoryObject>(obj)
    }

    #[inline]
    pub unsafe fn to_local_js_proxy(obj: DirectHandle<JSProxy>) -> Local<Proxy> { Self::convert::<_, Proxy>(obj) }

    #[inline]
    pub unsafe fn to_local_wasm_module_object(obj: DirectHandle<WasmModuleObject>) -> Local<v8_wasm::WasmModuleObject> {
        Self::convert::<_, v8_wasm::WasmModuleObject>(obj)
    }

    #[inline]
    pub unsafe fn to_local_native_context(obj: DirectHandle<NativeContext>) -> Local<Context> {
        Self::convert::<_, Context>(obj)
    }

    #[inline]
    pub unsafe fn to_local_js_array_buffer(obj: DirectHandle<JSArrayBuffer>) -> Local<ArrayBufferBase> {
        Self::convert::<_, ArrayBufferBase>(obj)
    }

    #[inline]
    pub unsafe fn to_local_string(obj: DirectHandle<String>) -> Local<v8_primitive::String> {
        Self::convert::<_, v8_primitive::String>(obj)
    }

    #[inline]
    pub unsafe fn to_local_js_regexp(obj: DirectHandle<JSRegExp>) -> Local<RegExp> { Self::convert::<_, RegExp>(obj) }

    #[inline]
    pub unsafe fn to_local_js_map(obj: DirectHandle<JSMap>) -> Local<Map> { Self::convert::<_, Map>(obj) }

    #[inline]
    pub unsafe fn to_local_js_date(obj: DirectHandle<JSDate>) -> Local<v8_object::Object> {
        Self::convert::<_, v8_object::Object>(obj)
    }

    #[inline]
    pub unsafe fn to_local_function_template_info(obj: DirectHandle<FunctionTemplateInfo>) -> Local<FunctionTemplate> {
        Self::convert::<_, FunctionTemplate>(obj)
    }

    #[inline]
    pub unsafe fn to_local_name(obj: DirectHandle<Name>) -> Local<v8_primitive::Name> {
        Self::convert::<_, v8_primitive::Name>(obj)
    }

    #[inline]
    pub unsafe fn to_local_js_function(obj: DirectHandle<JSFunction>) -> Local<Function> {
        Self::convert::<_, Function>(obj)
    }

    #[inline]
    pub unsafe fn to_local_bigint(obj: DirectHandle<BigInt>) -> Local<v8_primitive::BigInt> {
        Self::convert::<_, v8_primitive::BigInt>(obj)
    }

    #[inline]
    pub unsafe fn to_local_internalized_string(obj: DirectHandle<InternalizedString>) -> Local<v8_primitive::String> {
        Self::convert::<_, v8_primitive::String>(obj)
    }

    #[inline]
    pub unsafe fn to_local_js_array(obj: DirectHandle<JSArray>) -> Local<Array> { Self::convert::<_, Array>(obj) }

    #[inline]
    pub unsafe fn to_local_symbol(obj: DirectHandle<Symbol>) -> Local<v8_primitive::Symbol> {
        Self::convert::<_, v8_primitive::Symbol>(obj)
    }

    #[inline]
    pub unsafe fn to_local_js_object(obj: DirectHandle<JSObject>) -> Local<v8_object::Object> {
        Self::convert::<_, v8_object::Object>(obj)
    }

    #[inline]
    pub unsafe fn to_local_dictionary_template_info(
        obj: DirectHandle<DictionaryTemplateInfo>,
    ) -> Local<DictionaryTemplate> {
        Self::convert::<_, DictionaryTemplate>(obj)
    }

    #[inline]
    pub unsafe fn to_local_object_template_info(obj: DirectHandle<ObjectTemplateInfo>) -> Local<ObjectTemplate> {
        Self::convert::<_, ObjectTemplate>(obj)
    }

    #[inline]
    pub unsafe fn to_local_module(obj: DirectHandle<Module>) -> Local<v8_script::Module> {
        Self::convert::<_, v8_script::Module>(obj)
    }

    #[inline]
    pub unsafe fn to_local_object(obj: DirectHandle<Object, Handle<Object>>) -> Local<Value> {
        Self::convert_object::<Value>(obj)
    }

    #[inline]
    pub unsafe fn to_local_js_data_view(obj: DirectHandle<JSDataView>) -> Local<DataView> {
        Self::convert::<_, DataView>(obj)
    }

    #[inline]
    pub unsafe fn to_local_js_set(obj: DirectHandle<JSSet>) -> Local<Set> { Self::convert::<_, Set>(obj) }

    #[inline]
    pub unsafe fn to_local_shared(obj: DirectHandle<JSArrayBuffer>) -> Local<SharedArrayBuffer> {
        Self::convert::<_, SharedArrayBuffer>(obj)
    }

    #[inline]
    pub unsafe fn to_local_unshared(obj: DirectHandle<JSArrayBuffer>) -> Local<ArrayBuffer> {
        Self::convert::<_, ArrayBuffer>(obj)
    }

    #[inline]
    pub unsafe fn uint32_to_local(obj: DirectHandle<Object, Handle<Object>>) -> Local<Uint32> {
        Self::convert_object::<Uint32>(obj)
    }
}

rt::forward!(Utils as ToLocal<JSPromise, Handle_2<JSPromise>, Promise>: to_local(obj: DirectHandle<JSPromise>) -> Local<Promise> = Self::to_local_js_promise);
rt::forward!(Utils as ToLocal<JSReceiver, Handle_2<JSReceiver>, v8_object::Object>: to_local(obj: DirectHandle<JSReceiver>) -> Local<v8_object::Object> = Self::to_local_js_receiver);
rt::forward!(Utils as ToLocal<JSProxy, Handle_2<JSProxy>, Proxy>: to_local(obj: DirectHandle<JSProxy>) -> Local<Proxy> = Self::to_local_js_proxy);
rt::forward!(Utils as ToLocal<NativeContext, Handle_2<NativeContext>, Context>: to_local(obj: DirectHandle<NativeContext>) -> Local<Context> = Self::to_local_native_context);
rt::forward!(Utils as ToLocal<JSArrayBuffer, Handle_2<JSArrayBuffer>, ArrayBufferBase>: to_local(obj: DirectHandle<JSArrayBuffer>) -> Local<ArrayBufferBase> = Self::to_local_js_array_buffer);
rt::forward!(Utils as ToLocal<String, Handle_2<String>, v8_primitive::String>: to_local(obj: DirectHandle<String>) -> Local<v8_primitive::String> = Self::to_local_string);
rt::forward!(Utils as ToLocal<JSRegExp, Handle_2<JSRegExp>, RegExp>: to_local(obj: DirectHandle<JSRegExp>) -> Local<RegExp> = Self::to_local_js_regexp);
rt::forward!(Utils as ToLocal<JSMap, Handle_2<JSMap>, Map>: to_local(obj: DirectHandle<JSMap>) -> Local<Map> = Self::to_local_js_map);
rt::forward!(Utils as ToLocal<JSDate, Handle_2<JSDate>, v8_object::Object>: to_local(obj: DirectHandle<JSDate>) -> Local<v8_object::Object> = Self::to_local_js_date);
rt::forward!(Utils as ToLocal<JSFunction, Handle_2<JSFunction>, Function>: to_local(obj: DirectHandle<JSFunction>) -> Local<Function> = Self::to_local_js_function);
rt::forward!(Utils as ToLocal<BigInt, Handle_2<BigInt>, v8_primitive::BigInt>: to_local(obj: DirectHandle<BigInt>) -> Local<v8_primitive::BigInt> = Self::to_local_bigint);
rt::forward!(Utils as ToLocal<InternalizedString, Handle_2<InternalizedString>, v8_primitive::String>: to_local(obj: DirectHandle<InternalizedString>) -> Local<v8_primitive::String> = Self::to_local_internalized_string);
rt::forward!(Utils as ToLocal<JSArray, Handle_2<JSArray>, Array>: to_local(obj: DirectHandle<JSArray>) -> Local<Array> = Self::to_local_js_array);
rt::forward!(Utils as ToLocal<Symbol, Handle_2<Symbol>, v8_primitive::Symbol>: to_local(obj: DirectHandle<Symbol>) -> Local<v8_primitive::Symbol> = Self::to_local_symbol);
rt::forward!(Utils as ToLocal<JSObject, Handle_2<JSObject>, v8_object::Object>: to_local(obj: DirectHandle<JSObject>) -> Local<v8_object::Object> = Self::to_local_js_object);
rt::forward!(Utils as ToLocal<Module, Handle_2<Module>, v8_script::Module>: to_local(obj: DirectHandle<Module>) -> Local<v8_script::Module> = Self::to_local_module);
rt::forward!(Utils as ToLocal<Object, Handle<Object>, Value>: to_local(obj: DirectHandle<Object, Handle<Object>>) -> Local<Value> = Self::to_local_object);
rt::forward!(Utils as ToLocal<JSDataView, Handle_2<JSDataView>, DataView>: to_local(obj: DirectHandle<JSDataView>) -> Local<DataView> = Self::to_local_js_data_view);
rt::forward!(Utils as ToLocal<JSSet, Handle_2<JSSet>, Set>: to_local(obj: DirectHandle<JSSet>) -> Local<Set> = Self::to_local_js_set);

impl Utils {
    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_bigint64_array(obj: DirectHandle<JSTypedArray>) -> Local<BigInt64Array> {
        Self::convert::<_, BigInt64Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_big_uint64_array(obj: DirectHandle<JSTypedArray>) -> Local<BigUint64Array> {
        Self::convert::<_, BigUint64Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_float16_array(obj: DirectHandle<JSTypedArray>) -> Local<Float16Array> {
        Self::convert::<_, Float16Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_float32_array(obj: DirectHandle<JSTypedArray>) -> Local<Float32Array> {
        Self::convert::<_, Float32Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_float64_array(obj: DirectHandle<JSTypedArray>) -> Local<Float64Array> {
        Self::convert::<_, Float64Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_int16_array(obj: DirectHandle<JSTypedArray>) -> Local<Int16Array> {
        Self::convert::<_, Int16Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_int32_array(obj: DirectHandle<JSTypedArray>) -> Local<Int32Array> {
        Self::convert::<_, Int32Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_int8_array(obj: DirectHandle<JSTypedArray>) -> Local<Int8Array> {
        Self::convert::<_, Int8Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_uint16_array(obj: DirectHandle<JSTypedArray>) -> Local<Uint16Array> {
        Self::convert::<_, Uint16Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_uint32_array(obj: DirectHandle<JSTypedArray>) -> Local<Uint32Array> {
        Self::convert::<_, Uint32Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_uint8_array(obj: DirectHandle<JSTypedArray>) -> Local<Uint8Array> {
        Self::convert::<_, Uint8Array>(obj)
    }

    #[inline]
    // DCHECK(obj->type() == i::External##Type##Array);
    pub unsafe fn to_local_uint8_clamped_array(obj: DirectHandle<JSTypedArray>) -> Local<Uint8ClampedArray> {
        Self::convert::<_, Uint8ClampedArray>(obj)
    }

    #[inline]
    pub unsafe fn open_direct_handle_regexp(that: Ptr<RegExp>) -> DirectHandle<JSRegExp> {
        DirectHandle::from_handle(Self::open_handle_regexp(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_module(that: Ptr<v8_script::Module>) -> DirectHandle<Module> {
        DirectHandle::from_handle(Self::open_handle_module(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_name(that: Ptr<v8_primitive::Name>) -> DirectHandle<Name> {
        DirectHandle::from_handle(Self::open_handle_name(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_number(that: Ptr<v8_primitive::Number>) -> DirectHandle<Number, Handle<Number>> {
        DirectHandle::from_handle(Self::open_handle_number(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_dictionary_template(
        that: Ptr<DictionaryTemplate>,
    ) -> DirectHandle<DictionaryTemplateInfo> {
        DirectHandle::from_handle(Self::open_handle_dictionary_template(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_script_source(that: Ptr<ScriptSource>) -> DirectHandle<HeapObject> {
        DirectHandle::from_handle(Self::open_handle_script_source(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_array_buffer_view(that: Ptr<ArrayBufferView>) -> DirectHandle<JSArrayBufferView> {
        DirectHandle::from_handle(Self::open_handle_array_buffer_view(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_map(that: Ptr<Map>) -> DirectHandle<JSMap> {
        DirectHandle::from_handle(Self::open_handle_map(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_proxy(that: Ptr<Proxy>) -> DirectHandle<JSProxy> {
        DirectHandle::from_handle(Self::open_handle_proxy(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_uint8_array(that: Ptr<Uint8Array>) -> DirectHandle<JSTypedArray> {
        DirectHandle::from_handle(Self::open_handle_uint8_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_module_request(
        that: Ptr<ModuleRequest>,
    ) -> DirectHandle<source_text_module::ModuleRequest> {
        DirectHandle::from_handle(Self::open_handle_module_request(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_promise(that: Ptr<Promise>) -> DirectHandle<JSPromise> {
        DirectHandle::from_handle(Self::open_handle_promise(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_symbol(that: Ptr<v8_primitive::Symbol>) -> DirectHandle<Symbol> {
        DirectHandle::from_handle(Self::open_handle_symbol(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_float64_array(that: Ptr<Float64Array>) -> DirectHandle<JSTypedArray> {
        DirectHandle::from_handle(Self::open_handle_float64_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_message(that: Ptr<Message>) -> DirectHandle<JSMessageObject> {
        DirectHandle::from_handle(Self::open_handle_message(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_unbound_script(that: Ptr<UnboundScript>) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::from_handle(Self::open_handle_unbound_script(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_array(that: Ptr<Array>) -> DirectHandle<JSArray> {
        DirectHandle::from_handle(Self::open_handle_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_int8_array(that: Ptr<Int8Array>) -> DirectHandle<JSTypedArray> {
        DirectHandle::from_handle(Self::open_handle_int8_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_array_buffer_base(that: Ptr<ArrayBufferBase>) -> DirectHandle<JSArrayBuffer> {
        DirectHandle::from_handle(Self::open_handle_array_buffer_base(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_object(that: Ptr<v8_object::Object>) -> DirectHandle<JSReceiver> {
        DirectHandle::from_handle(Self::open_handle_object(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_primitive(that: Ptr<Primitive>) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle(Self::open_handle_primitive(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_context(that: Ptr<Context>) -> DirectHandle<NativeContext> {
        DirectHandle::from_handle(Self::open_handle_context(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_object_template(that: Ptr<ObjectTemplate>) -> DirectHandle<ObjectTemplateInfo> {
        DirectHandle::from_handle(Self::open_handle_object_template(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_string(that: Ptr<v8_primitive::String>) -> DirectHandle<String> {
        DirectHandle::from_handle(Self::open_handle_ptr(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_shared_array_buffer(that: Ptr<SharedArrayBuffer>) -> DirectHandle<JSArrayBuffer> {
        DirectHandle::from_handle(Self::open_handle_shared_array_buffer(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_uint32_array(that: Ptr<Uint32Array>) -> DirectHandle<JSTypedArray> {
        DirectHandle::from_handle(Self::open_handle_uint32_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_accessor_pair(that: Ptr<AccessorPair>) -> DirectHandle<struct_::AccessorPair> {
        DirectHandle::from_handle(Self::open_handle_accessor_pair(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_uint8_clamped_array(that: Ptr<Uint8ClampedArray>) -> DirectHandle<JSTypedArray> {
        DirectHandle::from_handle(Self::open_handle_uint8_clamped_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_function(that: Ptr<Function>) -> DirectHandle<JSReceiver> {
        DirectHandle::from_handle(Self::open_handle_function(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_primitive_array(that: Ptr<PrimitiveArray>) -> DirectHandle<FixedArray> {
        DirectHandle::from_handle(Self::open_handle_primitive_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_cpp_heap_external(
        that: Ptr<CppHeapExternal>,
    ) -> DirectHandle<CppHeapExternalObject> {
        DirectHandle::from_handle(Self::open_handle_cpp_heap_external(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_external(that: Ptr<External>) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle(Self::open_handle_external(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_compile_hints_collector(that: Ptr<CompileHintsCollector>) -> DirectHandle<Script> {
        DirectHandle::from_handle(Self::open_handle_compile_hints_collector(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_function_template(
        that: Ptr<FunctionTemplate>,
    ) -> DirectHandle<FunctionTemplateInfo> {
        DirectHandle::from_handle(Self::open_handle_function_template(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_script_2(that: Ptr<debug_interface::Script>) -> DirectHandle<Script> {
        DirectHandle::from_handle(Self::open_handle_script_2(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_typed_array(that: Ptr<TypedArray>) -> DirectHandle<JSTypedArray> {
        DirectHandle::from_handle(Self::open_handle_typed_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_data_view(that: Ptr<DataView>) -> DirectHandle<JSDataViewOrRabGsabDataView> {
        DirectHandle::from_handle(Self::open_handle_data_view(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_stack_frame(that: Ptr<StackFrame>) -> DirectHandle<StackFrameInfo> {
        DirectHandle::from_handle(Self::open_handle_stack_frame(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_float32_array(that: Ptr<Float32Array>) -> DirectHandle<JSTypedArray> {
        DirectHandle::from_handle(Self::open_handle_float32_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_generator_object(that: Ptr<GeneratorObject>) -> DirectHandle<JSGeneratorObject> {
        DirectHandle::from_handle(Self::open_handle_generator_object(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_bigint(that: Ptr<v8_primitive::BigInt>) -> DirectHandle<BigInt> {
        DirectHandle::from_handle(Self::open_handle_bigint(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_uint16_array(that: Ptr<Uint16Array>) -> DirectHandle<JSTypedArray> {
        DirectHandle::from_handle(Self::open_handle_uint16_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_data(that: Ptr<Data>) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle(Self::open_handle_data(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_set(that: Ptr<Set>) -> DirectHandle<JSSet> {
        DirectHandle::from_handle(Self::open_handle_set(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_ephemeron_table(that: Ptr<EphemeronTable>) -> DirectHandle<EphemeronHashTable> {
        DirectHandle::from_handle(Self::open_handle_ephemeron_table(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_int16_array(that: Ptr<Int16Array>) -> DirectHandle<JSTypedArray> {
        DirectHandle::from_handle(Self::open_handle_int16_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_signature(that: Ptr<Signature>) -> DirectHandle<FunctionTemplateInfo> {
        DirectHandle::from_handle(Self::open_handle_signature(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_template(that: Ptr<Template>) -> DirectHandle<TemplateInfoWithProperties> {
        DirectHandle::from_handle(Self::open_handle_template(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_wasm_memory_object(
        that: Ptr<v8_wasm::WasmMemoryObject>,
    ) -> DirectHandle<WasmMemoryObject> {
        DirectHandle::from_handle(Self::open_handle_wasm_memory_object(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_fixed_array(that: Ptr<v8_data::FixedArray>) -> DirectHandle<FixedArray> {
        DirectHandle::from_handle(Self::open_handle_fixed_array(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_script(that: Ptr<v8_script::Script>) -> DirectHandle<JSFunction> {
        DirectHandle::from_handle(Self::open_handle_script(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_script_or_module(
        that: Ptr<ScriptOrModule>,
    ) -> DirectHandle<module::ScriptOrModule> {
        DirectHandle::from_handle(Self::open_handle_script_or_module(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_array_buffer(that: Ptr<ArrayBuffer>) -> DirectHandle<JSArrayBuffer> {
        DirectHandle::from_handle(Self::open_handle_array_buffer(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_stack_trace(that: Ptr<StackTrace>) -> DirectHandle<StackTraceInfo> {
        DirectHandle::from_handle(Self::open_handle_stack_trace(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_unbound_module_script(
        that: Ptr<UnboundModuleScript>,
    ) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::from_handle(Self::open_handle_unbound_module_script(that))
    }

    #[inline]
    pub unsafe fn open_direct_handle_int32_array(that: Ptr<Int32Array>) -> DirectHandle<JSTypedArray> {
        DirectHandle::from_handle(Self::open_handle_int32_array(that))
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_regexp(that: Ptr<RegExp>) -> Handle_2<JSRegExp> { Handle_2::with_location(that.cast()) }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_module(that: Ptr<v8_script::Module>) -> Handle_2<Module> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_name(that: Ptr<v8_primitive::Name>) -> Handle_2<Name> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_number(that: Ptr<v8_primitive::Number>) -> Handle<Number> {
        Handle::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_dictionary_template(that: Ptr<DictionaryTemplate>) -> Handle_2<DictionaryTemplateInfo> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_script_source(that: Ptr<ScriptSource>) -> Handle_2<HeapObject> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_array_buffer_view(that: Ptr<ArrayBufferView>) -> Handle_2<JSArrayBufferView> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_map(that: Ptr<Map>) -> Handle_2<JSMap> { Handle_2::with_location(that.cast()) }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_proxy(that: Ptr<Proxy>) -> Handle_2<JSProxy> { Handle_2::with_location(that.cast()) }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_uint8_array(that: Ptr<Uint8Array>) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_module_request(that: Ptr<ModuleRequest>) -> Handle_2<source_text_module::ModuleRequest> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_promise(that: Ptr<Promise>) -> Handle_2<JSPromise> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_symbol(that: Ptr<v8_primitive::Symbol>) -> Handle_2<Symbol> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_float64_array(that: Ptr<Float64Array>) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_message(that: Ptr<Message>) -> Handle_2<JSMessageObject> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_unbound_script(that: Ptr<UnboundScript>) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_array(that: Ptr<Array>) -> Handle_2<JSArray> { Handle_2::with_location(that.cast()) }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_int8_array(that: Ptr<Int8Array>) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_array_buffer_base(that: Ptr<ArrayBufferBase>) -> Handle_2<JSArrayBuffer> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_object(that: Ptr<v8_object::Object>) -> Handle_2<JSReceiver> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_primitive(that: Ptr<Primitive>) -> Handle<Object> { Handle::with_location(that.cast()) }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_context(that: Ptr<Context>) -> Handle_2<NativeContext> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_object_template(that: Ptr<ObjectTemplate>) -> Handle_2<ObjectTemplateInfo> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_ptr(that: Ptr<v8_primitive::String>) -> Handle_2<String> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_shared_array_buffer(that: Ptr<SharedArrayBuffer>) -> Handle_2<JSArrayBuffer> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_uint32_array(that: Ptr<Uint32Array>) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_accessor_pair(that: Ptr<AccessorPair>) -> Handle_2<struct_::AccessorPair> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_uint8_clamped_array(that: Ptr<Uint8ClampedArray>) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_function(that: Ptr<Function>) -> Handle_2<JSReceiver> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_primitive_array(that: Ptr<PrimitiveArray>) -> Handle_2<FixedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_cpp_heap_external(that: Ptr<CppHeapExternal>) -> Handle_2<CppHeapExternalObject> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_external(that: Ptr<External>) -> Handle<Object> { Handle::with_location(that.cast()) }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_compile_hints_collector(that: Ptr<CompileHintsCollector>) -> Handle_2<Script> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_function_template(that: Ptr<FunctionTemplate>) -> Handle_2<FunctionTemplateInfo> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_script_2(that: Ptr<debug_interface::Script>) -> Handle_2<Script> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_typed_array(that: Ptr<TypedArray>) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_data_view(that: Ptr<DataView>) -> Handle_2<JSDataViewOrRabGsabDataView> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_stack_frame(that: Ptr<StackFrame>) -> Handle_2<StackFrameInfo> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_float32_array(that: Ptr<Float32Array>) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_generator_object(that: Ptr<GeneratorObject>) -> Handle_2<JSGeneratorObject> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_bigint(that: Ptr<v8_primitive::BigInt>) -> Handle_2<BigInt> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_uint16_array(that: Ptr<Uint16Array>) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_data(that: Ptr<Data>) -> Handle<Object> { Handle::with_location(that.cast()) }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_set(that: Ptr<Set>) -> Handle_2<JSSet> { Handle_2::with_location(that.cast()) }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_ephemeron_table(that: Ptr<EphemeronTable>) -> Handle_2<EphemeronHashTable> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_int16_array(that: Ptr<Int16Array>) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_signature(that: Ptr<Signature>) -> Handle_2<FunctionTemplateInfo> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_template(that: Ptr<Template>) -> Handle_2<TemplateInfoWithProperties> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_wasm_memory_object(that: Ptr<v8_wasm::WasmMemoryObject>) -> Handle_2<WasmMemoryObject> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_fixed_array(that: Ptr<v8_data::FixedArray>) -> Handle_2<FixedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_script(that: Ptr<v8_script::Script>) -> Handle_2<JSFunction> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_script_or_module(that: Ptr<ScriptOrModule>) -> Handle_2<module::ScriptOrModule> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_array_buffer(that: Ptr<ArrayBuffer>) -> Handle_2<JSArrayBuffer> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_stack_trace(that: Ptr<StackTrace>) -> Handle_2<StackTraceInfo> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_unbound_module_script(that: Ptr<UnboundModuleScript>) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    // DCHECK(allow_empty_handle || !i::ValueHelper::is_empty(that));
    // DCHECK(i::ValueHelper::is_empty(that) || Is##To(i::Tagged<i::Object>(i::ValueHelper::value_as_address(that))));
    pub unsafe fn open_handle_int32_array(that: Ptr<Int32Array>) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(that.cast())
    }

    #[inline]
    pub unsafe fn open_indirect_handle_object(that: Ptr<v8_object::Object>) -> Handle_2<JSReceiver> {
        Self::open_handle_object(that)
    }

    #[inline]
    pub unsafe fn open_indirect_handle_context(that: Ptr<Context>) -> Handle_2<NativeContext> {
        Self::open_handle_context(that)
    }

    #[inline]
    pub unsafe fn open_indirect_handle_string(that: Ptr<v8_primitive::String>) -> Handle_2<String> {
        Self::open_handle_ptr(that)
    }

    #[inline]
    pub unsafe fn open_indirect_handle_function(that: Ptr<Function>) -> Handle_2<JSReceiver> {
        Self::open_handle_function(that)
    }

    #[inline]
    pub unsafe fn open_indirect_handle(that: Ptr<Data>) -> Handle<Object> { Self::open_handle_data(that) }

    #[inline]
    pub unsafe fn open_indirect_handle_array_buffer(that: Ptr<ArrayBuffer>) -> Handle_2<JSArrayBuffer> {
        Self::open_handle_array_buffer(that)
    }
}

rt::forward!(Utils as test_api_typed_array::OpenDirectHandle<Uint8Array>: open_direct_handle(that: Ptr<Uint8Array>) -> DirectHandle<JSTypedArray> = Self::open_direct_handle_uint8_array);
rt::forward!(Utils as OpenDirectHandle<v8_object::Object, JSReceiver, Handle_2<JSReceiver>>: open_direct_handle(that: Ptr<v8_object::Object>) -> DirectHandle<JSReceiver> = Self::open_direct_handle_object);
rt::forward!(Utils as test_api_typed_array::OpenDirectHandle<Uint8ClampedArray>: open_direct_handle(that: Ptr<Uint8ClampedArray>) -> DirectHandle<JSTypedArray> = Self::open_direct_handle_uint8_clamped_array);
rt::forward!(Utils as deserialize_unittest::OpenDirectHandle<Function, JSReceiver>: open_direct_handle(that: Ptr<Function>) -> DirectHandle<JSReceiver> = Self::open_direct_handle_function);
rt::forward!(Utils as OpenDirectHandle<Data, Object, Handle<Object>>: open_direct_handle(that: Ptr<Data>) -> DirectHandle<Object, Handle<Object>> = Self::open_direct_handle_data);
rt::forward!(Utils as deserialize_unittest::OpenDirectHandle<v8_script::Script, JSFunction>: open_direct_handle(that: Ptr<v8_script::Script>) -> DirectHandle<JSFunction> = Self::open_direct_handle_script);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallDepthScope<const DO_CALLBACK: bool> {
    pub isolate: Ptr<Isolate>,
    pub saved_context: Handle_2<contexts::Context>,
    pub previous_stack_height: usize,
}

impl CallDepthScope<false> {
    #[inline]
    pub unsafe fn construct_with_context(&self, isolate: Ptr<Isolate>, context: Local<Context>) {
        self.m().isolate = isolate;
        self.m().saved_context = Handle_2::with_object(isolate.context(), self.isolate);
        self.isolate.thread_local_top_mut().increment_call_depth_call_depth_scope_no_clear_exception(self.p());
        let env = Utils::open_direct_handle_context(context.deref()).deref();
        isolate.set_context(Tagged::from_tagged(env));
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().saved_context = Handle_2::<contexts::Context>::new();
        self.isolate.thread_local_top_mut().increment_call_depth_call_depth_scope_no_clear_exception(self.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate.thread_local_top_mut().decrement_call_depth(self.p());
        // Clear the exception when exiting V8 to avoid memory leaks.
        // Also clear termination exceptions iff there's no TryCatch handler.
        // TODO(verwaest): Drop this once we propagate exceptions to external
        // TryCatch on Throw. This should be debug-only.
        if self.isolate.thread_local_top_mut().call_depth_is_zero()
            && (self.isolate.thread_local_top_mut().try_catch_handler.is_null()
                || !self.isolate.is_execution_terminating())
        {
            self.isolate.clear_internal_exception();
        }
        //
        //     DCHECK(CheckKeptObjectsClearedAfterMicrotaskCheckpoint(isolate->native_context()->microtask_queue(isolate)));
        if !self.saved_context.base.is_null() {
            self.isolate.set_context(self.saved_context.deref());
        }
    }
}

impl CallDepthScope<true> {
    #[inline]
    pub unsafe fn construct_with_context(&self, isolate: Ptr<Isolate>, context: Local<Context>) {
        self.m().isolate = isolate;
        self.m().saved_context = Handle_2::with_object(isolate.context(), self.isolate);
        self.isolate.thread_local_top_mut().increment_call_depth_call_depth_scope_clear_exception(self.p());
        let env = Utils::open_direct_handle_context(context.deref()).deref();
        isolate.set_context(Tagged::from_tagged(env));
        self.isolate.fire_before_call_entered_callback();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate.thread_local_top_mut().decrement_call_depth(self.p());
        // Clear the exception when exiting V8 to avoid memory leaks.
        // Also clear termination exceptions iff there's no TryCatch handler.
        // TODO(verwaest): Drop this once we propagate exceptions to external
        // TryCatch on Throw. This should be debug-only.
        if self.isolate.thread_local_top_mut().call_depth_is_zero()
            && (self.isolate.thread_local_top_mut().try_catch_handler.is_null()
                || !self.isolate.is_execution_terminating())
        {
            self.isolate.clear_internal_exception();
        }
        let microtask_queue =
            self.isolate.native_context().microtask_queue_with_isolate(IsolateForPointerCompression::new(self.isolate));
        self.isolate.fire_call_completed_callback(microtask_queue);
        //
        //     DCHECK(CheckKeptObjectsClearedAfterMicrotaskCheckpoint(isolate->native_context()->microtask_queue(isolate)));
        if !self.saved_context.base.is_null() {
            self.isolate.set_context(self.saved_context.deref());
        }
    }
}

impl rt::Destroy for CallDepthScope<false> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallDepthScope<false>) { CallDepthScope::<false>::destroy(&*this) }
}

impl rt::Destroy for CallDepthScope<true> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallDepthScope<true>) { CallDepthScope::<true>::destroy(&*this) }
}

rt::forward!(CallDepthScope<false> as Construct: construct(&self, isolate: Ptr<Isolate>, context: Local<Context>) = Self::construct_with_context);
rt::forward!(CallDepthScope<true> as Construct: construct(&self, isolate: Ptr<Isolate>, context: Local<Context>) = Self::construct_with_context);
rt::forward!(CallDepthScope<false> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(CallDepthScope<true> as Destroy: destroy(&self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalEscapableScope {
    pub base: EscapableHandleScopeBase,
}

rt::derives!(InternalEscapableScope, base: EscapableHandleScopeBase);

impl InternalEscapableScope {
    #[inline]
    pub unsafe fn destroy(&self) { EscapableHandleScopeBase::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) { EscapableHandleScopeBase::construct(self, isolate.cast()); }

    /// Pushes the value into the previous scope and returns a handle to it.
    /// Cannot be called twice.
    #[inline(always)]
    // DCHECK(!value.is_empty());
    pub unsafe fn escape<T: Copy>(&self, value: Local<T>) -> Local<T> {
        Local::from_slot(self.escape_slot(*value.base.slot_mut()))
    }

    #[inline(always)]
    pub unsafe fn escape_maybe<T: Copy>(&self, maybe_value: MaybeLocal<T>) -> MaybeLocal<T> {
        let mut value = Local::<T>::new();
        if !maybe_value.to_local(value.p()) {
            return maybe_value;
        }
        MaybeLocal::from_local(self.escape(value))
    }
}

impl rt::Destroy for InternalEscapableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalEscapableScope) { InternalEscapableScope::destroy(&*this) }
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

/// Most API methods should use one of the following three classes:
/// EnterV8Scope, EnterV8ScopeNoScriptScope, EnterV8NoScriptNoExceptionScope
///
/// The latter two assume that no script is executed, and no exceptions are
/// scheduled in addition (respectively). Creating an exception and
/// removing it before returning is ok.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnterV8InternalScope<HandleScopeClass, const DO_CALLBACK: bool> {
    pub handle_scope: HandleScopeClass,
    pub call_depth_scope: CallDepthScope<DO_CALLBACK>,
    pub vm_state: VMState<{ StateTag::OTHER as u16 }>,
}

impl<const DO_CALLBACK: bool> EnterV8InternalScope<InternalEscapableScope, DO_CALLBACK> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        CallDepthScope<DO_CALLBACK>: Destroy,
    {
        self.vm_state.destroy();
        <CallDepthScope<DO_CALLBACK> as Destroy>::destroy(&self.call_depth_scope);
        self.handle_scope.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_context(
        &self,
        i_isolate: Ptr<Isolate>,
        context: Local<Context>,
        rcc_id: RuntimeCallCounterId,
    ) where
        CallDepthScope<DO_CALLBACK>: Construct,
    {
        self.handle_scope.construct(i_isolate);
        <CallDepthScope<DO_CALLBACK> as Construct>::construct(&self.call_depth_scope, i_isolate, context);
        self.m().vm_state = VMState::<{ StateTag::OTHER as u16 }>::new(i_isolate);
        // DCHECK(!i_isolate->is_execution_terminating());
        // DCHECK_EQ(i_isolate, i::Isolate::try_get_current());
    }

    #[inline(always)]
    pub unsafe fn escape<T: Copy>(&self, value: Local<T>) -> Local<T> { self.handle_scope.escape(value) }

    #[inline(always)]
    pub unsafe fn escape_maybe<T: Copy>(&self, value: MaybeLocal<T>) -> MaybeLocal<T> {
        self.handle_scope.escape_maybe(value)
    }

    /// Same as above, but also converts `MaybeHandle` to `MaybeLocal` with type
    /// inference via `Utils::ToMaybeLocal`.
    #[inline(always)]
    pub unsafe fn escape_maybe_value<From: Copy, T: Copy, U: Copy>(&self, value: From) -> MaybeLocal<T>
    where
        Utils: ToMaybeLocal<From, T, U>,
    {
        self.handle_scope.escape_maybe(<Utils as ToMaybeLocal<From, T, U>>::to_maybe_local(value))
    }
}

impl<const DO_CALLBACK: bool> EnterV8InternalScope<HandleScope, DO_CALLBACK> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        CallDepthScope<DO_CALLBACK>: Destroy,
    {
        self.vm_state.destroy();
        <CallDepthScope<DO_CALLBACK> as Destroy>::destroy(&self.call_depth_scope);
        self.handle_scope.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_context(
        &self,
        i_isolate: Ptr<Isolate>,
        context: Local<Context>,
        rcc_id: RuntimeCallCounterId,
    ) where
        CallDepthScope<DO_CALLBACK>: Construct,
    {
        self.m().handle_scope = HandleScope::new(i_isolate);
        <CallDepthScope<DO_CALLBACK> as Construct>::construct(&self.call_depth_scope, i_isolate, context);
        self.m().vm_state = VMState::<{ StateTag::OTHER as u16 }>::new(i_isolate);
        // DCHECK(!i_isolate->is_execution_terminating());
        // DCHECK_EQ(i_isolate, i::Isolate::try_get_current());
    }
}

impl<const DO_CALLBACK: bool> Destroy_2 for EnterV8InternalScope<InternalEscapableScope, DO_CALLBACK>
where
    CallDepthScope<DO_CALLBACK>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { EnterV8InternalScope::<InternalEscapableScope, DO_CALLBACK>::destroy(self) }
}

impl<const DO_CALLBACK: bool> Destroy_2 for EnterV8InternalScope<HandleScope, DO_CALLBACK>
where
    CallDepthScope<DO_CALLBACK>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { EnterV8InternalScope::<HandleScope, DO_CALLBACK>::destroy(self) }
}

impl EnterV8InternalScope<HandleScope, false> {
    #[inline]
    pub unsafe fn construct(&self, i_isolate: Ptr<Isolate>, rcc_id: RuntimeCallCounterId) {
        self.m().handle_scope = HandleScope::new(i_isolate);
        self.call_depth_scope.construct(i_isolate);
        self.m().vm_state = VMState::<{ StateTag::OTHER as u16 }>::new(i_isolate);
        // DCHECK(!i_isolate->is_execution_terminating());
        // DCHECK_EQ(i_isolate, i::Isolate::try_get_current());
    }
}

pub trait Construct: Sized {
    unsafe fn construct(&self, isolate: Ptr<Isolate>, context: Local<Context>);
}

impl<const DO_CALLBACK: bool> ConstructWithIIsolate for EnterV8InternalScope<InternalEscapableScope, DO_CALLBACK>
where
    CallDepthScope<DO_CALLBACK>: Construct,
{
    #[inline(always)]
    unsafe fn construct(&self, i_isolate: Ptr<Isolate>, context: Local<Context>, rcc_id: RuntimeCallCounterId) {
        EnterV8InternalScope::<InternalEscapableScope, DO_CALLBACK>::construct_with_context(
            self, i_isolate, context, rcc_id,
        )
    }
}

impl<const DO_CALLBACK: bool> ConstructWithIIsolate for EnterV8InternalScope<HandleScope, DO_CALLBACK>
where
    CallDepthScope<DO_CALLBACK>: Construct,
{
    #[inline(always)]
    unsafe fn construct(&self, i_isolate: Ptr<Isolate>, context: Local<Context>, rcc_id: RuntimeCallCounterId) {
        EnterV8InternalScope::<HandleScope, DO_CALLBACK>::construct_with_context(self, i_isolate, context, rcc_id)
    }
}

pub trait ToMaybeLocal<T, U, V>: Sized {
    unsafe fn to_maybe_local(maybe_obj_in: T) -> MaybeLocal<U>;
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnterV8Scope<HandleScopeClass> {
    pub base: EnterV8InternalScope<HandleScopeClass, true>,
}

rt::derives!([HandleScopeClass: Copy] EnterV8Scope<HandleScopeClass>, base: EnterV8InternalScope<HandleScopeClass, true>);

impl<HandleScopeClass: Copy> EnterV8Scope<HandleScopeClass> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        EnterV8InternalScope<HandleScopeClass, true>: Destroy_2,
    {
        <EnterV8InternalScope<HandleScopeClass, true> as Destroy_2>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, args: Ptr<Isolate>, args_2: Local<Context>, args_3: RuntimeCallCounterId)
    where
        EnterV8InternalScope<HandleScopeClass, true>: ConstructWithIIsolate,
    {
        <EnterV8InternalScope<HandleScopeClass, true> as ConstructWithIIsolate>::construct(self, args, args_2, args_3);
    }
}

impl<HandleScopeClass: Copy> rt::Destroy for EnterV8Scope<HandleScopeClass>
where
    EnterV8InternalScope<HandleScopeClass, true>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut EnterV8Scope<HandleScopeClass>) { EnterV8Scope::<HandleScopeClass>::destroy(&*this) }
}

pub trait ConstructWithIIsolate: Sized {
    unsafe fn construct(&self, i_isolate: Ptr<Isolate>, context: Local<Context>, rcc_id: RuntimeCallCounterId);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnterV8NoScriptScope<HandleScopeClass> {
    pub base: EnterV8InternalScope<HandleScopeClass, false>,
}

rt::derives!([HandleScopeClass: Copy] EnterV8NoScriptScope<HandleScopeClass>, base: EnterV8InternalScope<HandleScopeClass, false>);

impl<HandleScopeClass: Copy> EnterV8NoScriptScope<HandleScopeClass> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        EnterV8InternalScope<HandleScopeClass, false>: Destroy_2,
    {
        <EnterV8InternalScope<HandleScopeClass, false> as Destroy_2>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, i_isolate: Ptr<Isolate>, args: Local<Context>, args_2: RuntimeCallCounterId)
    where
        EnterV8InternalScope<HandleScopeClass, false>: ConstructWithIIsolate,
    {
        <EnterV8InternalScope<HandleScopeClass, false> as ConstructWithIIsolate>::construct(
            self, i_isolate, args, args_2,
        );
        _ = DisallowJavascriptExecutionDebugOnly::new(i_isolate);
    }
}

impl EnterV8NoScriptScope<HandleScope> {
    #[inline]
    pub unsafe fn construct_runtime_call_counter_id(&self, i_isolate: Ptr<Isolate>, args: RuntimeCallCounterId) {
        EnterV8InternalScope::<HandleScope, false>::construct(self, i_isolate, args);
        _ = DisallowJavascriptExecutionDebugOnly::new(i_isolate);
    }
}

impl<HandleScopeClass: Copy> rt::Destroy for EnterV8NoScriptScope<HandleScopeClass>
where
    EnterV8InternalScope<HandleScopeClass, false>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut EnterV8NoScriptScope<HandleScopeClass>) {
        EnterV8NoScriptScope::<HandleScopeClass>::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnterV8NoScriptNoExceptionScope {
    pub vm_state: VMState<{ StateTag::OTHER as u16 }>,
}

impl EnterV8NoScriptNoExceptionScope {
    #[inline]
    pub unsafe fn destroy(&self) { self.vm_state.destroy(); }

    #[inline]
    pub unsafe fn new(i_isolate: Ptr<Isolate>) -> Self {
        let this = Self { vm_state: VMState::new(i_isolate) };
        _ = DisallowJavascriptExecutionDebugOnly::new(i_isolate);
        _ = DisallowExceptionsDebugOnly::new(i_isolate);
        this
    }
}

impl rt::Destroy for EnterV8NoScriptNoExceptionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnterV8NoScriptNoExceptionScope) { EnterV8NoScriptNoExceptionScope::destroy(&*this) }
}

/// TODO(clemensb): Make this the basis of all the other EnterV8* scopes?
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnterV8BasicScope {
    pub vm_state: VMState<{ StateTag::OTHER as u16 }>,
}

impl EnterV8BasicScope {
    #[inline]
    pub unsafe fn destroy(&self) { self.vm_state.destroy(); }

    #[inline]
    pub unsafe fn new(i_isolate: Ptr<Isolate>) -> Self {
        // Embedders should never enter V8 after terminating it.
        // DCHECK_IMPLIES(i::v8_flags.strict_termination_checks, !i_isolate->is_execution_terminating());
        Self { vm_state: VMState::new(i_isolate) }
    }
}

impl rt::Destroy for EnterV8BasicScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnterV8BasicScope) { EnterV8BasicScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareForExecutionScope {
    pub base: EnterV8InternalScope<InternalEscapableScope, false>,
    pub i_isolate: Ptr<Isolate>,
}

rt::derives!(PrepareForExecutionScope, base: EnterV8InternalScope<InternalEscapableScope, false>);

impl PrepareForExecutionScope {
    #[inline]
    pub unsafe fn destroy(&self) { EnterV8InternalScope::<InternalEscapableScope, false>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, context: Local<Context>, rcc_id: RuntimeCallCounterId) {
        self.construct_with_i_isolate(Isolate::Current(), context, rcc_id);
    }

    #[inline]
    pub unsafe fn construct_with_i_isolate(
        &self,
        i_isolate: Ptr<Isolate>,
        context: Local<Context>,
        rcc_id: RuntimeCallCounterId,
    ) {
        EnterV8InternalScope::<InternalEscapableScope, false>::construct_with_context(
            self,
            Self::clear_internal_exception(i_isolate),
            context,
            rcc_id,
        );
        self.m().i_isolate = i_isolate;
    }

    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<Isolate> { self.i_isolate }

    #[inline]
    pub unsafe fn clear_internal_exception(i_isolate: Ptr<Isolate>) -> Ptr<Isolate> {
        i_isolate.clear_internal_exception();
        i_isolate
    }
}

impl rt::Destroy for PrepareForExecutionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareForExecutionScope) { PrepareForExecutionScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareForDebugInterfaceExecutionScope {
    pub handle_scope: InternalEscapableScope,
    pub call_depth_scope: CallDepthScope<false>,
    pub vm_state: VMState<{ StateTag::OTHER as u16 }>,
}

impl PrepareForDebugInterfaceExecutionScope {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.vm_state.destroy();
        self.call_depth_scope.destroy();
        self.handle_scope.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, i_isolate: Ptr<Isolate>, context: Local<Context>) {
        self.handle_scope.construct(i_isolate);
        self.call_depth_scope.construct_with_context(i_isolate, context);
        self.m().vm_state = VMState::<{ StateTag::OTHER as u16 }>::new(i_isolate);
        rt::dcheck!(!i_isolate.is_execution_terminating());
        rt::dcheck!(i_isolate == Isolate::try_get_current());
    }

    #[inline(always)]
    pub unsafe fn escape(&self, value: Local<UnboundScript>) -> Local<UnboundScript> { self.handle_scope.escape(value) }

    #[inline(always)]
    pub unsafe fn escape_maybe(&self, value: MaybeLocal<Value>) -> MaybeLocal<Value> {
        self.handle_scope.escape_maybe(value)
    }
}

impl rt::Destroy for PrepareForDebugInterfaceExecutionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareForDebugInterfaceExecutionScope) {
        PrepareForDebugInterfaceExecutionScope::destroy(&*this)
    }
}

pub unsafe fn copy_smi_elements_to_typed_buffer<T: Copy>(dst: Ptr<T>, length: u32, elements: Tagged<FixedArray>)
where
    f64: ConvertDouble<T>,
{
    for i in 0..length {
        let value = Object::number_value_smi(cast::<Smi, Object, _, _>(elements.get(i)));
        // TODO(mslekova): Avoid converting back-and-forth when possible, e.g
        // avoid int->double->int conversions to boost performance.
        *dst.offset(i as isize).m() = <f64 as ConvertDouble<T>>::convert_double(value);
    }
}

pub trait ConvertDouble<T>: Sized {
    unsafe fn convert_double(d: f64) -> T;
}

pub unsafe fn copy_double_elements_to_typed_buffer<T: Copy>(
    dst: Ptr<T>,
    length: u32,
    elements: Tagged<FixedDoubleArray>,
) where
    f64: ConvertDouble<T>,
{
    for i in 0..length {
        let value = elements.get_scalar(i);
        // TODO(mslekova): There are certain cases, e.g. double->double, in which
        // we could do a memcpy directly.
        *dst.offset(i as isize).m() = <f64 as ConvertDouble<T>>::convert_double(value);
    }
}

pub unsafe fn copy_and_convert_array_to_cpp_buffer<T: Copy>(src: Local<Array>, dst: Ptr<T>, max_length: u32) -> bool
where
    f64: ConvertDouble<T>,
{
    let length = src.length();
    if length == 0 {
        // Early return here to avoid a cast error below, as the EmptyFixedArray
        // cannot be cast to a FixedDoubleArray.
        return true;
    }
    if length > max_length {
        return false;
    }
    let obj = Utils::open_direct_handle_array(src.deref()).deref();
    if Object::iteration_has_observable_effects(TaggedObject::from_tagged_impl(obj.base.base)) {
        // The array has a custom iterator.
        return false;
    }
    let elements = obj.elements();
    match obj.get_elements_kind() {
        ElementsKind::PACKED_SMI_ELEMENTS => {
            copy_smi_elements_to_typed_buffer(dst, length, cast::<FixedArray, FixedArrayBase, _, _>(elements));
            true
        }
        ElementsKind::PACKED_DOUBLE_ELEMENTS => {
            copy_double_elements_to_typed_buffer(dst, length, cast::<FixedDoubleArray, FixedArrayBase, _, _>(elements));
            true
        }
        _ => false,
    }
}

pub unsafe fn to_external_pointer_tag(api_tag: u16) -> ExternalPointerTag {
    let tag_value = FIRST_EMBEDDER_DATA_TAG.wrapping_add(api_tag);
    Utils::api_check(
        tag_value as i32 <= LAST_EMBEDDER_DATA_TAG as i32,
        c"ToExternalPointerTag".p(),
        c"The provided tag is outside the allowed range".p(),
    );
    tag_value
}

#[cfg(not(feature = "libv8.so"))]
pub static G_OOM_ERROR_CALLBACK: rt::Global<Option<unsafe fn(*const i8, *const OOMDetails)>> = rt::Global::new(None);

pub unsafe fn get_script_origin_for_script(i_isolate: Ptr<Isolate>, script: DirectHandle<Script>) -> ScriptOrigin {
    let script_name =
        DirectHandle::<Object, Handle<Object>>::with_object_object(script.get_name_or_source_url(), i_isolate);
    let source_map_url =
        DirectHandle::<Object, Handle<Object>>::with_object_object(script.source_mapping_url(), i_isolate);
    let host_defined_options = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(script.host_defined_options().base.base),
        i_isolate,
    );
    let options = script.origin_options();
    let is_wasm = matches!(script.type_(), ScriptType::Wasm);
    rt::local!(
        origin = ScriptOrigin::construct(
            Utils::to_local_object(script_name),
            script.line_offset(),
            script.column_offset(),
            options.is_shared_cross_origin(),
            script.id(),
            Utils::to_local_object(source_map_url),
            options.is_opaque(),
            is_wasm,
            options.is_module(),
            Local::<Data>::from_local_value(Utils::to_local_object(host_defined_options))
        )
    );
    *origin
}

impl V8 {
    // --- E x c e p t i o n   B e h a v i o r ---

    /// Report process out of memory. Implementation found in api.cc.
    /// This function will not return, but will terminate the execution.
    /// IMPORTANT: Update the Google-internal crash processer if this signature
    /// changes to be able to extract detailed v8::internal::HeapStats on OOM.
    /// When V8 cannot allocate memory fatal_process_out_of_memory is called. The default
    /// OOM error handler is called and execution is stopped.
    pub unsafe fn fatal_process_out_of_memory(
        mut i_isolate: Ptr<Isolate>,
        location: Ptr<i8>,
        details: Ptr<OOMDetails>,
    ) -> ! {
        rt::local!(heap_stats = HeapStats::construct());
        if i_isolate.is_null() {
            i_isolate = Isolate::try_get_current();
        }
        if i_isolate.is_null() {
            // If the Isolate is not available for the current thread we cannot retrieve
            // memory information from the Isolate. Write easy-to-recognize values on
            // the stack.
            rt::memset_inline(heap_stats.cast::<rt::c_void>(), 0xBADC0DEi32, size_of::<HeapStats>());
            // Give the embedder a chance to handle the condition. If it doesn't,
            // just crash.
            if (*G_OOM_ERROR_CALLBACK.p()).is_some() {
                rt::known(*G_OOM_ERROR_CALLBACK.p())(location.raw(), details.raw());
            }
            fatal_oom(OOMType::Process, location);
        }
        rt::memset_inline(
            heap_stats.last_few_messages.p().cast::<rt::c_void>(),
            0i32,
            (Heap::TRACE_RING_BUFFER_SIZE + 1) as usize,
        );
        if i_isolate.heap_mut().has_been_set_up() {
            i_isolate.heap_mut().record_stats(heap_stats);
            i_isolate.heap_mut().report_stats_as_crash_keys(heap_stats);
            if i_isolate.thread_id().eq(ThreadId::current()) {
                i_isolate.report_stack_as_crash_key();
            }
            if !V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
                let mut first_newline = strchr(heap_stats.last_few_messages.p().cast(), b'\n' as i32);
                if first_newline.is_null() || *first_newline.add(1) == 0 {
                    first_newline = heap_stats.last_few_messages.p().cast();
                }
                OS::print_error(c"\n<--- Last few GCs --->\n%s\n".p(), rt::va!(first_newline));
            }
        }
        Utils::report_oom_failure(i_isolate, location, details);
        if (*G_OOM_ERROR_CALLBACK.p()).is_some() {
            rt::known(*G_OOM_ERROR_CALLBACK.p())(location.raw(), details.raw());
        }
        // If the fatal error handler returns, we stop execution.
        fatal!(c"API fatal error handler returned after process out of memory")
    }
}

impl Utils {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(never)]
    pub unsafe fn report_api_failure(location: Ptr<i8>, message: Ptr<i8>) {
        let i_isolate = Isolate::try_get_current();
        let mut callback: Option<unsafe fn(*const i8, *const i8)> = None;
        if !i_isolate.is_null() {
            callback = i_isolate.exception_behavior();
        }
        if callback.is_none() {
            OS::print_error(c"\n#\n# Fatal error in %s\n# %s\n#\n\n".p(), rt::va!(location, message));
            OS::abort();
        } else {
            rt::known(callback)(location.raw(), message.raw());
        }
        i_isolate.signal_fatal_error();
    }

    pub unsafe fn report_oom_failure(i_isolate: Ptr<Isolate>, location: Ptr<i8>, details: Ptr<OOMDetails>) {
        let oom_callback = i_isolate.oom_behavior();
        if oom_callback.is_some() {
            rt::known(oom_callback)(location.raw(), details.raw(), i_isolate.oom_callback_data().raw());
        } else {
            // TODO(wfh): Remove this fallback once Blink is setting OOM handler. See
            // crbug.com/614440.
            let fatal_callback = i_isolate.exception_behavior();
            if fatal_callback.is_none() {
                let type_: OOMType = if details.is_heap_oom { OOMType::JavaScript } else { OOMType::Process };
                fatal_oom(type_, location);
            } else {
                rt::known(fatal_callback)(
                    location.raw(),
                    (if details.is_heap_oom {
                        c"Allocation failed - JavaScript heap out of memory".p()
                    } else {
                        c"Allocation failed - process out of memory".p()
                    })
                    .raw(),
                );
            }
        }
        i_isolate.signal_fatal_error();
    }
}

impl v8_initialization::V8 {
    /// Hand startup data to V8, in case the embedder has chosen to build
    /// V8 with external startup data.
    ///
    /// Note:
    /// - By default the startup data is linked into the V8 library, in which
    ///  case this function is not meaningful.
    /// - If this needs to be called, it needs to be called before V8
    ///  tries to make use of its built-ins.
    /// - To avoid unnecessary copies of data, V8 will point directly into the
    ///  given data blob, so pretty please keep it around until V8 exit.
    /// - Compression of the startup blob might be useful, but needs to
    ///  handled entirely on the embedders' side.
    /// - The call will abort if the data is invalid.
    pub unsafe fn set_snapshot_data_blob(snapshot_blob: Ptr<StartupData>) { V8::set_snapshot_blob(snapshot_blob); }
}

/// ArrayBufferAllocator to use when the sandbox is enabled in which case all
/// ArrayBuffer backing stores need to be allocated inside the sandbox.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferAllocator {
    pub base: v8_array_buffer::ArrayBufferAllocator,
    pub sandbox: Ptr<Sandbox>,
    pub allocator: Ptr<Allocator>,
}

rt::derives!(ArrayBufferAllocator, base: v8_array_buffer::ArrayBufferAllocator);

impl ArrayBufferAllocator {
    #[inline]
    pub unsafe fn destroy(&self) { v8_array_buffer::ArrayBufferAllocator::destroy(self); }

    #[inline]
    pub unsafe fn new(group: Ptr<IsolateGroup>) -> Self {
        let mut this = Self {
            base: v8_array_buffer::ArrayBufferAllocator::new(),
            sandbox: group.sandbox(),
            allocator: group.get_in_sandbox_allocator(),
        };
        this.vptr = Ptr::new(rt::table!(ARRAY_BUFFER_ALLOCATOR_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> { self.allocator.allocate(length) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> { self.allocate(length) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) { self.allocator.free(data); }

    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { self.sandbox.page_allocator() }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferAllocatorVtable {
    pub destroy: unsafe fn(*mut ArrayBufferAllocator),
    pub delete: unsafe fn(*mut ArrayBufferAllocator),
    pub allocate: unsafe fn(*mut ArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut ArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut ArrayBufferAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe fn(*const ArrayBufferAllocator) -> usize,
    pub get_page_allocator: unsafe fn(*mut ArrayBufferAllocator) -> *mut PageAllocator,
}

#[cfg(not(feature = "libv8.so"))]
pub static ARRAY_BUFFER_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<ArrayBufferAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ArrayBufferAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
            allocate_uninitialized: |p0, p1| unsafe { (*p0).allocate_uninitialized(p1).raw() },
            free: |p0, p1, p2| unsafe { (*p0).free(Ptr::new(p1), p2) },
            max_allocation_size: |p0| unsafe {
                Ptr::new(p0 as *mut v8_array_buffer::ArrayBufferAllocator).max_allocation_size()
            },
            get_page_allocator: |p0| unsafe {
                let p_ = (*p0).get_page_allocator();
                p_.raw()
            },
        },
    },));

impl SnapshotCreator {
    /// Initialize and enter an isolate, and set it up for serialization.
    /// The isolate is either created from scratch or from an existing snapshot.
    /// The caller keeps ownership of the argument snapshot.
    /// \param existing_blob existing snapshot from which to create this one.
    /// \param external_references a null-terminated array of external references
    ///       that must be equivalent to CreateParams::external_references.
    /// \param owns_isolate whether this SnapshotCreator should call
    ///       v8::Isolate::Dispose() during its destructor.
    pub unsafe fn construct_with_v8_isolate(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        external_references: Ptr<isize>,
        existing_snapshot: Ptr<StartupData>,
        owns_isolate: bool,
    ) {
        let p = rt::operator_new(size_of::<SnapshotCreatorImpl>()).cast::<SnapshotCreatorImpl>();
        p.construct_with_isolate_and_api_external_references(
            v8_isolate.cast(),
            external_references,
            existing_snapshot,
            owns_isolate,
        );
        self.m().impl_ = p;
    }

    /// Create and enter an isolate, and set it up for serialization.
    /// The isolate is either created from scratch or from an existing snapshot.
    /// The caller keeps ownership of the argument snapshot.
    /// \param existing_blob existing snapshot from which to create this one.
    /// \param external_references a null-terminated array of external references
    ///       that must be equivalent to CreateParams::external_references.
    pub unsafe fn construct_with_external_references(
        &self,
        external_references: Ptr<isize>,
        existing_snapshot: Ptr<StartupData>,
    ) {
        self.construct_with_v8_isolate(Ptr::null(), external_references, existing_snapshot, true);
    }

    /// Creates an Isolate for serialization and enters it. The creator fully owns
    /// the Isolate and will invoke `v8::Isolate::Dispose()` during destruction.
    ///
    /// \param params The parameters to initialize the Isolate for. Details:
    ///              - `params.external_references` are expected to be a
    ///                null-terminated array of external references.
    ///              - `params.existing_blob` is an optional snapshot blob from
    ///                which can be used to initialize the new blob.
    pub unsafe fn construct(&self, params: Ptr<CreateParams>) {
        let p = rt::operator_new(size_of::<SnapshotCreatorImpl>()).cast::<SnapshotCreatorImpl>();
        p.construct(params);
        self.m().impl_ = p;
    }

    /// Initializes an Isolate for serialization and enters it. The creator does
    /// not own the Isolate but merely initialize it properly.
    ///
    /// \param isolate The isolate that was allocated by `Isolate::Allocate()~.
    /// \param params The parameters to initialize the Isolate for. Details:
    ///              - `params.external_references` are expected to be a
    ///                null-terminated array of external references.
    ///              - `params.existing_blob` is an optional snapshot blob from
    ///                which can be used to initialize the new blob.
    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<v8_isolate::Isolate>, params: Ptr<CreateParams>) {
        let p = rt::operator_new(size_of::<SnapshotCreatorImpl>()).cast::<SnapshotCreatorImpl>();
        p.construct_with_isolate(isolate.cast(), params);
        self.m().impl_ = p;
    }

    /// Destroy the snapshot creator, and exit and dispose of the Isolate
    /// associated with it.
    pub unsafe fn destroy(&self) {
        rt::dcheck!(!self.impl_.is_null());
        if !self.impl_.is_null() {
            self.impl_.destroy();
            rt::operator_delete(self.impl_.cast::<rt::c_void>());
        }
    }

    /// \returns the isolate prepared by the snapshot creator.
    pub unsafe fn get_isolate(&self) -> Ptr<v8_isolate::Isolate> { self.impl_.isolate().cast() }

    /// Set the default context to be included in the snapshot blob.
    /// The snapshot will not contain the global proxy, and we expect one or a
    /// global object template to create one, to be provided upon deserialization.
    ///
    /// \param internal_fields_serializer An optional callback used to serialize
    /// internal pointer fields set by
    /// v8::Object::set_aligned_pointer_in_internal_field().
    ///
    /// \param context_data_serializer An optional callback used to serialize
    /// context embedder data set by
    /// v8::Context::set_aligned_pointer_in_embedder_data().
    ///
    /// \param api_wrapper_serializer An optional callback used to serialize API
    /// wrapper references set via `v8::Object::Wrap()`.
    pub unsafe fn set_default_context(
        &self,
        context: Local<Context>,
        internal_fields_serializer: SerializeInternalFieldsCallback,
        context_data_serializer: SerializeContextDataCallback,
        api_wrapper_serializer: SerializeAPIWrapperCallback,
    ) {
        self.impl_.set_default_context(
            Utils::open_direct_handle_context(context.deref()),
            SerializeEmbedderFieldsCallback::new(
                internal_fields_serializer,
                context_data_serializer,
                api_wrapper_serializer,
            ),
        );
    }

    /// Add additional context to be included in the snapshot blob.
    /// The snapshot will include the global proxy.
    ///
    /// \param internal_fields_serializer Similar to internal_fields_serializer
    /// in set_default_context() but only applies to the context being added.
    ///
    /// \param context_data_serializer Similar to context_data_serializer
    /// in set_default_context() but only applies to the context being added.
    ///
    /// \param api_wrapper_serializer Similar to api_wrapper_serializer
    /// in set_default_context() but only applies to the context being added.
    pub unsafe fn add_context(
        &self,
        context: Local<Context>,
        internal_fields_serializer: SerializeInternalFieldsCallback,
        context_data_serializer: SerializeContextDataCallback,
        api_wrapper_serializer: SerializeAPIWrapperCallback,
    ) -> usize {
        self.impl_.add_context(
            Utils::open_direct_handle_context(context.deref()),
            SerializeEmbedderFieldsCallback::new(
                internal_fields_serializer,
                context_data_serializer,
                api_wrapper_serializer,
            ),
        )
    }

    pub unsafe fn add_data_usize(&self, object: usize) -> usize { self.impl_.add_data(object) }

    pub unsafe fn add_data_context_usize(&self, context: Local<Context>, object: usize) -> usize {
        self.impl_.add_data_native_context(Utils::open_direct_handle_context(context.deref()), object)
    }

    /// Created a snapshot data blob.
    /// This must not be called from within a handle scope.
    /// \param function_code_handling whether to include compiled function code
    ///       in the snapshot.
    /// \returns { nullptr, 0 } on failure, and a startup snapshot on success. The
    ///       caller acquires ownership of the data array in the return value.
    pub unsafe fn create_blob(&self, function_code_handling: FunctionCodeHandling) -> StartupData {
        self.impl_.create_blob(function_code_handling, Snapshot::DEFAULT_SERIALIZER_FLAGS)
    }
}

impl StartupData {
    /// Whether the data created can be rehashed and and the hash seed can be
    /// recomputed when deserialized.
    /// Only valid for StartupData returned by SnapshotCreator::create_blob().
    // DCHECK(i::Snapshot::verify_checksum(this));
    pub unsafe fn can_be_rehashed(&self) -> bool { Snapshot::extract_rehashability(self.p()) }

    /// Allows embedders to verify whether the data is valid for the current
    /// V8 instance.
    pub unsafe fn is_valid(&self) -> bool { Snapshot::version_is_valid(self.p()) }
}

impl v8_initialization::V8 {
    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback to invoke in case of Dcheck failures.
    pub unsafe fn set_dcheck_error_handler(that: Option<unsafe fn(*const i8, i32, *const i8)>) {
        set_dcheck_function(that);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback to invoke in the case of CHECK failures or fatal
    /// errors. This is distinct from Isolate::set_fatal_error_handler, which
    /// is invoked in response to API usage failures.
    pub unsafe fn set_fatal_error_handler(that: Option<unsafe fn(*const i8, i32, *const i8)>) {
        set_fatal_function(that);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Enables the host application to provide a process-wide mechanism for
    /// allocating crash keys and setting/updating string values for them.
    /// Should be called before initializing any Isolate so that isolate and heap
    /// crash keys are recorded during Isolate initialization.
    ///
    /// Each call to `allocate` is expected to allocate a new crash key whose
    /// `CrashKey` handle remains valid for the lifetime of the process. V8 caches
    /// the returned handle when a crash key is updated multiple times. Both
    /// callbacks may be invoked concurrently from multiple Isolates/threads
    /// (V8 synchronizes concurrent `set` calls on the same `CrashKey`). Either
    /// both callbacks must be non-null, or both must be nullptr to unregister.
    pub unsafe fn set_crash_key_callbacks(
        allocate: Option<unsafe fn(*const i8, i32) -> *mut rt::c_void>,
        set: Option<unsafe fn(*mut rt::c_void, string_view)>,
    ) {
        V8::set_crash_key_callbacks(allocate, set);
    }

    /// Sets V8 flags from a string.
    pub unsafe fn set_flags_from_string(str_: Ptr<i8>) {
        Self::set_flags_from_string_with_length(str_, rt::strlen(str_));
    }

    pub unsafe fn set_flags_from_string_with_length(str_: Ptr<i8>, length: usize) {
        FlagList::set_flags_from_string(str_, length);
    }

    /// Sets V8 flags from the command line.
    pub unsafe fn set_flags_from_command_line(argc: Ptr<i32>, argv: Ptr<Ptr<i8>>, remove_flags: bool) {
        FlagList::set_flags_from_command_line(
            argc,
            argv,
            remove_flags,
            HelpOptions::new(ExitBehavior::DontExit, Ptr::null()),
        );
    }
}

pub static FIRST_EXTENSION: rt::Global<Ptr<RegisteredExtension>> = rt::Global::new(Ptr::null());

impl RegisteredExtension {
    pub unsafe fn construct(&self, mut extension: unique_ptr<Extension, default_delete<Extension>>) {
        let _extension = rt::guard(extension.p());
        self.m().extension = unique_ptr::new_move(extension.p());
        self.m().next = Ptr::null();
    }

    pub unsafe fn register(mut extension: unique_ptr<Extension, default_delete<Extension>>) {
        let _extension = rt::guard(extension.p());
        let new_extension = rt::operator_new(size_of::<Self>()).cast::<Self>();
        new_extension.construct(unique_ptr::new_move(extension.p()));
        new_extension.m().next = *FIRST_EXTENSION.p();
        *FIRST_EXTENSION.p().m() = new_extension;
    }

    pub unsafe fn unregister_all() {
        let mut re = *FIRST_EXTENSION.p();
        while !re.is_null() {
            let next = re.next();
            if !re.is_null() {
                re.destroy();
                rt::operator_delete(re.cast::<rt::c_void>());
            }
            re = next;
        }
        *FIRST_EXTENSION.p().m() = Ptr::null();
    }
}

/// An implementation that simply wraps the specified view.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionResource {
    pub base: ExternalOneByteStringResource,
    pub string: string_view,
}

rt::derives!(ExtensionResource, base: ExternalOneByteStringResource);

impl ExtensionResource {
    #[inline]
    pub unsafe fn destroy(&self) { ExternalOneByteStringResource::destroy(self); }

    #[inline]
    pub unsafe fn new(string: string_view) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), string };
        this.vptr = Ptr::new(rt::table!(EXTENSION_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.string.data() }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.string.length() }

    #[inline]
    pub unsafe fn dispose(&self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionResourceVtable {
    pub destroy: unsafe fn(*mut ExtensionResource),
    pub delete: unsafe fn(*mut ExtensionResource),
    pub is_cacheable: unsafe fn(*const ExtensionResource) -> bool,
    pub unaccount: unsafe fn(*mut ExtensionResource, *mut v8_isolate::Isolate),
    pub estimate_memory_usage: unsafe fn(*const ExtensionResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const ExtensionResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut ExtensionResource),
    pub lock: unsafe fn(*const ExtensionResource),
    pub unlock: unsafe fn(*const ExtensionResource),
    pub data: unsafe fn(*const ExtensionResource) -> *const i8,
    pub length: unsafe fn(*const ExtensionResource) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static EXTENSION_RESOURCE_VTABLE: rt::Const<(rt::VTable<ExtensionResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExtensionResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { (*p0).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

pub unsafe fn register_extension(mut extension: unique_ptr<Extension, default_delete<Extension>>) {
    let _extension = rt::guard(extension.p());
    RegisteredExtension::register(unique_ptr::new_move(extension.p()));
}

impl Extension {
    /// Note that the strings passed into this constructor must live as long
    /// as the Extension itself.
    pub unsafe fn construct(
        &self,
        name: Ptr<i8>,
        source: Ptr<i8>,
        dep_count: i32,
        deps: Ptr<Ptr<i8>>,
        source_length: i32,
    ) {
        self.m().vptr = Ptr::new(rt::table!(EXTENSION_VTABLE));
        self.m().name = name;
        self.m().dep_count = dep_count;
        self.m().deps = deps;
        self.m().auto_enable = false;
        check_implies!(source.is_null(), source_length <= 0, c"source == nullptr implies source_length <= 0");
        let mut source_view = string_view::new();
        if !source.is_null() {
            source_view = if source_length >= 0 {
                string_view::with_value(source, source_length as usize)
            } else {
                string_view::from_value(source)
            };
        }
        self.m().source = rt::new_at(
            rt::operator_new(size_of::<ExtensionResource>()).cast::<ExtensionResource>(),
            ExtensionResource::new(source_view),
        )
        .cast();
    }
}

impl ResourceConstraints {
    /// Configures the constraints with reasonable default values based on the
    /// provided heap size limit. The heap size includes both the young and
    /// the old generation.
    ///
    /// \param initial_heap_size_in_bytes The initial heap size or zero.
    ///   By default V8 starts with a small heap and dynamically grows it to
    ///   match the set of live objects. This may lead to ineffective
    ///   garbage collections at startup if the live set is large.
    ///   Setting the initial heap size avoids such garbage collections.
    ///   Note that this does not affect young generation garbage collections.
    ///
    /// \param maximum_heap_size_in_bytes The hard limit for the heap size.
    ///   When the heap size approaches this limit, V8 will perform series of
    ///   garbage collections and invoke the near_heap_limit_callback. If the garbage
    ///   collections do not help and the callback does not increase the limit,
    ///   then V8 will crash with V8::fatal_process_out_of_memory.
    pub unsafe fn configure_defaults_from_heap_size(
        &self,
        initial_heap_size_in_bytes: usize,
        maximum_heap_size_in_bytes: usize,
    ) {
        check_le!(
            initial_heap_size_in_bytes,
            maximum_heap_size_in_bytes,
            c"initial_heap_size_in_bytes <= maximum_heap_size_in_bytes"
        );
        if maximum_heap_size_in_bytes == 0 {
            return;
        }
        let mut young_generation: usize = 0;
        let mut old_generation: usize = 0;
        Heap::generation_sizes_from_heap_size(0, maximum_heap_size_in_bytes, young_generation.p(), old_generation.p());
        self.set_max_young_generation_size_in_bytes(*max(
            young_generation.p(),
            Ptr::to(&mut Heap::min_young_generation_size()),
        ));
        self.set_max_old_generation_size_in_bytes(*max(
            old_generation.p(),
            Ptr::to(&mut Heap::min_old_generation_size()),
        ));
        if initial_heap_size_in_bytes > 0 {
            Heap::generation_sizes_from_heap_size(
                0,
                initial_heap_size_in_bytes,
                young_generation.p(),
                old_generation.p(),
            );
            // We do not set lower bounds for the initial sizes.
            self.set_initial_young_generation_size_in_bytes(young_generation);
            self.set_initial_old_generation_size_in_bytes(old_generation);
        }
        if PLATFORM_REQUIRES_CODE_RANGE {
            self.set_code_range_size_in_bytes(MAXIMAL_CODE_RANGE_SIZE.min(maximum_heap_size_in_bytes));
        }
    }

    /// Configures the constraints with reasonable default values based on the
    /// capabilities of the current device the VM is running on.
    ///
    /// \param physical_memory The total amount of physical memory on the current
    ///  device, in bytes.
    /// \param virtual_memory_limit The amount of virtual memory on the current
    ///  device, in bytes, or zero, if there is no limit.
    pub unsafe fn configure_defaults(&self, physical_memory: usize, virtual_memory_limit: usize) {
        self.m().physical_memory_size = physical_memory;
        let old_generation = Heap::old_generation_size_from_physical_memory(physical_memory);
        let young_generation = Heap::young_generation_size_from_physical_memory(physical_memory);
        self.set_max_young_generation_size_in_bytes(young_generation);
        self.set_max_old_generation_size_in_bytes(old_generation);
        if virtual_memory_limit > 0 && PLATFORM_REQUIRES_CODE_RANGE {
            self.set_code_range_size_in_bytes(MAXIMAL_CODE_RANGE_SIZE.min(virtual_memory_limit / 8));
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Internals {
    pub unsafe fn get_current_isolate() -> Ptr<v8_isolate::Isolate> { v8_isolate::Isolate::get_current() }
}

pub unsafe fn verify_handle_is_non_empty(is_empty: bool) {
    Utils::api_check(!is_empty, c"v8::ReturnValue".p(), c"SetNonEmpty() called with empty handle.".p());
}

pub unsafe fn globalize_traced_reference(
    i_isolate: Ptr<Isolate>,
    value: usize,
    slot: Ptr<usize>,
    store_mode: TracedReferenceStoreMode,
    reference_handling: TracedReferenceHandling,
) -> Ptr<usize> {
    i_isolate.traced_handles().create(value, slot, store_mode, reference_handling).location()
}

pub unsafe fn move_traced_reference(from: Ptr<Ptr<usize>>, to: Ptr<Ptr<usize>>) { TracedHandles::move_(from, to); }

pub unsafe fn copy_traced_reference(from: Ptr<Ptr<usize>>, to: Ptr<Ptr<usize>>) { TracedHandles::copy_usize(from, to); }

pub unsafe fn dispose_traced_reference(location: Ptr<usize>) { TracedHandles::destroy_with_location(location); }

const _: () = assert!(crate::static_roots::UndefinedValue == crate::static_roots::UndefinedValue);

const _: () = assert!(crate::static_roots::TheHoleValue == crate::static_roots::TheHoleValue);

const _: () = assert!(crate::static_roots::FalseValue == crate::static_roots::FalseValue);

const _: () = assert!(crate::static_roots::TrueValue == crate::static_roots::TrueValue);

const _: () = assert!(crate::static_roots::NullValue == crate::static_roots::NullValue);

pub unsafe fn globalize_reference(i_isolate: Ptr<Isolate>, value: usize) -> Ptr<usize> {
    let result = i_isolate.global_handles().create_usize(value);
    result.location()
}

pub unsafe fn copy_global_reference(from: Ptr<usize>) -> Ptr<usize> {
    let result = GlobalHandles::copy_global(from);
    result.location()
}

pub unsafe fn move_global_reference(from: Ptr<Ptr<usize>>, to: Ptr<Ptr<usize>>) {
    GlobalHandles::move_global(from, to);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn make_weak_usize(
    location: Ptr<usize>,
    parameter: Ptr<rt::c_void>,
    weak_callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
    type_: WeakCallbackType,
) {
    GlobalHandles::make_weak_usize(location, parameter, weak_callback, type_);
}

pub unsafe fn make_weak(location_addr: Ptr<Ptr<usize>>) { GlobalHandles::make_weak(location_addr); }

pub unsafe fn clear_weak(location: Ptr<usize>) -> Ptr<rt::c_void> { GlobalHandles::clear_weakness(location) }

pub unsafe fn annotate_strong_retainer(location: Ptr<usize>, label: Ptr<i8>) {
    GlobalHandles::annotate_strong_retainer(location, label);
}

pub unsafe fn dispose_global(location: Ptr<usize>) { GlobalHandles::destroy_with_location(location); }

pub unsafe fn eternalize(v8_isolate: Ptr<v8_isolate::Isolate>, value: Ptr<Value>) -> Ptr<usize> {
    let i_isolate = v8_isolate.cast::<Isolate>();
    let object = Utils::open_direct_handle_data(value.cast()).deref_object();
    let mut index: i32 = -1;
    i_isolate.eternal_handles().create(i_isolate, object, index.p());
    i_isolate.eternal_handles().get(index).location()
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn from_just_is_nothing() { Utils::api_check(false, c"v8::FromJust".p(), c"Maybe value is Nothing".p()); }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn to_local_empty() { Utils::api_check(false, c"v8::ToLocalChecked".p(), c"Empty MaybeLocal".p()); }

pub unsafe fn internal_field_out_of_bounds(index: i32) {
    Utils::api_check(
        0 <= index && index < INTERNAL_FIELDS_IN_WEAK_CALLBACK,
        c"WeakCallbackInfo::GetInternalField".p(),
        c"Internal field out of bounds".p(),
    );
}

impl v8_local_handle::HandleScope {
    /// Declaring operator new and delete as deleted is not spec compliant.
    /// Therefore declare them private instead to disable dynamic alloc
    pub unsafe fn operator_new(p1: usize) -> Ptr<rt::c_void> { OS::abort() }

    pub unsafe fn operator_new_array(p1: usize) -> Ptr<rt::c_void> { OS::abort() }

    pub unsafe fn operator_delete(p1: Ptr<rt::c_void>, p2: usize) { OS::abort() }

    pub unsafe fn operator_delete_array(p1: Ptr<rt::c_void>, p2: usize) { OS::abort() }

    /// Counts the number of allocated handles.
    pub unsafe fn number_of_handles(v8_isolate: Ptr<v8_isolate::Isolate>) -> i32 {
        HandleScope::number_of_handles(v8_isolate.cast())
    }

    /// Extend the HandleScope making room for more handles.  Not inlined.
    pub unsafe fn extend(isolate: Ptr<v8_isolate::Isolate>) -> Ptr<usize> { HandleScope::extend(isolate.cast()) }

    /// Delete any extensions in HandleScope destructor.  Not called unless there
    /// are extensions.  Not inlined.
    pub unsafe fn delete_extensions(&self, v8_isolate: Ptr<v8_isolate::Isolate>) {
        let current = Internals::get_handle_scope_data(v8_isolate);
        v8_isolate.cast::<Isolate>().handle_scope_implementer().delete_extensions(current.limit);
    }
}

impl EscapableHandleScopeBase {
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>) {
        let i_isolate = v8_isolate.cast::<Isolate>();
        self.m().escape_slot = v8_local_handle::HandleScope::create_handle(
            v8_isolate,
            ReadOnlyRoots::from_isolate(i_isolate).the_hole_value().base.base.base.ptr(),
        );
        self.initialize(v8_isolate);
    }

    /// Pushes the value into the previous scope and returns a handle to it.
    /// Cannot be called twice.
    pub unsafe fn escape_slot(&self, escape_value: Ptr<usize>) -> Ptr<usize> {
        rt::dcheck!(!escape_value.is_null());
        rt::dcheck!(is_the_hole_object(TaggedObject::with_usize(*self.escape_slot)));
        *self.escape_slot.m() = *escape_value;
        self.escape_slot
    }
}

impl SealHandleScope {
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>) {
        self.m().i_isolate = v8_isolate.cast();
        let current = self.i_isolate.handle_scope_data();
        self.m().prev_limit = current.limit;
        current.m().limit = current.next;
        self.m().prev_sealed_level = current.sealed_level;
        current.m().sealed_level = current.level_;
    }

    pub unsafe fn destroy(&self) {
        let current = self.i_isolate.handle_scope_data();
        rt::dcheck!(current.next == current.limit);
        current.m().limit = self.prev_limit;
        rt::dcheck!(current.level_ == current.sealed_level);
        current.m().sealed_level = self.prev_sealed_level;
    }
}

impl Data {
    /// Returns true if this data is a |v8::Module|.
    pub unsafe fn is_module(&self) -> bool { is_module(Utils::open_direct_handle_data(self.p()).deref_object()) }

    /// Returns true if this data is a |v8::ModuleRequest|.
    pub unsafe fn is_module_request(&self) -> bool {
        is_module_request(Utils::open_direct_handle_data(self.p()).deref_object())
    }

    /// Returns tru if this data is a |v8::FixedArray|
    pub unsafe fn is_fixed_array(&self) -> bool {
        is_fixed_array(Utils::open_direct_handle_data(self.p()).deref_object())
    }

    /// Returns true if this data is a |v8::Value|.
    pub unsafe fn is_value(&self) -> bool {
        let self_ = Utils::open_direct_handle_data(self.p()).deref_object();
        if is_smi_object(self_) {
            return true;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self_);
        rt::dcheck!(!is_the_hole_tagged(heap_object));
        if is_symbol_heap_object(heap_object) {
            return !cast::<Symbol, HeapObject, _, Tagged<Symbol>>(heap_object).is_any_private();
        }
        is_primitive_heap_object(heap_object) || is_js_receiver_heap_object(heap_object)
    }

    /// Returns true if this data is a |v8::Private|.
    pub unsafe fn is_private(&self) -> bool {
        is_private_symbol(Utils::open_direct_handle_data(self.p()).deref_object())
    }

    /// Returns true if this data is a |v8::ObjectTemplate|.
    pub unsafe fn is_object_template(&self) -> bool {
        is_object_template_info(Utils::open_direct_handle_data(self.p()).deref_object())
    }

    /// Returns true if this data is a |v8::FunctionTemplate|.
    pub unsafe fn is_function_template(&self) -> bool {
        is_function_template_info(Utils::open_direct_handle_data(self.p()).deref_object())
    }

    /// Returns true if this data is a |v8::DictionaryTemplate|.
    pub unsafe fn is_dictionary_template(&self) -> bool {
        is_dictionary_template_info(Utils::open_direct_handle_data(self.p()).deref_object())
    }

    /// Returns true if this data is a |v8::Context|.
    pub unsafe fn is_context(&self) -> bool { is_context(Utils::open_direct_handle_data(self.p()).deref_object()) }

    /// Returns true if this value is a `CppHeapExternal` object.
    pub unsafe fn is_cpp_heap_external(&self) -> bool {
        is_cpp_heap_external_object(Utils::open_direct_handle_data(self.p()).deref_object())
    }
}

impl Context {
    /// Enter this context.  After entering a context, all code compiled
    /// and run is compiled and run in this context.  If another context
    /// is already entered, this old context is saved so it can be
    /// restored when the new context is exited.
    pub unsafe fn enter(&self) {
        let env = Utils::open_direct_handle_context(self.p()).deref();
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let impl_ = i_isolate.handle_scope_implementer();
        impl_.enter_context(env);
        impl_.save_context(i_isolate.context());
        i_isolate.set_context(Tagged::from_tagged(env));
    }

    /// Exit this context.  Exiting the current context restores the
    /// context that was in place when entering the current context.
    pub unsafe fn exit(&self) {
        let env = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let impl_ = i_isolate.handle_scope_implementer();
        if !Utils::api_check(
            impl_.last_entered_context_was(env.deref()),
            c"v8::Context::Exit()".p(),
            c"Cannot exit non-entered context".p(),
        ) {
            return;
        }
        impl_.leave_context();
        i_isolate.set_context(impl_.restore_context());
    }
}

impl BackupIncumbentScope {
    /// |backup_incumbent_context| is pushed onto the backup incumbent settings
    /// object stack.
    pub unsafe fn construct(&self, backup_incumbent_context: Local<Context>) {
        self.m().backup_incumbent_context = backup_incumbent_context;
        self.m().js_stack_comparable_address = 0;
        self.m().prev = Ptr::null();
        rt::dcheck!(!self.backup_incumbent_context.base.base.is_empty());
        let i_isolate = Isolate::Current();
        self.m().js_stack_comparable_address = SimulatorStack::register_js_stack_comparable_address(i_isolate);
        self.m().prev = i_isolate.top_backup_incumbent_scope();
        i_isolate.set_top_backup_incumbent_scope(self.p());
        // Enforce slow incumbent computation in order to make it find this
        // BackupIncumbentScope.
        i_isolate.clear_topmost_script_having_context();
    }

    pub unsafe fn destroy(&self) {
        let i_isolate = Isolate::Current();
        i_isolate.set_top_backup_incumbent_scope(self.prev);
    }
}

const _: () = assert!(Internals::EMBEDDER_DATA_SLOT_SIZE == EMBEDDER_DATA_SLOT_SIZE);

const _: () =
    assert!(Internals::EMBEDDER_DATA_SLOT_CPP_HEAP_POINTER_OFFSET == EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET);

pub unsafe fn embedder_data_for(
    context: Ptr<Context>,
    index: i32,
    can_grow: bool,
    location: Ptr<i8>,
) -> DirectHandle<EmbedderDataArray> {
    let env = Utils::open_direct_handle_context(context);
    let i_isolate = Isolate::Current();
    let ok = Utils::api_check(is_native_context_heap_object(env.deref().base), location, c"Not a native context".p())
        && Utils::api_check(index >= 0, location, c"Negative index".p());
    if !ok {
        return DirectHandle::new();
    }
    // TODO(ishell): remove cast once embedder_data slot has a proper type.
    let mut data = <DirectHandle<EmbedderDataArray>>::with_object(
        cast::<EmbedderDataArray, HeapObject, _, Tagged<EmbedderDataArray>>(env.embedder_data()),
        i_isolate,
    );
    if index < data.length() {
        return data;
    }
    if !Utils::api_check(can_grow && index < EMBEDDER_DATA_ARRAY_MAX_LENGTH, location, c"Index too large".p()) {
        return DirectHandle::new();
    }
    data = EmbedderDataArray::ensure_capacity(i_isolate, data, index);
    env.set_embedder_data(data.deref().base);
    data
}

impl Context {
    /// Return the number of fields allocated for embedder data.
    pub unsafe fn get_number_of_embedder_data_fields(&self) -> u32 {
        let context = Utils::open_direct_handle_context(self.p());
        Utils::api_check(
            is_native_context_heap_object(context.deref().base),
            c"Context::GetNumberOfEmbedderDataFields".p(),
            c"Not a native context".p(),
        );
        // TODO(ishell): remove cast once embedder_data slot has a proper type.
        cast::<EmbedderDataArray, HeapObject, _, Tagged<EmbedderDataArray>>(context.embedder_data()).length() as u32
    }

    pub unsafe fn slow_get_embedder_data(&self, index: i32) -> Local<Value> {
        let location = c"v8::Context::GetEmbedderData()".p();
        let data = embedder_data_for(self.p(), index, false, location);
        if data.is_null() {
            return Local::new();
        }
        let i_isolate = Isolate::Current();
        Utils::to_local_object(direct_handle_tagged(
            EmbedderDataSlot::new(data.deref(), index).load_tagged(),
            i_isolate,
        ))
    }

    /// Sets the embedder data with the given index, growing the data as
    /// needed. Note that index 0 currently has a special meaning for Chrome's
    /// debugger.
    pub unsafe fn set_embedder_data(&self, index: i32, value: Local<Value>) {
        let location = c"v8::Context::SetEmbedderData()".p();
        let data = embedder_data_for(self.p(), index, true, location);
        if data.is_null() {
            return;
        }
        let val = Utils::open_direct_handle_data(value.deref().cast());
        EmbedderDataSlot::store_tagged(data.deref(), index, val.deref_object());
        // DCHECK_EQ(*Utils::OpenDirectHandle(*value), *Utils::OpenDirectHandle(*get_embedder_data(index)));
    }

    pub unsafe fn slow_get_embedder_data_v2(&self, index: i32) -> Local<Data> {
        let location = c"v8::Context::GetEmbedderDataV2()".p();
        let data = embedder_data_for(self.p(), index, false, location);
        if data.is_null() {
            return Local::new();
        }
        let i_isolate = Isolate::Current();
        Local::<Data>::from_local_value(Utils::to_local_object(direct_handle_tagged(
            EmbedderDataSlot::new(data.deref(), index).load_tagged(),
            i_isolate,
        )))
    }

    /// Sets the embedder data with the given index, growing the data as
    /// needed. Note that index 0 currently has a special meaning for Chrome's
    /// debugger.
    pub unsafe fn set_embedder_data_v2(&self, index: i32, value: Local<Data>) {
        let location = c"v8::Context::SetEmbedderDataV2()".p();
        let data = embedder_data_for(self.p(), index, true, location);
        if data.is_null() {
            return;
        }
        let val = Utils::open_direct_handle_data(value.deref());
        EmbedderDataSlot::store_tagged(data.deref(), index, val.deref_object());
        // DCHECK_EQ(*Utils::OpenDirectHandle(*value), *Utils::OpenDirectHandle(*get_embedder_data_v2(index)));
    }

    /// Sets the embedder data with the given index. The index must be in the
    /// range of [0, V8_EMBEDDER_DATA_ARRAY_SIZE).
    pub unsafe fn set_embedder_data_v3(&self, index: i32, value: Local<Data>) {
        let location = c"v8::Context::SetEmbedderDataV3()".p();
        let data = embedder_data_for(self.p(), index, false, location);
        if data.is_null() {
            return;
        }
        let val = Utils::open_direct_handle_data(value.deref());
        EmbedderDataSlot::store_tagged(data.deref(), index, val.deref_object());
        // DCHECK_EQ(*Utils::OpenDirectHandle(*value), *Utils::OpenDirectHandle(*get_embedder_data_v2(index)));
    }

    pub unsafe fn get_aligned_pointer_from_embedder_data(&self, index: i32, tag: u16) -> Ptr<rt::c_void> {
        let location = c"v8::Context::GetAlignedPointerFromEmbedderData()".p();
        let i_isolate = Isolate::Current();
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        let data = embedder_data_for(self.p(), index, false, location);
        if data.is_null() {
            return Ptr::null();
        }
        let mut result = Ptr::<rt::c_void>::null();
        Utils::api_check(
            EmbedderDataSlot::new(data.deref(), index).to_aligned_pointer_external_pointer_tag_range(
                IsolateForPointerCompression::new(i_isolate),
                result.p(),
                CppHeapPointerTagRange::new(to_external_pointer_tag(tag)),
            ),
            location,
            c"Pointer is not aligned".p(),
        );
        result
    }

    pub unsafe fn slow_get_aligned_pointer_from_embedder_data(
        &self,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> Ptr<rt::c_void> {
        let location = c"v8::Context::GetAlignedPointerFromEmbedderData()".p();
        let i_isolate = Isolate::Current();
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        let data = embedder_data_for(self.p(), index, false, location);
        if data.is_null() {
            return Ptr::null();
        }
        let mut result = Ptr::<rt::c_void>::null();
        Utils::api_check(
            EmbedderDataSlot::new(data.deref(), index).to_aligned_pointer(
                IsolateForPointerCompression::new(i_isolate),
                result.p(),
                CppHeapPointerTagRange::new(tag),
            ),
            location,
            c"Pointer is not aligned".p(),
        );
        result
    }

    pub unsafe fn set_aligned_pointer_in_embedder_data_void(&self, index: i32, value: Ptr<rt::c_void>, tag: u16) {
        let location = c"v8::Context::SetAlignedPointerInEmbedderData()".p();
        let i_isolate = Isolate::Current();
        let data = embedder_data_for(self.p(), index, true, location);
        let ok = EmbedderDataSlot::store_aligned_pointer_direct_handle(
            i_isolate,
            data,
            index,
            value,
            to_external_pointer_tag(tag),
        );
        Utils::api_check(ok, location, c"Pointer is not aligned".p());
        rt::dcheck!(value == self.get_aligned_pointer_from_embedder_data(index, tag));
    }

    pub unsafe fn set_aligned_pointer_in_embedder_data_v2_void(&self, index: i32, value: Ptr<rt::c_void>, tag: u16) {
        let location = c"v8::Context::SetAlignedPointerInEmbedderDataV2()".p();
        let i_isolate = Isolate::Current();
        let data = embedder_data_for(self.p(), index, false, location);
        if data.is_null() {
            return;
        }
        let ok = EmbedderDataSlot::store_aligned_pointer_direct_handle(
            i_isolate,
            data,
            index,
            value,
            to_external_pointer_tag(tag),
        );
        Utils::api_check(ok, location, c"Pointer is not aligned".p());
        rt::dcheck!(value == self.get_aligned_pointer_from_embedder_data(index, tag));
    }

    pub unsafe fn set_aligned_pointer_in_embedder_data_internal(
        &self,
        index: i32,
        value: Ptr<rt::c_void>,
        tag: CppHeapPointerTag,
    ) {
        let location = c"v8::Context::SetAlignedPointerInEmbedderData()".p();
        let i_isolate = Isolate::Current();
        let data = embedder_data_for(self.p(), index, true, location);
        let ok = Ptr::to(&mut EmbedderDataSlot::new(data.deref(), index)).store_aligned_pointer(
            i_isolate,
            data.deref().base,
            value,
            tag,
        );
        Utils::api_check(ok, location, c"Pointer is not aligned".p());
    }

    pub unsafe fn set_aligned_pointer_in_embedder_data_internal_v2(
        &self,
        index: i32,
        value: Ptr<rt::c_void>,
        tag: CppHeapPointerTag,
    ) {
        let location = c"v8::Context::SetAlignedPointerInEmbedderDataV2()".p();
        let i_isolate = Isolate::Current();
        let data = embedder_data_for(self.p(), index, false, location);
        if data.is_null() {
            return;
        }
        let ok = Ptr::to(&mut EmbedderDataSlot::new(data.deref(), index)).store_aligned_pointer(
            i_isolate,
            data.deref().base,
            value,
            tag,
        );
        Utils::api_check(ok, location, c"Pointer is not aligned".p());
    }
}

impl Template {
    // --- T e m p l a t e ---

    /// Adds a property to each instance created by this template.
    ///
    /// The property must be defined either as a primitive value, or a template.
    pub unsafe fn set(&self, name: Local<v8_primitive::Name>, value: Local<Data>, attribute: PropertyAttribute) {
        let templ = Utils::open_direct_handle_template(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let value_obj = Utils::open_direct_handle_data(value.deref());
        Utils::api_check(
            !is_js_receiver(value_obj.deref_object()) || is_template_info(value_obj.deref_object()),
            c"v8::Template::Set".p(),
            c"Invalid value, must be a primitive or a Template".p(),
        );
        // The template cache only performs shallow clones, if we set an
        // ObjectTemplate as a property value then we can not cache the receiver
        // template.
        if is_object_template_info(value_obj.deref_object()) {
            templ.set_is_cacheable(false);
        }
        ApiNatives::add_data_property(
            i_isolate,
            templ,
            Utils::open_direct_handle_name(name.deref()),
            value_obj,
            attribute,
        );
    }

    pub unsafe fn set_private(&self, name: Local<Private>, value: Local<Data>, attribute: PropertyAttribute) {
        self.set(Local::<v8_primitive::Name>::cast_private(name), value, attribute);
    }

    /// Sets an "accessor property" on the object template, see
    /// https://tc39.es/ecma262/#sec-object-type.
    ///
    /// Whenever the property with the given name is accessed on objects
    /// created from this ObjectTemplate the getter and setter functions
    /// are called.
    ///
    /// \param name The name of the property for which an accessor is added.
    /// \param getter The callback to invoke when getting the property.
    /// \param setter The callback to invoke when setting the property.
    /// \param attribute The attributes of the property for which an accessor
    ///  is added.
    pub unsafe fn set_accessor_property(
        &self,
        name: Local<v8_primitive::Name>,
        getter: Local<FunctionTemplate>,
        setter: Local<FunctionTemplate>,
        attribute: PropertyAttribute,
    ) {
        let templ = Utils::open_direct_handle_template(self.p());
        let i_isolate = Isolate::Current();
        let mut i_getter = <DirectHandle<FunctionTemplateInfo>>::new();
        if !getter.base.is_empty() {
            i_getter = Utils::open_direct_handle_function_template(getter.deref());
            Utils::api_check(
                i_getter.has_callback(i_isolate),
                c"v8::Template::SetAccessorProperty".p(),
                c"Getter must have a call handler".p(),
            );
        }
        let mut i_setter = <DirectHandle<FunctionTemplateInfo>>::new();
        if !setter.base.is_empty() {
            i_setter = Utils::open_direct_handle_function_template(setter.deref());
            Utils::api_check(
                i_setter.has_callback(i_isolate),
                c"v8::Template::SetAccessorProperty".p(),
                c"Setter must have a call handler".p(),
            );
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::dcheck!(!name.base.base.is_empty());
        rt::dcheck!(!getter.base.base.is_empty() || !setter.base.base.is_empty());
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        ApiNatives::add_accessor_property(
            i_isolate,
            templ,
            Utils::open_direct_handle_name(name.deref()),
            i_getter,
            i_setter,
            attribute,
        );
    }
}

impl FunctionTemplate {
    // --- F u n c t i o n   T e m p l a t e ---

    /// A prototype_template is the template used to create the prototype object
    /// of the function created by this template.
    pub unsafe fn prototype_template(&self) -> Local<ObjectTemplate> {
        let self_ = Utils::open_direct_handle_function_template(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let heap_obj =
            <DirectHandle<HeapObject>>::with_object_heap_object(self_.get_prototype_template().base, i_isolate);
        if is_undefined(heap_obj.deref_heap_object()) {
            // Do not cache prototype objects.
            let do_not_cache = true;
            let proto_template = i_isolate.factory().new_object_template_info(DirectHandle::new(), do_not_cache);
            FunctionTemplateInfo::set_prototype_template(
                i_isolate,
                self_,
                DirectHandleUndefinedUnionObjectTemplateInfo::from_direct_handle_object_template_info(proto_template),
            );
            return Utils::to_local_object_template_info(proto_template);
        }
        to_api_handle(DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(heap_obj))
    }

    /// A PrototypeProviderTemplate is another function template whose prototype
    /// property is used for this template. This is mutually exclusive with setting
    /// a prototype template indirectly by calling prototype_template() or using
    /// Inherit().
    pub unsafe fn set_prototype_provider_template(&self, prototype_provider: Local<Self>) {
        let self_ = Utils::open_direct_handle_function_template(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let result = Utils::open_direct_handle_function_template(prototype_provider.deref());
        Utils::api_check(
            is_undefined(self_.get_prototype_template().base),
            c"v8::FunctionTemplate::SetPrototypeProviderTemplate".p(),
            c"Protoype must be undefined".p(),
        );
        Utils::api_check(
            is_undefined(self_.get_parent_template().base),
            c"v8::FunctionTemplate::SetPrototypeProviderTemplate".p(),
            c"Prototype provider must be empty".p(),
        );
        FunctionTemplateInfo::set_prototype_provider_template(
            i_isolate,
            self_,
            DirectHandleUndefinedUnionFunctionTemplateInfo::from_direct_handle_function_template_info(result),
        );
    }
}

pub unsafe fn ensure_not_published(info: DirectHandle<FunctionTemplateInfo>, func: Ptr<i8>) {
    // DCHECK_IMPLIES(info->instantiated(), info->published());
    Utils::api_check(!info.published(), func, c"FunctionTemplate already instantiated".p());
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn function_template_new(
    i_isolate: Ptr<Isolate>,
    callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    data: Local<Data>,
    signature: Local<Signature>,
    length: i32,
    behavior: ConstructorBehavior,
    do_not_cache: bool,
    cached_property_name: Local<Private>,
    side_effect_type: SideEffectType,
    c_function_overloads: Ptr<span<CFunction>>,
) -> DirectHandle<FunctionTemplateInfo> {
    let obj = i_isolate.factory().new_function_template_info(length, do_not_cache);
    // Disallow GC until all fields of obj have acceptable types.
    let raw = obj.deref();
    if !signature.base.is_empty() {
        raw.set_signature(
            TaggedUnion::from_tagged(Utils::open_direct_handle_signature(signature.deref()).deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if !cached_property_name.base.is_empty() {
        raw.set_cached_property_name(
            Utils::open_direct_handle_data(cached_property_name.deref().cast()).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if matches!(behavior, ConstructorBehavior::Throw) {
        raw.set_remove_prototype(true);
    }
    if callback.is_some() {
        Utils::to_local_function_template_info(obj).set_call_handler(
            callback,
            data,
            side_effect_type,
            c_function_overloads,
        );
    }
    obj
}

impl FunctionTemplate {
    /// Causes the function template to inherit from a parent function template.
    /// This means the function's prototype.__proto__ is set to the parent
    /// function's prototype.
    pub unsafe fn inherit(&self, value: Local<Self>) {
        let info = Utils::open_direct_handle_function_template(self.p());
        ensure_not_published(info, c"v8::FunctionTemplate::Inherit".p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        Utils::api_check(
            is_undefined(info.get_prototype_provider_template().base),
            c"v8::FunctionTemplate::Inherit".p(),
            c"Protoype provider must be empty".p(),
        );
        FunctionTemplateInfo::set_parent_template(
            i_isolate,
            info,
            DirectHandleUndefinedUnionFunctionTemplateInfo::from_direct_handle_function_template_info(
                Utils::open_direct_handle_function_template(value.deref()),
            ),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Creates a function template.
    pub unsafe fn make(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
        signature: Local<Signature>,
        length: i32,
        behavior: ConstructorBehavior,
        side_effect_type: SideEffectType,
        c_function: Ptr<CFunction>,
        instance_type: u16,
        allowed_receiver_instance_type_range_start: u16,
        allowed_receiver_instance_type_range_end: u16,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        // Changes to the environment cannot be captured in the snapshot. Expect no
        // function templates when the isolate is created for serialization.
        if !Utils::api_check(
            c_function.is_null() || matches!(behavior, ConstructorBehavior::Throw),
            c"FunctionTemplate::New".p(),
            c"Fast API calls are not supported for constructor functions".p(),
        ) {
            return Local::new();
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let templ = function_template_new(
            i_isolate,
            callback,
            data,
            signature,
            length,
            behavior,
            false,
            Local::new(),
            side_effect_type,
            Ptr::to(&mut if !c_function.is_null() {
                span::with_first(c_function, 1)
            } else {
                span::<CFunction>::new()
            }),
        );
        if instance_type != 0 {
            if !Utils::api_check(
                is_in_range(
                    instance_type as i32,
                    Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE,
                    Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE,
                ),
                c"FunctionTemplate::New".p(),
                c"instance_type is outside the range of valid JSApiObject types".p(),
            ) {
                return Local::new();
            }
            templ.set_instance_type(instance_type as i32);
        }
        if allowed_receiver_instance_type_range_start != 0 || allowed_receiver_instance_type_range_end != 0 {
            if !Utils::api_check(
                Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE <= allowed_receiver_instance_type_range_start as i32
                    && allowed_receiver_instance_type_range_start <= allowed_receiver_instance_type_range_end
                    && allowed_receiver_instance_type_range_end as i32 <= Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE,
                c"FunctionTemplate::New".p(),
                c"allowed receiver instance type range is outside the range of valid JSApiObject types".p(),
            ) {
                return Local::new();
            }
            templ.set_allowed_receiver_instance_type_range(
                allowed_receiver_instance_type_range_start as i32,
                allowed_receiver_instance_type_range_end as i32,
            );
        }
        Utils::to_local_function_template_info(templ)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Creates a function template for multiple overloaded fast API calls.
    pub unsafe fn new_with_c_function_overloads(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
        signature: Local<Signature>,
        length: i32,
        behavior: ConstructorBehavior,
        side_effect_type: SideEffectType,
        c_function_overloads: Ptr<span<CFunction>>,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        // Check that all overloads of the fast API callback have different numbers of
        // parameters. Since the number of overloads is supposed to be small, just
        // comparing them with each other should be fine.
        for i in 0..c_function_overloads.size() {
            for j in i + 1..c_function_overloads.size() {
                check_ne!(
                    c_function_overloads.data().add(i).argument_count(),
                    c_function_overloads.data().add(j).argument_count(),
                    c"c_function_overloads.data()[i].ArgumentCount() != c_function_overloads.data()[j].ArgumentCount()"
                );
            }
        }
        if !Utils::api_check(
            c_function_overloads.empty() || matches!(behavior, ConstructorBehavior::Throw),
            c"FunctionTemplate::NewWithCFunctionOverloads".p(),
            c"Fast API calls are not supported for constructor functions".p(),
        ) {
            return Local::new();
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let templ = function_template_new(
            i_isolate,
            callback,
            data,
            signature,
            length,
            behavior,
            false,
            Local::new(),
            side_effect_type,
            c_function_overloads,
        );
        Utils::to_local_function_template_info(templ)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Creates a function template backed/cached by a private property.
    pub unsafe fn new_with_cache(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        cache_property: Local<Private>,
        data: Local<Data>,
        signature: Local<Signature>,
        length: i32,
        side_effect_type: SideEffectType,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let templ = function_template_new(
            i_isolate,
            callback,
            data,
            signature,
            length,
            ConstructorBehavior::Allow,
            false,
            cache_property,
            side_effect_type,
            Ptr::to(&mut span::<CFunction>::new()),
        );
        Utils::to_local_function_template_info(templ)
    }
}

impl Signature {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, receiver: Local<FunctionTemplate>) -> Local<Self> {
        Local::<Self>::cast_function_template(receiver)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FunctionTemplate {
    /// Set the call-handler callback for a FunctionTemplate.  This
    /// callback is called whenever the function created from this
    /// FunctionTemplate is called. The 'c_function' represents a fast
    /// API call, see the comment above the class declaration.
    pub unsafe fn set_call_handler(
        &self,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        mut data: Local<Data>,
        side_effect_type: SideEffectType,
        c_function_overloads: Ptr<span<CFunction>>,
    ) {
        let info = Utils::open_direct_handle_function_template(self.p());
        ensure_not_published(info, c"v8::FunctionTemplate::SetCallHandler".p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        info.set_has_side_effects(!matches!(side_effect_type, SideEffectType::HasNoSideEffect));
        info.set_callback(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(callback));
        if data.base.is_empty() {
            data = Local::<Data>::from_local_primitive(undefined(i_isolate.cast()));
        }
        // "Release" callback and callback data fields.
        info.set_callback_data(
            Utils::open_direct_handle_data(data.deref()).deref_object(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if !c_function_overloads.empty() {
            let function_count = c_function_overloads.size() as u32;
            let function_overloads = <DirectHandle<FixedArray>>::from_handle(i_isolate.factory().new_fixed_array(
                function_count,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            for i in 0..function_count {
                let c_function = c_function_overloads.data().offset(i as isize);
                let overload = <DirectHandle<Foreign>>::from_handle(
                    i_isolate
                        .factory()
                        .new_foreign::<{ C_FUNCTION_TAG }>(c_function.raw() as usize, AllocationType::Young),
                );
                function_overloads.set_value(
                    i,
                    TaggedObject::from_tagged_impl(overload.deref().base.base),
                    DEFAULT_MODE,
                );
            }
            FunctionTemplateInfo::set_c_function_overloads(i_isolate, info, function_overloads);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn make_accessor_info(
    i_isolate: Ptr<Isolate>,
    name: Local<v8_primitive::Name>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
    mut setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
    data: Local<Data>,
    replace_on_access: bool,
) -> DirectHandle<AccessorInfo> {
    let obj = i_isolate.factory().new_accessor_info();
    obj.set_getter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(getter));
    // DCHECK_IMPLIES(replace_on_access, setter == nullptr);
    if setter.is_none() {
        setter = Some(Accessors::reconfigure_to_data_property_plain);
    }
    obj.set_setter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(setter));
    let mut accessor_name = Utils::open_direct_handle_name(name.deref());
    if !is_unique_name_name(accessor_name.deref()) {
        accessor_name = <DirectHandle<Name>>::from_direct_handle(
            i_isolate.factory().internalize_string_direct_handle_string(cast::<String, Name, _, _>(accessor_name)),
        );
    }
    let raw_obj = obj.deref();
    if data.base.is_empty() {
        raw_obj.set_data(
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    } else {
        raw_obj.set_data(
            Utils::open_direct_handle_data(data.deref()).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    raw_obj.set_name(accessor_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    raw_obj.set_replace_on_access(replace_on_access);
    raw_obj.set_initial_property_attributes(NONE);
    obj
}

impl FunctionTemplate {
    /// Get the instance_template.
    pub unsafe fn instance_template(&self) -> Local<ObjectTemplate> {
        let constructor = Utils::open_direct_handle_function_template(self.p());
        if !Utils::api_check(
            !constructor.is_null(),
            c"v8::FunctionTemplate::InstanceTemplate()".p(),
            c"Reading from empty handle".p(),
        ) {
            return Local::new();
        }
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let maybe_templ = constructor.get_instance_template();
        if !is_undefined(maybe_templ.base) {
            return Utils::to_local_object_template_info(direct_handle_tagged(
                cast::<ObjectTemplateInfo, Union<Undefined, ObjectTemplateInfo>, _, Tagged<ObjectTemplateInfo>>(
                    maybe_templ,
                ),
                i_isolate,
            ));
        }
        let do_not_cache = false;
        let templ = i_isolate.factory().new_object_template_info(constructor, do_not_cache);
        FunctionTemplateInfo::set_instance_template(
            i_isolate,
            constructor,
            DirectHandleUndefinedUnionObjectTemplateInfo::from_direct_handle_object_template_info(templ),
        );
        Utils::to_local_object_template_info(templ)
    }

    /// Set the predefined length property for the FunctionTemplate.
    pub unsafe fn set_length(&self, length: i32) {
        let info = Utils::open_direct_handle_function_template(self.p());
        ensure_not_published(info, c"v8::FunctionTemplate::SetLength".p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        info.set_length(length as i16);
    }

    /// Set the class name of the FunctionTemplate.  This is used for
    /// printing objects created with the function created from the
    /// FunctionTemplate as its constructor.
    pub unsafe fn set_class_name(&self, name: Local<v8_primitive::String>) {
        let info = Utils::open_direct_handle_function_template(self.p());
        ensure_not_published(info, c"v8::FunctionTemplate::SetClassName".p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        info.set_class_name(
            TaggedUnion::from_tagged(Utils::open_direct_handle_string(name.deref()).deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Set the interface name of the FunctionTemplate. This is provided as
    /// contextual information in an ExceptionPropagationMessage to the embedder.
    pub unsafe fn set_interface_name(&self, name: Local<v8_primitive::String>) {
        let info = Utils::open_direct_handle_function_template(self.p());
        ensure_not_published(info, c"v8::FunctionTemplate::SetInterfaceName".p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        info.set_interface_name(
            TaggedUnion::from_tagged(Utils::open_direct_handle_string(name.deref()).deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Provides information on the type of FunctionTemplate for embedder
    /// exception handling.
    pub unsafe fn set_exception_context(&self, context: ExceptionContext) {
        let info = Utils::open_direct_handle_function_template(self.p());
        ensure_not_published(info, c"v8::FunctionTemplate::SetExceptionContext".p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        info.set_exception_context(context as u32);
    }

    /// When set to true, no access check will be performed on the receiver of a
    /// function call.  Currently defaults to true, but this is subject to change.
    pub unsafe fn set_accept_any_receiver(&self, value: bool) {
        let info = Utils::open_direct_handle_function_template(self.p());
        ensure_not_published(info, c"v8::FunctionTemplate::SetAcceptAnyReceiver".p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        info.set_accept_any_receiver(value);
    }

    /// Sets the ReadOnly flag in the attributes of the 'prototype' property
    /// of functions created from this FunctionTemplate to true.
    pub unsafe fn read_only_prototype(&self) {
        let info = Utils::open_direct_handle_function_template(self.p());
        ensure_not_published(info, c"v8::FunctionTemplate::ReadOnlyPrototype".p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        info.set_read_only_prototype(true);
    }

    /// Removes the prototype property from functions created from this
    /// FunctionTemplate.
    pub unsafe fn remove_prototype(&self) {
        let info = Utils::open_direct_handle_function_template(self.p());
        ensure_not_published(info, c"v8::FunctionTemplate::RemovePrototype".p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        info.set_remove_prototype(true);
    }
}

impl ObjectTemplate {
    // --- O b j e c t T e m p l a t e ---

    /// Creates an ObjectTemplate.
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, constructor: Local<FunctionTemplate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let do_not_cache = false;
        let obj = i_isolate
            .factory()
            .new_object_template_info(Utils::open_direct_handle_function_template(constructor.deref()), do_not_cache);
        Utils::to_local_object_template_info(obj)
    }
}

/// Ensure that the object template has a constructor.  If no
/// constructor is available we create one.
pub unsafe fn ensure_constructor(
    i_isolate: Ptr<Isolate>,
    object_template: Ptr<ObjectTemplate>,
) -> DirectHandle<FunctionTemplateInfo> {
    let obj = TaggedObject::from_tagged_impl(
        Utils::open_direct_handle_object_template(object_template).constructor().base.base,
    );
    if !is_undefined_object(obj) {
        let info = cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(obj);
        return <DirectHandle<FunctionTemplateInfo>>::with_object(info, i_isolate);
    }
    let templ = FunctionTemplate::make(
        i_isolate.cast(),
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let constructor = Utils::open_direct_handle_function_template(templ.deref());
    FunctionTemplateInfo::set_instance_template(
        i_isolate,
        constructor,
        DirectHandleUndefinedUnionObjectTemplateInfo::from_direct_handle_object_template_info(
            Utils::open_direct_handle_object_template(object_template),
        ),
    );
    Utils::open_direct_handle_object_template(object_template)
        .set_constructor(TaggedUnion::from_tagged(constructor.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    constructor
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn template_set_accessor(
    template_obj: Ptr<Template>,
    name: Local<v8_primitive::Name>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
    data: Local<Data>,
    attribute: PropertyAttribute,
    replace_on_access: bool,
    getter_side_effect_type: SideEffectType,
    setter_side_effect_type: SideEffectType,
) {
    let info = Utils::open_direct_handle_template(template_obj);
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let accessor_info = make_accessor_info(i_isolate, name, getter, setter, data, replace_on_access);
    let raw = accessor_info.deref();
    raw.set_initial_property_attributes(attribute);
    raw.set_getter_side_effect_type(getter_side_effect_type);
    raw.set_setter_side_effect_type(setter_side_effect_type);
    ApiNatives::add_native_data_property(i_isolate, info, accessor_info);
}

impl Template {
    #[cfg(not(feature = "libv8.so"))]
    /// Sets a "data property" on the object template, see
    /// https://tc39.es/ecma262/#sec-object-type.
    ///
    /// Whenever the property with the given name is accessed on objects
    /// created from this Template the getter and setter callbacks
    /// are called instead of getting and setting the property directly
    /// on the JavaScript object.
    /// Note that in case a property is written via a "child" object, the setter
    /// will not be called according to the JavaScript specification. See
    /// https://tc39.es/ecma262/#sec-ordinary-object-internal-methods-and-internal-slots-set-p-v-receiver.
    ///
    /// \param name The name of the data property for which an accessor is added.
    /// \param getter The callback to invoke when getting the property.
    /// \param setter The callback to invoke when setting the property.
    /// \param data A piece of data that will be passed to the getter and setter
    ///  callbacks whenever they are invoked.
    /// \param attribute The attributes of the property for which an accessor
    ///  is added.
    pub unsafe fn set_native_data_property(
        &self,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
        setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
        data: Local<Data>,
        attribute: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) {
        template_set_accessor(
            self.p(),
            name,
            getter,
            setter,
            data,
            attribute,
            false,
            getter_side_effect_type,
            setter_side_effect_type,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Like set_native_data_property, but V8 will replace the native data property
    /// with a real data property on first access.
    pub unsafe fn set_lazy_data_property(
        &self,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
        data: Local<Data>,
        attribute: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) {
        template_set_accessor(
            self.p(),
            name,
            getter,
            None,
            data,
            attribute,
            true,
            getter_side_effect_type,
            setter_side_effect_type,
        );
    }

    /// During template instantiation, sets the value with the intrinsic property
    /// from the correct context.
    pub unsafe fn set_intrinsic_data_property(
        &self,
        name: Local<v8_primitive::Name>,
        intrinsic: Intrinsic,
        attribute: PropertyAttribute,
    ) {
        let templ = Utils::open_direct_handle_template(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        ApiNatives::add_data_property_intrinsic(
            i_isolate,
            templ,
            Utils::open_direct_handle_name(name.deref()),
            intrinsic,
            attribute,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_interceptor_info_indexed(
    i_isolate: Ptr<Isolate>,
    getter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    deleter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<unsafe fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    mut data: Local<Data>,
    flags: Flags<i32, i32, i32>,
) -> DirectHandle<InterceptorInfo> {
    // TODO(saelo): instead of an in-sandbox struct with a lot of external
    // pointers (with different tags), consider creating an object in trusted
    // space instead. That way, only a single reference going out of the sandbox
    // would be required.
    let obj = i_isolate.factory().new_interceptor_info(InterceptorKind::Indexed, AllocationType::Old);
    if getter.is_some() {
        obj.set_indexed_getter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(getter));
    }
    if setter.is_some() {
        obj.set_indexed_setter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(setter));
    }
    if query.is_some() {
        obj.set_indexed_query(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(query));
    }
    if descriptor.is_some() {
        obj.set_indexed_descriptor(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(descriptor));
    }
    if deleter.is_some() {
        obj.set_indexed_deleter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(deleter));
    }
    if enumerator.is_some() {
        obj.set_indexed_enumerator(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(enumerator));
    }
    if definer.is_some() {
        obj.set_indexed_definer(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(definer));
    }
    obj.set_can_intercept_symbols(bitand_4(flags, property_handler_flags::ONLY_INTERCEPT_STRINGS).not());
    obj.set_non_masking(bitand_4(flags, property_handler_flags::NON_MASKING).to_mask_type() != 0);
    obj.set_has_no_side_effect(bitand_4(flags, property_handler_flags::HAS_NO_SIDE_EFFECT).to_mask_type() != 0);
    obj.set_has_dont_delete_property(
        bitand_4(flags, property_handler_flags::HAS_DONT_DELETE_PROPERTY).to_mask_type() != 0,
    );
    if data.base.is_empty() {
        data = Local::<Data>::from_local_primitive(undefined(i_isolate.cast()));
    }
    obj.set_data(Utils::open_direct_handle_data(data.deref()).deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    obj
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_interceptor_info_named(
    i_isolate: Ptr<Isolate>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    deleter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    mut data: Local<Data>,
    flags: Flags<i32, i32, i32>,
) -> DirectHandle<InterceptorInfo> {
    // TODO(saelo): instead of an in-sandbox struct with a lot of external
    // pointers (with different tags), consider creating an object in trusted
    // space instead. That way, only a single reference going out of the sandbox
    // would be required.
    let obj = i_isolate.factory().new_interceptor_info(InterceptorKind::Named, AllocationType::Old);
    if getter.is_some() {
        obj.set_named_getter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(getter));
    }
    if setter.is_some() {
        obj.set_named_setter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(setter));
    }
    if query.is_some() {
        obj.set_named_query(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(query));
    }
    if descriptor.is_some() {
        obj.set_named_descriptor(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(descriptor));
    }
    if deleter.is_some() {
        obj.set_named_deleter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(deleter));
    }
    if enumerator.is_some() {
        obj.set_named_enumerator(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(enumerator));
    }
    if definer.is_some() {
        obj.set_named_definer(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(definer));
    }
    obj.set_can_intercept_symbols(bitand_4(flags, property_handler_flags::ONLY_INTERCEPT_STRINGS).not());
    obj.set_non_masking(bitand_4(flags, property_handler_flags::NON_MASKING).to_mask_type() != 0);
    obj.set_has_no_side_effect(bitand_4(flags, property_handler_flags::HAS_NO_SIDE_EFFECT).to_mask_type() != 0);
    obj.set_has_dont_delete_property(
        bitand_4(flags, property_handler_flags::HAS_DONT_DELETE_PROPERTY).to_mask_type() != 0,
    );
    if data.base.is_empty() {
        data = Local::<Data>::from_local_primitive(undefined(i_isolate.cast()));
    }
    obj.set_data(Utils::open_direct_handle_data(data.deref()).deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    obj
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_named_interceptor_info(
    i_isolate: Ptr<Isolate>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    remover: Option<unsafe fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    data: Local<Data>,
    flags: Flags<i32, i32, i32>,
) -> DirectHandle<InterceptorInfo> {
    let interceptor = create_interceptor_info_named(
        i_isolate, getter, setter, query, descriptor, remover, enumerator, definer, data, flags,
    );
    interceptor
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_indexed_interceptor_info(
    i_isolate: Ptr<Isolate>,
    getter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    remover: Option<unsafe fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<unsafe fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    data: Local<Data>,
    flags: Flags<i32, i32, i32>,
) -> DirectHandle<InterceptorInfo> {
    let interceptor = create_interceptor_info_indexed(
        i_isolate, getter, setter, query, descriptor, remover, enumerator, definer, data, flags,
    );
    interceptor
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn object_template_set_named_property_handler(
    templ: Ptr<ObjectTemplate>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    remover: Option<unsafe fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    data: Local<Data>,
    flags: PropertyHandlerFlags,
) {
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let cons = ensure_constructor(i_isolate, templ);
    ensure_not_published(cons, c"ObjectTemplateSetNamedPropertyHandler".p());
    let obj = create_named_interceptor_info(
        i_isolate,
        getter,
        setter,
        query,
        descriptor,
        remover,
        enumerator,
        definer,
        data,
        Flags::from_flag(flags),
    );
    FunctionTemplateInfo::set_named_property_handler(
        i_isolate,
        cons,
        DirectHandleUndefinedUnionInterceptorInfo::from_direct_handle_interceptor_info(obj),
    );
}

impl ObjectTemplate {
    /// Sets a named property handler on the object template.
    ///
    /// Whenever a property whose name is a string or a symbol is accessed on
    /// objects created from this object template, the provided callback is
    /// invoked instead of accessing the property directly on the JavaScript
    /// object.
    ///
    /// @param configuration The NamedPropertyHandlerConfiguration that defines the
    /// callbacks to invoke when accessing a property.
    pub unsafe fn set_handler(&self, config: Ptr<NamedPropertyHandlerConfiguration>) {
        object_template_set_named_property_handler(
            self.p(),
            config.getter,
            config.setter,
            config.query,
            config.descriptor,
            config.deleter,
            config.enumerator,
            config.definer,
            config.data,
            config.flags,
        );
    }

    /// Mark object instances of the template as undetectable.
    ///
    /// In many ways, undetectable objects behave as though they are not
    /// there.  They behave like 'undefined' in conditionals and when
    /// printed.  However, properties can be accessed and called as on
    /// normal objects.
    pub unsafe fn mark_as_undetectable(&self) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, self.p());
        ensure_not_published(cons, c"v8::ObjectTemplate::MarkAsUndetectable".p());
        cons.set_undetectable(true);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets access check callback on the object template and enables access
    /// checks.
    ///
    /// When accessing properties on instances of this object template,
    /// the access check callback will be called to determine whether or
    /// not to allow cross-context access to the properties.
    pub unsafe fn set_access_check_callback(
        &self,
        callback: Option<unsafe fn(usize, usize, usize) -> bool>,
        mut data: Local<Value>,
    ) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, self.p());
        ensure_not_published(cons, c"v8::ObjectTemplate::SetAccessCheckCallback".p());
        let info = i_isolate.factory().new_access_check_info();
        let foreign = from_c_data_api_access_check_callback_tag(i_isolate, callback);
        info.set_callback(
            TaggedUnionForeign::from_tagged_union_3(foreign.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if data.base.is_empty() {
            data = Local::<Value>::from_local_primitive(undefined(i_isolate.cast()));
        }
        info.set_data(
            Utils::open_direct_handle_data(data.deref().cast()).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_access_check_info(
            i_isolate,
            cons,
            DirectHandleUndefinedUnionAccessCheckInfo::from_direct_handle_access_check_info(info),
        );
        cons.set_needs_access_check(true);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Like set_access_check_callback but invokes an interceptor on failed access
    /// checks instead of looking up all-can-read properties. You can only use
    /// either this method or set_access_check_callback, but not both at the same
    /// time.
    pub unsafe fn set_access_check_callback_and_handler(
        &self,
        callback: Option<unsafe fn(usize, usize, usize) -> bool>,
        named_handler: Ptr<NamedPropertyHandlerConfiguration>,
        indexed_handler: Ptr<IndexedPropertyHandlerConfiguration>,
        mut data: Local<Value>,
    ) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, self.p());
        ensure_not_published(cons, c"v8::ObjectTemplate::SetAccessCheckCallbackWithHandler".p());
        let info = i_isolate.factory().new_access_check_info();
        let foreign = from_c_data_api_access_check_callback_tag(i_isolate, callback);
        info.set_callback(
            TaggedUnionForeign::from_tagged_union_3(foreign.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let named_interceptor = create_named_interceptor_info(
            i_isolate,
            named_handler.getter,
            named_handler.setter,
            named_handler.query,
            named_handler.descriptor,
            named_handler.deleter,
            named_handler.enumerator,
            named_handler.definer,
            named_handler.data,
            Flags::from_flag(named_handler.flags),
        );
        info.set_named_interceptor(
            TaggedUnionInterceptorInfo::from_tagged(named_interceptor.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let indexed_interceptor = create_indexed_interceptor_info(
            i_isolate,
            indexed_handler.getter,
            indexed_handler.setter,
            indexed_handler.query,
            indexed_handler.descriptor,
            indexed_handler.deleter,
            indexed_handler.enumerator,
            indexed_handler.definer,
            indexed_handler.data,
            Flags::from_flag(indexed_handler.flags),
        );
        if indexed_handler.index_of.is_some() {
            indexed_interceptor.set_indexed_index_of(
                IsolateForSandbox::from_isolate(i_isolate),
                rt::fn_address(indexed_handler.index_of),
            );
        }
        if indexed_handler.iterable_to_list.is_some() {
            indexed_interceptor.set_indexed_iterable_to_list(
                IsolateForSandbox::from_isolate(i_isolate),
                rt::fn_address(indexed_handler.iterable_to_list),
            );
        }
        info.set_indexed_interceptor(
            TaggedUnionInterceptorInfo::from_tagged(indexed_interceptor.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if data.base.is_empty() {
            data = Local::<Value>::from_local_primitive(undefined(i_isolate.cast()));
        }
        info.set_data(
            Utils::open_direct_handle_data(data.deref().cast()).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_access_check_info(
            i_isolate,
            cons,
            DirectHandleUndefinedUnionAccessCheckInfo::from_direct_handle_access_check_info(info),
        );
        cons.set_needs_access_check(true);
    }

    /// Sets an indexed property handler on the object template.
    ///
    /// Whenever an indexed property is accessed on objects created from
    /// this object template, the provided callback is invoked instead of
    /// accessing the property directly on the JavaScript object.
    ///
    /// @param configuration The IndexedPropertyHandlerConfiguration that defines
    /// the callbacks to invoke when accessing a property.
    pub unsafe fn set_handler_indexed_property_handler_configuration(
        &self,
        config: Ptr<IndexedPropertyHandlerConfiguration>,
    ) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, self.p());
        ensure_not_published(cons, c"v8::ObjectTemplate::SetHandler".p());
        let obj = create_indexed_interceptor_info(
            i_isolate,
            config.getter,
            config.setter,
            config.query,
            config.descriptor,
            config.deleter,
            config.enumerator,
            config.definer,
            config.data,
            Flags::from_flag(config.flags),
        );
        if config.index_of.is_some() {
            obj.set_indexed_index_of(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(config.index_of));
        }
        if config.iterable_to_list.is_some() {
            obj.set_indexed_iterable_to_list(
                IsolateForSandbox::from_isolate(i_isolate),
                rt::fn_address(config.iterable_to_list),
            );
        }
        FunctionTemplateInfo::set_indexed_property_handler(
            i_isolate,
            cons,
            DirectHandleUndefinedUnionInterceptorInfo::from_direct_handle_interceptor_info(obj),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets the callback to be used when calling instances created from
    /// this template as a function.  If no callback is set, instances
    /// behave like normal JavaScript objects that cannot be called as a
    /// function.
    pub unsafe fn set_call_as_function_handler(
        &self,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
    ) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, self.p());
        ensure_not_published(cons, c"v8::ObjectTemplate::SetCallAsFunctionHandler".p());
        rt::dcheck!(callback.is_some());
        // This template is just a container for callback and data values and thus
        // it's not supposed to be instantiated. Don't cache it.
        let do_not_cache = true;
        let length: i32 = 0;
        let templ = i_isolate.factory().new_function_template_info(length, do_not_cache);
        templ.set_is_object_template_call_handler(true);
        Utils::to_local_function_template_info(templ).set_call_handler(
            callback,
            data,
            SideEffectType::HasSideEffect,
            Ptr::to(&mut span::<CFunction>::new()),
        );
        FunctionTemplateInfo::set_instance_call_handler(
            i_isolate,
            cons,
            DirectHandleUndefinedUnionFunctionTemplateInfo::from_direct_handle_function_template_info(templ),
        );
    }

    /// Gets the number of internal fields for objects generated from
    /// this template.
    pub unsafe fn internal_field_count(&self) -> i32 {
        Utils::open_direct_handle_object_template(self.p()).embedder_field_count()
    }

    /// Sets the number of internal fields for objects generated from
    /// this template.
    pub unsafe fn set_internal_field_count(&self, value: i32) {
        let i_isolate = Isolate::Current();
        if !Utils::api_check(
            Smi::is_valid(value),
            c"v8::ObjectTemplate::SetInternalFieldCount()".p(),
            c"Invalid embedder field count".p(),
        ) {
            return;
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if value > 0 {
            // The embedder field count is set by the constructor function's
            // construct code, so we ensure that there is a constructor
            // function to do the setting.
            ensure_constructor(i_isolate, self.p());
        }
        Utils::open_direct_handle_object_template(self.p()).set_embedder_field_count(value);
    }

    /// Returns true if the object will be an immutable prototype exotic object.
    pub unsafe fn is_immutable_proto(&self) -> bool {
        Utils::open_direct_handle_object_template(self.p()).immutable_proto()
    }

    /// Makes the ObjectTemplate for an immutable prototype exotic object, with an
    /// immutable __proto__.
    pub unsafe fn set_immutable_proto(&self) {
        let self_ = Utils::open_direct_handle_object_template(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        self_.set_immutable_proto(true);
    }

    pub unsafe fn is_code_like(&self) -> bool { Utils::open_direct_handle_object_template(self.p()).code_like() }

    /// Support for TC39 "dynamic code brand checks" proposal.
    ///
    /// This API allows to mark (& query) objects as "code like", which causes
    /// them to be treated like Strings in the context of eval and function
    /// constructor.
    ///
    /// Reference: https://github.com/tc39/proposal-dynamic-code-brand-checks
    pub unsafe fn set_code_like(&self) {
        let self_ = Utils::open_direct_handle_object_template(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        self_.set_code_like(true);
    }
}

impl DictionaryTemplate {
    /// Creates a new template. Also declares data properties that can be passed
    /// on instantiation of the template. Properties can only be declared on
    /// construction and are then immutable. The values are passed on creating the
    /// object via `new_instance()`.
    ///
    /// \param names the keys that can be passed on instantiation.
    pub unsafe fn make(isolate: Ptr<v8_isolate::Isolate>, names: span<string_view>) -> Local<Self> {
        let i_isolate = isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        Utils::to_local_dictionary_template_info(DictionaryTemplateInfo::create(i_isolate, names.p()))
    }

    /// Creates a new instance of this template.
    ///
    /// \param context The context used to create the dictionary object.
    /// \param property_values Values of properties that were declared using
    ///  `DeclareDataProperties()`. The span only passes values and expectes the
    ///  order to match the declaration. Non-existent properties are signaled via
    ///  empty `MaybeLocal`s.
    pub unsafe fn new_instance(
        &self,
        context: Local<Context>,
        property_values: span<MaybeLocal<Value>>,
    ) -> Local<v8_object::Object> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let self_ = Utils::open_direct_handle_dictionary_template(self.p());
        to_api_handle(DirectHandle::from_direct_handle_js_object(DictionaryTemplateInfo::new_instance(
            Utils::open_direct_handle_context(context.deref()),
            self_,
            property_values.p(),
        )))
    }
}

impl CachedData {
    // --- S c r i p t s ---

    // Internally, UnboundScript and UnboundModuleScript are SharedFunctionInfos,
    // and Script is a JSFunction.

    /// If buffer_policy is BufferNotOwned, the caller keeps the ownership of
    /// data and guarantees that it stays alive until the CachedData object is
    /// destroyed. If the policy is BufferOwned, the given data will be deleted
    /// (with delete[]) when the CachedData object is destroyed.
    pub unsafe fn construct(&self, data_: Ptr<u8>, length_: i32, buffer_policy_: BufferPolicy) {
        self.m().data = data_;
        self.m().length = length_;
        self.m().rejected = false;
        self.m().buffer_policy = buffer_policy_;
    }

    pub unsafe fn destroy(&self) {
        if matches!(self.buffer_policy, BufferPolicy::BufferOwned) {
            if !self.data.is_null() {
                rt::operator_delete_array(self.data.cast::<rt::c_void>());
            }
        }
    }

    /// Check if the CachedData can be loaded in the given isolate.
    pub unsafe fn compatibility_check(&self, isolate: Ptr<v8_isolate::Isolate>) -> CompatibilityCheckResult {
        rt::object!(aligned = AlignedCachedData::construct(self.data, self.length));
        let i_isolate = isolate.cast::<Isolate>();
        let mut result = CompatibilityCheckResult::Success;
        rt::object!(
            scd =
                SerializedCodeData::from_cached_data_without_source(i_isolate.as_local_isolate(), aligned, result.p())
        );
        result
    }
}

impl StreamedSource {
    pub unsafe fn construct_external_source_stream(
        &self,
        mut stream: unique_ptr<ExternalSourceStream, default_delete<ExternalSourceStream>>,
        encoding: StreamedSourceEncoding,
    ) {
        let _stream = rt::guard(stream.p());
        let p = rt::operator_new(size_of::<ScriptStreamingData>()).cast::<ScriptStreamingData>();
        p.construct(
            unique_ptr::<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>::from_unique_ptr(
                stream.p(),
            ),
            encoding,
        );
        self.m().impl_ = unique_ptr::<ScriptStreamingData, default_delete<ScriptStreamingData>>::with_ptr(p);
        self.m().compilation_details = CompilationDetails::new();
        let _cmp = !matches!(encoding, StreamedSourceEncoding::FLEXIBLE_UTF16);
        rt::check!(_cmp, v8_fatal, c"encoding != FLEXIBLE_UTF16");
    }

    pub unsafe fn construct(
        &self,
        mut stream: unique_ptr<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>>,
    ) {
        let _stream = rt::guard(stream.p());
        let p = rt::operator_new(size_of::<ScriptStreamingData>()).cast::<ScriptStreamingData>();
        p.construct(
            unique_ptr::<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>::from_unique_ptr(
                stream.p(),
            ),
            StreamedSourceEncoding::FLEXIBLE_UTF16,
        );
        self.m().impl_ = unique_ptr::<ScriptStreamingData, default_delete<ScriptStreamingData>>::with_ptr(p);
        self.m().compilation_details = CompilationDetails::new();
    }

    pub unsafe fn destroy(&self) { self.impl_.destroy::<(), (), (), ()>(); }
}

impl UnboundScript {
    /// Binds the script to the currently entered context.
    pub unsafe fn bind_to_current_context(&self) -> Local<v8_script::Script> {
        let function_info = Utils::open_direct_handle_unbound_script(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let function: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    i_isolate,
                    function_info,
                    <DirectHandle<contexts::Context>>::from_handle_native_context(i_isolate.native_context())
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        to_api_handle(DirectHandle::from_direct_handle_js_function(function))
    }

    pub unsafe fn get_id(&self) -> i32 { self.script_id() }

    /// A unique id.
    pub unsafe fn script_id(&self) -> i32 {
        let function_info = Utils::open_direct_handle_unbound_script(self.p());
        cast::<Script, HeapObject, _, Tagged<Script>>(function_info.script()).id()
    }

    /// Returns zero based line number of the code_pos location in the script.
    /// -1 will be returned if no information available.
    pub unsafe fn get_line_number(&self, code_pos: i32) -> i32 {
        let obj = Utils::open_direct_handle_unbound_script(self.p());
        if !is_script_heap_object(obj.script()) {
            return -1;
        }
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let script =
            <DirectHandle<Script>>::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(obj.script()), i_isolate);
        Script::get_line_number_script(script, code_pos)
    }

    /// Returns zero based column number of the code_pos location in the script.
    /// -1 will be returned if no information available.
    pub unsafe fn get_column_number(&self, code_pos: i32) -> i32 {
        let obj = Utils::open_direct_handle_unbound_script(self.p());
        if !is_script_heap_object(obj.script()) {
            return -1;
        }
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let script =
            <DirectHandle<Script>>::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(obj.script()), i_isolate);
        Script::get_column_number_script(script, code_pos)
    }

    pub unsafe fn get_script_name(&self) -> Local<Value> {
        let obj = Utils::open_direct_handle_unbound_script(self.p());
        if !is_script_heap_object(obj.script()) {
            return Local::new();
        }
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let name = cast::<Script, HeapObject, _, Tagged<Script>>(obj.script()).name();
        Utils::to_local_object(direct_handle_tagged(name, i_isolate))
    }

    /// Data read from magic sourceURL comments.
    pub unsafe fn get_source_url(&self) -> Local<Value> {
        let obj = Utils::open_direct_handle_unbound_script(self.p());
        if !is_script_heap_object(obj.script()) {
            return Local::new();
        }
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let url = TaggedObject::from_tagged_impl(
            cast::<Script, HeapObject, _, Tagged<Script>>(obj.script()).source_url().base.base,
        );
        Utils::to_local_object(direct_handle_tagged(url, i_isolate))
    }

    /// Data read from magic sourceMappingURL comments.
    pub unsafe fn get_source_mapping_url(&self) -> Local<Value> {
        let obj = Utils::open_direct_handle_unbound_script(self.p());
        if !is_script_heap_object(obj.script()) {
            return Local::new();
        }
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let url = cast::<Script, HeapObject, _, Tagged<Script>>(obj.script()).source_mapping_url();
        Utils::to_local_object(direct_handle_tagged(url, i_isolate))
    }
}

impl UnboundModuleScript {
    /// Data read from magic sourceURL comments.
    pub unsafe fn get_source_url(&self) -> Local<Value> {
        let obj = Utils::open_direct_handle_unbound_module_script(self.p());
        if !is_script_heap_object(obj.script()) {
            return Local::new();
        }
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let url = TaggedObject::from_tagged_impl(
            cast::<Script, HeapObject, _, Tagged<Script>>(obj.script()).source_url().base.base,
        );
        Utils::to_local_object(direct_handle_tagged(url, i_isolate))
    }

    /// A unique id.
    pub unsafe fn script_id(&self) -> i32 {
        let obj = Utils::open_direct_handle_unbound_module_script(self.p());
        if !is_script_heap_object(obj.script()) {
            return Self::NO_SCRIPT_ID;
        }
        cast::<Script, HeapObject, _, Tagged<Script>>(obj.script()).id()
    }

    /// Data read from magic sourceMappingURL comments.
    pub unsafe fn get_source_mapping_url(&self) -> Local<Value> {
        let obj = Utils::open_direct_handle_unbound_module_script(self.p());
        if !is_script_heap_object(obj.script()) {
            return Local::new();
        }
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let url = cast::<Script, HeapObject, _, Tagged<Script>>(obj.script()).source_mapping_url();
        Utils::to_local_object(direct_handle_tagged(url, i_isolate))
    }
}

impl v8_script::Script {
    /// Runs the script returning the resulting value. It will be run in the
    /// context in which it was created (ScriptCompiler::CompileBound or
    /// UnboundScript::bind_to_current_context()).
    pub unsafe fn run(&self, context: Local<Context>) -> MaybeLocal<Value> {
        self.run_with_host_defined_options(context, Local::new())
    }

    pub unsafe fn run_with_host_defined_options(
        &self,
        context: Local<Context>,
        host_defined_options: Local<Data>,
    ) -> MaybeLocal<Value> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<InternalEscapableScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Script_Run
            )
        );
        rt::object!(timer_scope = TimerEventScope::<TimerEventExecute>::construct(i_isolate));
        rt::object!(execute_timer = NestedTimedHistogramScope::construct(i_isolate.counters().execute(), i_isolate));
        let _histogram_timer = rt::scoped(AggregatingHistogramTimerScope::new(i_isolate.counters().compile_lazy()));
        let fun =
            cast::<JSFunction, JSFunction, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_script(self.p()));
        let receiver = DirectHandle::<Object, Handle<Object>>::from_handle_js_global_proxy(i_isolate.global_proxy());
        // TODO(cbruni, chromium:1244145): Remove once migrated to the context.
        let options = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(
                cast::<Script, HeapObject, _, Tagged<Script>>(fun.shared().script()).host_defined_options().base.base,
            ),
            i_isolate,
        );
        api_scope.escape_maybe_value::<MaybeHandle<Object>, Value, Handle<Object>>(Execution::call_script(
            i_isolate, fun, receiver, options,
        ))
    }
}

impl ScriptOrModule {
    /// The name that was passed by the embedder as resource_name to the
    /// ScriptOrigin. This can be either a v8::String or v8::Undefined.
    pub unsafe fn get_resource_name(&self) -> Local<Value> {
        let obj = Utils::open_direct_handle_script_or_module(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        to_api_handle(direct_handle_tagged(obj.resource_name(), i_isolate))
    }

    /// The options that were passed by the embedder as host_defined_options to
    /// the ScriptOrigin.
    pub unsafe fn host_defined_options(&self) -> Local<Data> {
        let obj = Utils::open_direct_handle_script_or_module(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        to_api_handle(DirectHandle::from_direct_handle_fixed_array(direct_handle_tagged(
            obj.host_defined_options(),
            i_isolate,
        )))
    }
}

impl v8_script::Script {
    /// Returns the corresponding context-unbound script.
    pub unsafe fn get_unbound_script(&self) -> Local<UnboundScript> {
        let obj = Utils::open_direct_handle_script(self.p());
        let sfi = <DirectHandle<SharedFunctionInfo>>::with_object(obj.shared(), Isolate::Current());
        // DCHECK(!i::HeapLayout::in_read_only_space(*sfi));
        to_api_handle(DirectHandle::from_direct_handle_shared_function_info(sfi))
    }

    /// Returns the id of the corresponding context-unbound script.
    pub unsafe fn script_id(&self) -> i32 {
        let obj = Utils::open_direct_handle_script(self.p());
        let sfi = obj.shared();
        rt::dcheck!(!HeapLayout::in_read_only_space(sfi.base));
        let script = sfi.script();
        check!(is_script_heap_object(sfi.script()), c"IsScript(sfi->script())");
        cast::<Script, HeapObject, _, Tagged<Script>>(script).id()
    }

    /// The name that was passed by the embedder as resource_name to the
    /// ScriptOrigin. This can be either a v8::String or v8::Undefined.
    pub unsafe fn get_resource_name(&self) -> Local<Value> {
        let func = Utils::open_direct_handle_script(self.p());
        let sfi = func.shared();
        check!(is_script_heap_object(sfi.script()), c"IsScript(sfi->script())");
        let i_isolate = Isolate::Current();
        to_api_handle(direct_handle_tagged(
            cast::<Script, HeapObject, _, Tagged<Script>>(sfi.script()).name(),
            i_isolate,
        ))
    }

    /// If the script was compiled, returns the positions of lazy functions which
    /// were eventually compiled and executed.
    pub unsafe fn get_produced_compile_hints(&self, ret: Ptr<vector<i32, allocator<i32>>>) {
        let func = Utils::open_direct_handle_script(self.p());
        let sfi = func.shared();
        check!(is_script_heap_object(sfi.script()), c"IsScript(sfi->script())");
        let script = cast::<Script, HeapObject, _, Tagged<Script>>(sfi.script());
        let maybe_array_list = TaggedObject::from_tagged_impl(script.compiled_lazy_function_positions().base.base);
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        if !is_undefined_object(maybe_array_list) {
            let array_list = cast::<ArrayList, Object, _, Tagged<ArrayList>>(maybe_array_list);
            ret.reserve(array_list.length() as usize);
            let mut i: i32 = 0;
            while i < array_list.length() {
                let item = array_list.get(i as u32);
                check!(is_smi_object(item), c"IsSmi(item)");
                ret.push_back_move(Smi::to_int(item));
                i += 1;
            }
        }
        core::mem::forget(_result);
    }

    /// Get a compile hints collector object which we can use later for retrieving
    /// compile hints (= positions of lazy functions which were compiled and
    /// executed).
    pub unsafe fn get_compile_hints_collector(&self) -> Local<CompileHintsCollector> {
        let func = Utils::open_direct_handle_script(self.p());
        let i_isolate = Isolate::Current();
        let sfi = func.shared();
        check!(is_script_heap_object(sfi.script()), c"IsScript(sfi->script())");
        let script =
            <DirectHandle<Script>>::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(sfi.script()), i_isolate);
        to_api_handle(DirectHandle::from_direct_handle_script(script))
    }
}

impl CompileHintsCollector {
    /// Returns the positions of lazy functions which were compiled and executed.
    pub unsafe fn get_compile_hints(
        &self,
        ret: Ptr<vector<i32, allocator<i32>>>,
        v8_isolate: Ptr<v8_isolate::Isolate>,
    ) {
        let script = Utils::open_direct_handle_compile_hints_collector(self.p());
        let maybe_array_list = TaggedObject::from_tagged_impl(script.compiled_lazy_function_positions().base.base);
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        if !is_undefined_object(maybe_array_list) {
            let array_list = cast::<ArrayList, Object, _, Tagged<ArrayList>>(maybe_array_list);
            ret.reserve(array_list.length() as usize);
            let mut i: i32 = 0;
            while i < array_list.length() {
                let item = array_list.get(i as u32);
                check!(is_smi_object(item), c"IsSmi(item)");
                ret.push_back_move(Smi::to_int(item));
                i += 1;
            }
        }
        core::mem::forget(_result);
    }
}

impl PrimitiveArray {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, length: i32) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        Utils::api_check(length >= 0, c"v8::PrimitiveArray::New".p(), c"length must be equal or greater than zero".p());
        let array = <DirectHandle<FixedArray>>::from_handle(i_isolate.factory().new_fixed_array(
            length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        to_api_handle(DirectHandle::from_direct_handle_fixed_array(array))
    }

    pub unsafe fn length(&self) -> i32 {
        let len = *Ptr::to(&mut Utils::open_direct_handle_primitive_array(self.p()).ulength()).value_move();
        rt::dcheck!(len <= MAX_INT as u32);
        len as i32
    }

    pub unsafe fn set(&self, v8_isolate: Ptr<v8_isolate::Isolate>, index: i32, item: Local<Primitive>) {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let array = Utils::open_direct_handle_primitive_array(self.p());
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        Utils::api_check(
            index >= 0 && (index as u32) < *Ptr::to(&mut array.ulength()).value_move(),
            c"v8::PrimitiveArray::Set".p(),
            c"index must be greater than or equal to 0 and less than the array length".p(),
        );
        array.set_value(index as u32, Utils::open_direct_handle_primitive(item.deref()).deref_object(), DEFAULT_MODE);
    }

    pub unsafe fn get(&self, v8_isolate: Ptr<v8_isolate::Isolate>, index: i32) -> Local<Primitive> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let array = Utils::open_direct_handle_primitive_array(self.p());
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        Utils::api_check(
            index >= 0 && (index as u32) < *Ptr::to(&mut array.ulength()).value_move(),
            c"v8::PrimitiveArray::Get".p(),
            c"index must be greater than or equal to 0 and less than the array length".p(),
        );
        to_api_handle(direct_handle_tagged(array.get(index as u32), i_isolate))
    }

    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(is_fixed_array(obj.deref_object()), c"v8::PrimitiveArray::Cast".p(), c"Value is not a PrimitiveArray; this is a temporary issue, v8::Data and v8::PrimitiveArray will not be compatible in the future".p());
    }
}

impl v8_data::FixedArray {
    pub unsafe fn length(&self) -> i32 {
        let len = *Ptr::to(&mut Utils::open_direct_handle_fixed_array(self.p()).ulength()).value_move();
        rt::dcheck!(len <= MAX_INT as u32);
        len as i32
    }

    pub unsafe fn get(&self, i: i32) -> Local<Data> {
        let self_ = Utils::open_direct_handle_fixed_array(self.p());
        let i_isolate = Isolate::Current();
        to_api_handle(direct_handle_tagged(self_.get(i as u32), i_isolate))
    }
}

impl ModuleRequest {
    /// Returns the module specifier for this ModuleRequest.
    pub unsafe fn get_specifier(&self) -> Local<v8_primitive::String> {
        let self_ = Utils::open_direct_handle_module_request(self.p());
        let i_isolate = Isolate::Current();
        to_api_handle(DirectHandle::from_direct_handle(direct_handle_tagged(self_.specifier(), i_isolate)))
    }

    /// Returns the module import phase for this ModuleRequest.
    pub unsafe fn get_phase(&self) -> ModuleImportPhase {
        let self_ = Utils::open_direct_handle_module_request(self.p());
        self_.phase()
    }

    /// Returns the source code offset of this module request.
    /// Use Module::source_offset_to_location to convert this to line/column numbers.
    pub unsafe fn get_source_offset(&self) -> i32 {
        Utils::open_direct_handle_module_request(self.p()).position() as i32
    }

    /// Contains the import attributes for this request in the form:
    /// [key1, value1, source_offset1, key2, value2, source_offset2, ...].
    /// The keys and values are of type v8::String, and the source offsets are of
    /// type Int32. Use Module::source_offset_to_location to convert the source
    /// offsets to Locations with line/column numbers.
    ///
    /// All attributes present in the module request will be supplied in this
    /// list, regardless of whether they are supported by the host. Per
    /// https://tc39.es/proposal-import-attributes/#sec-hostgetsupportedimportattributes,
    /// hosts are expected to throw for attributes that they do not support (as
    /// opposed to, for example, ignoring them).
    pub unsafe fn get_import_attributes(&self) -> Local<v8_data::FixedArray> {
        let self_ = Utils::open_direct_handle_module_request(self.p());
        let i_isolate = Isolate::Current();
        to_api_handle(DirectHandle::from_direct_handle_fixed_array(direct_handle_tagged(
            self_.import_attributes(),
            i_isolate,
        )))
    }
}

impl v8_script::Module {
    /// If the module is a Source Text Module, returns the name that was passed
    /// by the embedder as resource_name to the ScriptOrigin. If it's a Synthetic
    /// Module, returns the module_name passed to create_synthetic_module().
    pub unsafe fn get_resource_name(&self) -> Local<Value> {
        let self_ = Utils::open_direct_handle_module(self.p());
        let i_isolate = Isolate::Current();
        let mut synthetic_module = <DirectHandle<SyntheticModule>>::new();
        if try_cast_direct_handle_2::<_, _, CastTraitsSyntheticModule>(self_, synthetic_module.p()) {
            return to_api_handle(DirectHandle::from_direct_handle(direct_handle_tagged(
                synthetic_module.name(),
                i_isolate,
            )));
        }
        let sfi = <DirectHandle<SharedFunctionInfo>>::with_object(
            cast::<SourceTextModule, Module, _, DirectHandle<SourceTextModule>>(self_).get_shared_function_info(),
            i_isolate,
        );
        check!(is_script_heap_object(sfi.script()), c"IsScript(sfi->script())");
        to_api_handle(direct_handle_tagged(
            cast::<Script, HeapObject, _, Tagged<Script>>(sfi.script()).name(),
            i_isolate,
        ))
    }

    /// Returns the module's current status.
    pub unsafe fn get_status(&self) -> ModuleStatus {
        let self_ = Utils::open_direct_handle_module(self.p());
        match self_.status() {
            module::ModuleStatus::Unlinked | module::ModuleStatus::PreLinking => ModuleStatus::Uninstantiated,
            module::ModuleStatus::Linking => ModuleStatus::Instantiating,
            module::ModuleStatus::Linked => ModuleStatus::Instantiated,
            module::ModuleStatus::Evaluating => ModuleStatus::Evaluating,
            // TODO(syg): Expose EvaluatingAsync in API as well.
            module::ModuleStatus::EvaluatingAsync | module::ModuleStatus::Evaluated => ModuleStatus::Evaluated,
            module::ModuleStatus::EvaluatedError => ModuleStatus::Errored,
        }
    }

    /// For a module in Errored status, this returns the corresponding exception.
    pub unsafe fn get_exception(&self) -> Local<Value> {
        Utils::api_check(
            matches!(self.get_status(), ModuleStatus::Errored),
            c"v8::Module::GetException".p(),
            c"Module status must be kErrored".p(),
        );
        let self_ = Utils::open_direct_handle_module(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        to_api_handle(direct_handle_tagged(self_.get_exception(), i_isolate))
    }

    /// Returns the ModuleRequests for this module.
    pub unsafe fn get_module_requests(&self) -> Local<v8_data::FixedArray> {
        let self_ = Utils::open_direct_handle_module(self.p());
        let i_isolate = Isolate::Current();
        if is_synthetic_module(self_.deref().base) {
            // Synthetic modules are leaf nodes in the module graph. They have no
            // ModuleRequests.
            to_api_handle::<v8_data::FixedArray>(DirectHandle::from_handle_fixed_array(
                i_isolate.factory().empty_fixed_array(),
            ))
        } else {
            to_api_handle::<v8_data::FixedArray>(DirectHandle::from_direct_handle_fixed_array(direct_handle_tagged(
                cast::<SourceTextModule, Module, _, DirectHandle<SourceTextModule>>(self_).info().module_requests(),
                i_isolate,
            )))
        }
    }

    /// For the given source text offset in this module, returns the corresponding
    /// Location with line and column numbers.
    pub unsafe fn source_offset_to_location(&self, offset: i32) -> Location {
        let self_ = Utils::open_direct_handle_module(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        Utils::api_check(
            is_source_text_module_heap_object(self_.deref().base),
            c"v8::Module::SourceOffsetToLocation".p(),
            c"v8::Module::SourceOffsetToLocation must be used on an SourceTextModule".p(),
        );
        let script = <DirectHandle<Script>>::with_object(
            cast::<SourceTextModule, Module, _, DirectHandle<SourceTextModule>>(self_).get_script(),
            i_isolate,
        );
        let mut info = ScriptPositionInfo::new();
        Script::get_position_info_script(script, offset, info.p(), OffsetFlag::WithOffset);
        Location::new(info.line, info.column)
    }

    /// Returns the namespace object of this module.
    ///
    /// The module's status must be at least Instantiated.
    pub unsafe fn get_module_namespace(&self, phase: ModuleImportPhase) -> Local<Value> {
        Utils::api_check(
            self.get_status() as i32 >= ModuleStatus::Instantiated as i32,
            c"v8::Module::GetModuleNamespace".p(),
            c"v8::Module::GetModuleNamespace must be used on an instantiated module".p(),
        );
        let self_ = Utils::open_handle_module(self.p());
        let i_isolate = Isolate::Current();
        let module_namespace = Module::get_module_namespace(i_isolate, self_, phase);
        to_api_handle(DirectHandle::from_direct_handle_js_module_namespace(module_namespace))
    }

    /// Returns the corresponding context-unbound module script.
    ///
    /// The module must be unevaluated, i.e. its status must not be Evaluating,
    /// Evaluated or Errored.
    pub unsafe fn get_unbound_module_script(&self) -> Local<UnboundModuleScript> {
        let self_ = Utils::open_direct_handle_module(self.p());
        Utils::api_check(
            is_source_text_module_heap_object(self_.deref().base),
            c"v8::Module::GetUnboundModuleScript".p(),
            c"v8::Module::GetUnboundModuleScript must be used on an SourceTextModule".p(),
        );
        let i_isolate = Isolate::Current();
        to_api_handle(DirectHandle::from_direct_handle_shared_function_info(direct_handle_tagged(
            cast::<SourceTextModule, Module, _, DirectHandle<SourceTextModule>>(self_).get_shared_function_info(),
            i_isolate,
        )))
    }

    /// Returns the underlying script's id.
    ///
    /// The module must be a SourceTextModule and must not have a Errored status.
    pub unsafe fn script_id(&self) -> i32 {
        let self_ = Utils::open_direct_handle_module(self.p()).deref();
        Utils::api_check(
            is_source_text_module_heap_object(self_.base),
            c"v8::Module::ScriptId".p(),
            c"v8::Module::ScriptId must be used on an SourceTextModule".p(),
        );
        cast::<SourceTextModule, Module, _, Tagged<SourceTextModule>>(self_).get_script().id()
    }

    /// Returns whether this module is individually asynchronous (for example,
    /// if it's a Source Text Module Record containing a top-level await).
    /// See [[HasTLA]] in https://tc39.es/ecma262/#sec-cyclic-module-records
    pub unsafe fn has_top_level_await(&self) -> bool {
        let self_ = Utils::open_direct_handle_module(self.p()).deref();
        if !is_source_text_module_heap_object(self_.base) {
            return false;
        }
        cast::<SourceTextModule, Module, _, Tagged<SourceTextModule>>(self_).has_toplevel_await()
    }

    /// Returns whether this module or any of its requested modules is async,
    /// i.e. contains top-level await.
    ///
    /// The module's status must be at least Instantiated.
    pub unsafe fn is_graph_async(&self) -> bool {
        Utils::api_check(
            self.get_status() as i32 >= ModuleStatus::Instantiated as i32,
            c"v8::Module::IsGraphAsync".p(),
            c"v8::Module::IsGraphAsync must be used on an instantiated module".p(),
        );
        let self_ = Utils::open_direct_handle_module(self.p()).deref();
        let i_isolate = Isolate::Current();
        self_.is_graph_async(i_isolate)
    }

    /// Returns whether the module is a SourceTextModule.
    pub unsafe fn is_source_text_module(&self) -> bool {
        let self_ = Utils::open_direct_handle_module(self.p());
        is_source_text_module_heap_object(self_.deref().base)
    }

    /// Returns whether the module is a SyntheticModule.
    pub unsafe fn is_synthetic_module(&self) -> bool {
        let self_ = Utils::open_direct_handle_module(self.p());
        is_synthetic_module(self_.deref().base)
    }

    /// Returns the identity hash for this object.
    pub unsafe fn get_identity_hash(&self) -> i32 {
        let self_ = Utils::open_direct_handle_module(self.p());
        self_.hash()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Similar to the variant that takes resolve_module_callback and
    /// ResolveSourceCallback, but uses the index into the array that is returned
    /// by get_module_requests() instead of the specifier and import attributes to
    /// identify the requests.
    pub unsafe fn instantiate_module(
        &self,
        context: Local<Context>,
        module_callback: Option<unsafe fn(usize, usize, usize) -> MaybeLocal<Self>>,
        source_callback: Option<unsafe fn(usize, usize, usize) -> MaybeLocal<v8_object::Object>>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Module_InstantiateModule
            )
        );
        let callbacks = UserResolveCallbacks::new();
        callbacks.module_callback_by_index().write_unaligned(module_callback);
        callbacks.source_callback_by_index().write_unaligned(source_callback);
        if !Module::instantiate(i_isolate, Utils::open_handle_module(self.p()), context, callbacks.p()) {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Instantiates the module and its dependencies.
    ///
    /// Returns an empty Maybe<bool> if an exception occurred during
    /// instantiation. (In the case where the callback throws an exception, that
    /// exception is propagated.)
    pub unsafe fn instantiate_module_2(
        &self,
        context: Local<Context>,
        module_callback: Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<Self>>,
        source_callback: Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<v8_object::Object>>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Module_InstantiateModule
            )
        );
        let callbacks = UserResolveCallbacks::new();
        callbacks.module_callback().write_unaligned(module_callback);
        callbacks.source_callback().write_unaligned(source_callback);
        if !Module::instantiate(i_isolate, Utils::open_handle_module(self.p()), context, callbacks.p()) {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }

    /// Evaluates the module and its dependencies.
    ///
    /// If status is Instantiated, run the module's code and return a Promise
    /// object. On success, set status to Evaluated and resolve the Promise with
    /// the completion value; on failure, set status to Errored and reject the
    /// Promise with the error.
    ///
    /// If is_graph_async() is false, the returned Promise is settled.
    pub unsafe fn evaluate(&self, context: Local<Context>) -> MaybeLocal<Promise> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<InternalEscapableScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Module_Evaluate
            )
        );
        rt::object!(timer_scope = TimerEventScope::<TimerEventExecute>::construct(i_isolate));
        rt::object!(execute_timer = NestedTimedHistogramScope::construct(i_isolate.counters().execute(), i_isolate));
        let _timer = rt::scoped(AggregatingHistogramTimerScope::new(i_isolate.counters().compile_lazy()));
        let self_ = Utils::open_handle_module(self.p());
        Utils::api_check(
            self_.status() as i32 >= module::ModuleStatus::Linked as i32,
            c"Module::Evaluate".p(),
            c"Expected instantiated module".p(),
        );
        api_scope.escape_maybe_value::<MaybeDirectHandle<JSPromise>, Promise, Handle_2<JSPromise>>(Module::evaluate(
            i_isolate,
            self_,
            true,
            Ptr::null(),
        ))
    }

    /// Evaluates async dependencies of a module and defer its evaluation
    ///
    /// It implements 13.3.10.4.1 ContinueDynamicImport, Step 6.e.
    /// (https://tc39.es/proposal-defer-import-eval/#sec-ContinueDynamicImport).
    /// This will gather all async dependencies of this module and trigger their
    /// evaluation. It returns a Promise that is similar to a Promise.all for all
    /// modules that are going to be evaluated. This module and its sync
    /// dependencies are not going to be evaluated.
    pub unsafe fn evaluate_for_import_defer(&self, context: Local<Context>) -> MaybeLocal<Promise> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<InternalEscapableScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Module_Evaluate
            )
        );
        let self_ = Utils::open_handle_module(self.p());
        rt::object!(zone = Zone::construct(i_isolate.allocator(), c"EvaluateForImportDefer".p()));
        let mut evaluation_list = ZoneVector::<Handle_2<SourceTextModule>>::new(zone);
        rt::object!(seen_modules = UnorderedModuleSet::construct(zone));
        rt::object!(evaluation_set = UnorderedModuleSet::construct(zone));
        if is_source_text_module_heap_object(self_.deref().base) {
            SourceTextModule::gather_asynchronous_transitive_dependencies(
                i_isolate,
                self_,
                evaluation_set,
                evaluation_list.p(),
                seen_modules,
            );
        }
        if evaluation_list.empty() {
            let module_namespace = self.get_module_namespace(ModuleImportPhase::Defer);
            let module_resolver = Ptr::to(&mut PromiseResolver::make(context)).to_local_checked();
            module_resolver.resolve(context, module_namespace).to_checked();
            return MaybeLocal::from_local(api_scope.escape::<Promise>(module_resolver.get_promise()));
        }
        rt::scoped!(DirectHandleVector<JSPromise>, promises = <DirectHandleVector<JSPromise>>::new(i_isolate));
        let mut i: usize = 0;
        while i < evaluation_list.size() {
            let dep_module = Handle_2::<Module>::from_handle(*evaluation_list.index_mut(i));
            let v8_dep_module = Utils::to_local::<Module, _, Self>(dep_module);
            let maybe_eval_result = MaybeLocal::from_maybe_local(v8_dep_module.evaluate(context));
            if maybe_eval_result.is_empty() {
                return api_scope.escape_maybe::<Promise>(MaybeLocal::<Promise>::new());
            }
            let eval_result = maybe_eval_result.to_local_checked();
            check!(eval_result.is_promise(), c"eval_result->IsPromise()");
            let promise_handle = Utils::open_direct_handle_promise(eval_result.as_promise().deref());
            promises.push_back(promise_handle);
            i += 1;
        }
        // TODO(caiolima): The call to native Promise "then" is yet to be approved
        // on https://github.com/tc39/proposal-defer-import-eval/pull/77. Revisit it
        // after a decision is made.
        let maybe_promise_all_result = JSPromise::perform_promise_all(i_isolate, promises.p());
        if maybe_promise_all_result.is_null() {
            return api_scope.escape_maybe::<Promise>(MaybeLocal::<Promise>::new());
        }
        MaybeLocal::from_local(
            api_scope.escape::<Promise>(Utils::to_local::<JSPromise, _, Promise>(
                maybe_promise_all_result.to_handle_checked(),
            )),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Creates a new SyntheticModule with the specified export names, where
    /// evaluation_steps will be executed upon module evaluation.
    /// export_names must not contain duplicates.
    /// module_name is used solely for logging/debugging and doesn't affect module
    /// behavior.
    pub unsafe fn create_synthetic_module(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        module_name: Local<v8_primitive::String>,
        export_names: Ptr<span<Local<v8_primitive::String>>>,
        evaluation_steps: Option<unsafe fn(usize, usize) -> MaybeLocal<Promise>>,
        host_defined_options: Local<Data>,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let i_module_name = Utils::open_direct_handle_string(module_name.deref());
        let i_export_names = <DirectHandle<FixedArray>>::from_handle(i_isolate.factory().new_fixed_array(
            export_names.size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let i_export_names_len = *Ptr::to(&mut i_export_names.ulength()).value_move();
        for i in 0..i_export_names_len {
            let str_ = i_isolate.factory().internalize_string_direct_handle_string(Utils::open_direct_handle_string(
                (*export_names.index(i as usize)).deref(),
            ));
            i_export_names.set_value(i, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
        }
        let i_host_defined_options: DirectHandle<Object, Handle<Object>> = if host_defined_options.base.is_empty() {
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(i_isolate.factory().undefined_value())
        } else {
            Utils::open_direct_handle_data(host_defined_options.deref())
        };
        Utils::to_local_module(<DirectHandle<Module>>::from_handle_synthetic_module(
            i_isolate.factory().new_synthetic_module(
                i_module_name,
                i_export_names,
                evaluation_steps,
                i_host_defined_options,
            ),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// TODO(https://crbug.com/545375591): Advance to V8_DEPRECATED and then remove
    /// this overload once all embedders have been migrated to the one above.
    pub unsafe fn create_synthetic_module_2(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        module_name: Local<v8_primitive::String>,
        export_names: Ptr<span<Local<v8_primitive::String>>>,
        evaluation_steps: Option<unsafe fn(usize, usize) -> MaybeLocal<Value>>,
        host_defined_options: Local<Data>,
    ) -> Local<Self> {
        // TODO(https://crbug.com/545375591): Remove once
        // LegacySyntheticModuleEvaluationSteps is gone.

        // Cast from 'v8::MaybeLocal<v8::Value> (*)(v8::Local<v8::Context>,
        // v8::Local<v8::Module>)' to 'v8::MaybeLocal<v8::Promise>
        // (*)(v8::Local<v8::Context>, v8::Local<v8::Module>)'. Both return types are
        // pointer-sized, trivially copyable handle wrappers, so they share the same
        // representation. SyntheticModule::evaluate() checks at runtime that the
        // returned value really is a Promise.
        let promise_returning_steps: Option<unsafe fn(usize, usize) -> MaybeLocal<Promise>> =
            rt::bit_cast(evaluation_steps);
        Self::create_synthetic_module(
            v8_isolate,
            module_name,
            export_names,
            promise_returning_steps,
            host_defined_options,
        )
    }

    /// Returns the host defined options set during create_synthetic_module().
    /// Must only be called on SyntheticModules.
    pub unsafe fn get_synthetic_module_host_defined_options(&self) -> Local<Data> {
        let self_ = Utils::open_direct_handle_module(self.p());
        let i_isolate = Isolate::Current();
        Utils::api_check(
            is_synthetic_module(self_.deref().base),
            c"v8::Module::GetSyntheticModuleHostDefinedOptions".p(),
            c"v8::Module::GetSyntheticModuleHostDefinedOptions must only be called on a SyntheticModule".p(),
        );
        to_api_handle(direct_handle_tagged(
            cast::<SyntheticModule, Module, _, DirectHandle<SyntheticModule>>(self_).host_defined_options(),
            i_isolate,
        ))
    }

    /// Set this module's exported value for the name export_name to the specified
    /// export_value. This method must be called only on Modules created via
    /// create_synthetic_module.  An error will be thrown if export_name is not one
    /// of the export_names that were passed in that create_synthetic_module call.
    /// Returns just(true) on success, Nothing<bool>() if an error was thrown.
    pub unsafe fn set_synthetic_module_export(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        export_name: Local<v8_primitive::String>,
        export_value: Local<Value>,
    ) -> Maybe<bool> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let i_export_name = Utils::open_direct_handle_string(export_name.deref());
        let i_export_value = Utils::open_direct_handle_data(export_value.deref().cast());
        let self_ = Utils::open_direct_handle_module(self.p());
        Utils::api_check(
            is_synthetic_module(self_.deref().base),
            c"v8::Module::SyntheticModuleSetExport".p(),
            c"v8::Module::SyntheticModuleSetExport must only be called on a SyntheticModule".p(),
        );
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                i_isolate,
                v8_isolate.get_current_context(),
                RuntimeCallCounterId::API_Module_SetSyntheticModuleExport
            )
        );
        if SyntheticModule::set_export(
            i_isolate,
            cast::<SyntheticModule, Module, _, _>(self_),
            i_export_name,
            i_export_value,
        )
        .is_nothing()
        {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }

    /// Search the modules requested directly or indirectly by the module for
    /// any top-level await that has not yet resolved. If there is any, the
    /// returned pair of vectors (of equal size) contain the unresolved module
    /// and corresponding message with the pending top-level await.
    /// An embedder may call this before exiting to improve error messages.
    pub unsafe fn get_stalled_top_level_await_messages(
        &self,
        ret: Ptr<pair<LocalVector<Self>, LocalVector<Message>>>,
        isolate: Ptr<v8_isolate::Isolate>,
    ) {
        let i_isolate = isolate.cast::<Isolate>();
        let self_ = Utils::open_direct_handle_module(self.p());
        Utils::api_check(
            is_source_text_module_heap_object(self_.deref().base),
            c"v8::Module::GetStalledTopLevelAwaitMessages".p(),
            c"v8::Module::GetStalledTopLevelAwaitMessages must only be called on a SourceTextModule".p(),
        );
        rt::object!(
            pair<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>>,
            stalled_awaits = cast::<SourceTextModule, Module, _, DirectHandle<SourceTextModule>>(self_)
                .get_stalled_top_level_await_messages(i_isolate)
        );
        rt::scoped!(LocalVector<Self>, modules = LocalVector::<Self>::new(isolate));
        let stalled_awaits_count = stalled_awaits.first.size();
        if stalled_awaits_count > 0 {
            modules.reserve(stalled_awaits_count);
            let begin = stalled_awaits.first.begin();
            let end = stalled_awaits.first.end();
            while !begin.eq(end.p()) {
                let module = *begin.deref();
                modules.push_back(to_api_handle::<Self>(
                    DirectHandle::<Object, Handle<Object>>::from_direct_handle_source_text_module(module),
                ));
                begin.inc();
            }
        }
        rt::scoped!(LocalVector<Message>, messages = LocalVector::<Message>::new(isolate));
        let stalled_awaits_count = stalled_awaits.second.size();
        if stalled_awaits_count > 0 {
            messages.reserve(stalled_awaits_count);
            let begin = stalled_awaits.second.begin();
            let end = stalled_awaits.second.end();
            while !begin.eq(end.p()) {
                let message = *begin.deref();
                messages.push_back(to_api_handle::<Message>(
                    DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_message_object(message),
                ));
                begin.inc();
            }
        }
        *ret.m() = pair::with_u1_6(modules.p(), messages.p());
    }
}

pub unsafe fn get_script_details(
    i_isolate: Ptr<Isolate>,
    resource_name: Local<Value>,
    resource_line_offset: i32,
    resource_column_offset: i32,
    source_map_url: Local<Value>,
    host_defined_options: Local<Data>,
    origin_options: ScriptOriginOptions,
) -> ScriptDetails {
    let mut script_details =
        ScriptDetails::with_script_name(Utils::open_handle_data(resource_name.deref().cast()), origin_options);
    script_details.line_offset = resource_line_offset;
    script_details.column_offset = resource_column_offset;
    script_details.host_defined_options =
        MaybeHandle::<Object>::from_handle_2(if host_defined_options.base.is_empty() {
            Handle::<Object>::from_handle(i_isolate.factory().empty_fixed_array())
        } else {
            Utils::open_handle_data(host_defined_options.deref())
        });
    if !source_map_url.base.is_empty() {
        script_details.source_map_url =
            MaybeHandle::from_handle_2(Utils::open_handle_data(source_map_url.deref().cast()));
    }
    script_details
}

#[cfg(not(feature = "libv8.so"))]
impl ScriptCompiler {
    pub unsafe fn compile_unbound_internal(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        source: Ptr<ScriptCompilerSource>,
        options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
    ) -> MaybeLocal<UnboundScript> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<InternalEscapableScope>::construct(
                i_isolate,
                v8_isolate.get_current_context(),
                RuntimeCallCounterId::API_ScriptCompiler_CompileUnbound
            )
        );
        let str_ = Utils::open_handle_ptr(source.source_string.deref());
        let mut result = <DirectHandle<SharedFunctionInfo>>::new();
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC2712.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.compile".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC2712.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileScript".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"V8.CompileScript".p(), h);
        }
        let script_details = get_script_details(
            i_isolate,
            source.resource_name,
            source.resource_line_offset,
            source.resource_column_offset,
            source.source_map_url,
            source.host_defined_options,
            source.resource_options,
        );
        let maybe_function_info: MaybeDirectHandle<SharedFunctionInfo>;
        if (options & Self::CONSUME_CODE_CACHE) as i32 != 0 {
            if source.consume_cache_task.to_bool() {
                // Take ownership of the internal deserialization task and clear it off
                // the consume task on the source.
                // DCHECK_NOT_NULL(source->consume_cache_task->impl_);
                rt::scoped!(unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>, deserialize_task = unique_ptr::new_move(source.consume_cache_task.impl_.p()));
                maybe_function_info = Compiler::get_shared_function_info_for_script_with_deserialize_task(
                    i_isolate,
                    str_,
                    script_details.p(),
                    deserialize_task.get(),
                    options,
                    no_cache_reason,
                    NativesFlag::NOT_NATIVES_CODE,
                    source.compilation_details.p(),
                );
                source.cached_data.m().rejected = deserialize_task.rejected();
            } else {
                // DCHECK(source->cached_data);
                // AlignedCachedData takes care of pointer-aligning the data.
                rt::scoped!(unique_ptr<AlignedCachedData, default_delete<AlignedCachedData>>, cached_data = make_unique_aligned_cached_data(source.cached_data.data, source.cached_data.length));
                maybe_function_info = Compiler::get_shared_function_info_for_script_with_cached_data(
                    i_isolate,
                    str_,
                    script_details.p(),
                    cached_data.get(),
                    options,
                    no_cache_reason,
                    NativesFlag::NOT_NATIVES_CODE,
                    source.compilation_details.p(),
                );
                source.cached_data.m().rejected = cached_data.rejected();
            }
        } else if (options & Self::CONSUME_COMPILE_HINTS) as i32 != 0 {
            maybe_function_info = Compiler::get_shared_function_info_for_script_with_compile_hints(
                i_isolate,
                str_,
                script_details.p(),
                source.compile_hint_callback,
                source.compile_hint_callback_data,
                options,
                no_cache_reason,
                NativesFlag::NOT_NATIVES_CODE,
                source.compilation_details.p(),
            );
        } else {
            // Compile without any cache.
            maybe_function_info = Compiler::get_shared_function_info_for_script(
                i_isolate,
                str_,
                script_details.p(),
                options,
                no_cache_reason,
                NativesFlag::NOT_NATIVES_CODE,
                source.compilation_details.p(),
            );
        }
        if !maybe_function_info.to_handle(result.p()) {
            return MaybeLocal::new();
        }
        // DCHECK(!i::HeapLayout::in_read_only_space(*result));
        MaybeLocal::from_local(api_scope.escape::<UnboundScript>(to_api_handle::<UnboundScript>(
            DirectHandle::from_direct_handle_shared_function_info(result),
        )))
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC2712: rt::Global<isize> = rt::Global::new(0);

impl ScriptCompiler {
    /// Compiles the specified script (context-independent).
    /// Cached data as part of the source object can be optionally produced to be
    /// consumed later to speed up compilation of identical source scripts.
    ///
    /// Note that when producing cached data, the source must point to NULL for
    /// cached data. When consuming cached data, the cached data must have been
    /// produced by the same version of V8, and the embedder needs to ensure the
    /// cached data is the correct one for the given script.
    ///
    /// \param source Script source code.
    /// \return Compiled script object (context independent; for running it must be
    ///  bound to a context).
    pub unsafe fn compile_unbound_script(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        source: Ptr<ScriptCompilerSource>,
        options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
    ) -> MaybeLocal<UnboundScript> {
        Utils::api_check(
            !source.get_resource_options().is_module(),
            c"v8::ScriptCompiler::CompileUnboundScript".p(),
            c"v8::ScriptCompiler::CompileModule must be used to compile modules".p(),
        );
        Self::compile_unbound_internal(v8_isolate, source, options, no_cache_reason)
    }

    /// Compiles the specified script (bound to current context).
    ///
    /// \param source Script source code.
    /// \param pre_data Pre-parsing data, as obtained by ScriptData::PreCompile()
    ///  using pre_data speeds compilation if it's done multiple times.
    ///  Owned by caller, no references are kept when this function returns.
    /// \return Compiled script object, bound to the context that was active
    ///  when this function was called. When run it will always use this
    ///  context.
    pub unsafe fn compile(
        context: Local<Context>,
        source: Ptr<ScriptCompilerSource>,
        options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
    ) -> MaybeLocal<v8_script::Script> {
        Utils::api_check(
            !source.get_resource_options().is_module(),
            c"v8::ScriptCompiler::Compile".p(),
            c"v8::ScriptCompiler::CompileModule must be used to compile modules".p(),
        );
        let isolate = v8_isolate::Isolate::get_current();
        let maybe = Self::compile_unbound_internal(isolate, source, options, no_cache_reason);
        let mut result = Local::<UnboundScript>::new();
        if !maybe.to_local(result.p()) {
            return MaybeLocal::new();
        }
        rt::object!(scope = ContextScope::construct(context));
        MaybeLocal::from_local(result.bind_to_current_context())
    }

    /// Compile an ES module, returning a Module that encapsulates
    /// the compiled code.
    ///
    /// Corresponds to the ParseModule abstract operation in the
    /// ECMAScript specification.
    pub unsafe fn compile_module(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        source: Ptr<ScriptCompilerSource>,
        options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
    ) -> MaybeLocal<v8_script::Module> {
        Utils::api_check(
            Self::compile_options_is_valid(options),
            c"v8::ScriptCompiler::CompileModule".p(),
            c"Invalid CompileOptions".p(),
        );
        Utils::api_check(
            source.get_resource_options().is_module(),
            c"v8::ScriptCompiler::CompileModule".p(),
            c"Invalid ScriptOrigin: is_module must be true".p(),
        );
        let maybe = Self::compile_unbound_internal(v8_isolate, source, options, no_cache_reason);
        let mut unbound = Local::<UnboundScript>::new();
        if !maybe.to_local(unbound.p()) {
            return MaybeLocal::new();
        }
        let shared = Utils::open_direct_handle_unbound_script(unbound.deref());
        let i_isolate = v8_isolate.cast::<Isolate>();
        MaybeLocal::from_local(to_api_handle::<v8_script::Module>(
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_source_text_module(
                i_isolate.factory().new_source_text_module(shared),
            ),
        ))
    }

    /// Compile a function for a given context. This is equivalent to running
    ///
    /// with (obj) {
    ///  return function(args) { ... }
    /// }
    ///
    /// It is possible to specify multiple context extensions (obj in the above
    /// example).
    pub unsafe fn compile_function(
        v8_context: Local<Context>,
        source: Ptr<ScriptCompilerSource>,
        arguments_count: usize,
        arguments: Ptr<Local<v8_primitive::String>>,
        context_extension_count: usize,
        context_extensions: Ptr<Local<v8_object::Object>>,
        options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
    ) -> MaybeLocal<Function> {
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(
                v8_context,
                RuntimeCallCounterId::API_ScriptCompiler_CompileFunction
            )
        );
        let i_isolate = api_scope.i_isolate();
        rt::dcheck!(
            options == Self::CONSUME_CODE_CACHE
                || options == Self::EAGER_COMPILE
                || options == Self::NO_COMPILE_OPTIONS
        );
        let mut context = <DirectHandle<contexts::Context>>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(v8_context.deref()),
        );
        // DCHECK(IsNativeContext(*context));
        let arguments_list =
            i_isolate.factory().new_fixed_array(arguments_count as u32, AllocationType::Young, AllocationHint::new());
        for i in 0..arguments_count as i32 {
            let argument = Utils::open_direct_handle_string((*arguments.offset(i as isize)).deref());
            if !String::is_identifier(i_isolate, argument) {
                return MaybeLocal::new();
            }
            arguments_list.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(argument.deref().base.base),
                DEFAULT_MODE,
            );
        }
        for i in 0..context_extension_count {
            let extension = Utils::open_direct_handle_object((*context_extensions.add(i)).deref());
            if !is_js_object_heap_object(extension.deref().base) {
                return MaybeLocal::new();
            }
            context = <DirectHandle<contexts::Context>>::from_handle(i_isolate.factory().new_with_context(
                context,
                ScopeInfo::create_for_with_scope(
                    i_isolate,
                    MaybeDirectHandle::from_handle::<ScopeInfo, Handle_2<ScopeInfo>>(
                        if is_native_context_heap_object(context.deref().base) {
                            Handle_2::<ScopeInfo>::null()
                        } else {
                            Handle_2::with_object(context.scope_info(), i_isolate)
                        },
                    ),
                ),
                extension,
            ));
        }
        let mut script_details = get_script_details(
            i_isolate,
            source.resource_name,
            source.resource_line_offset,
            source.resource_column_offset,
            source.source_map_url,
            source.host_defined_options,
            source.resource_options,
        );
        script_details.wrapped_arguments = MaybeHandle::<FixedArray>::from_handle(arguments_list);
        rt::scoped!(unique_ptr<AlignedCachedData, default_delete<AlignedCachedData>>, cached_data = unique_ptr::<AlignedCachedData, default_delete<AlignedCachedData>>::new());
        if (options & Self::CONSUME_CODE_CACHE) as i32 != 0 {
            // DCHECK(source->cached_data);
            // ScriptData takes care of pointer-aligning the data.
            cached_data.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<AlignedCachedData>()).cast::<AlignedCachedData>();
                p.construct(source.cached_data.data, source.cached_data.length);
                p
            });
        }
        let mut result = <DirectHandle<JSFunction>>::new();
        let has_exception = !Compiler::get_wrapped_function(
            i_isolate,
            Utils::open_handle_ptr(source.source_string.deref()),
            context,
            script_details.p(),
            cached_data.get(),
            options,
            no_cache_reason,
        )
        .to_handle(result.p());
        if (options & Self::CONSUME_CODE_CACHE) as i32 != 0 {
            source.cached_data.m().rejected = cached_data.rejected();
        }
        if has_exception {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(
            api_scope
                .escape::<Function>(Utils::callable_to_local(DirectHandle::from_direct_handle_js_function(result))),
        )
    }
}

impl ScriptStreamingTask {
    pub unsafe fn run(&self) { self.data.task.run(); }
}

#[cfg(not(feature = "libv8.so"))]
impl ScriptCompiler {
    /// Returns a task which streams script data into V8, or NULL if the script
    /// cannot be streamed. The user is responsible for running the task on a
    /// background thread and deleting it. When ran, the task starts parsing the
    /// script, and it will request data from the StreamedSource as needed. When
    /// ScriptStreamingTask::Run exits, all data has been streamed and the script
    /// can be compiled (see Compile below).
    ///
    /// This API allows to start the streaming with as little data as possible, and
    /// the remaining data (for example, the ScriptOrigin) is passed to Compile.
    pub unsafe fn start_streaming(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        source: Ptr<StreamedSource>,
        type_: v8_script::ScriptType,
        options: ScriptCompilerCompileOptions,
        compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: Ptr<rt::c_void>,
    ) -> Ptr<ScriptStreamingTask> {
        Utils::api_check(
            Self::compile_options_is_valid(options),
            c"v8::ScriptCompiler::StartStreaming".p(),
            c"Invalid CompileOptions".p(),
        );
        if !V8_FLAGS.script_streaming.to_value() {
            return Ptr::null();
        }
        let i_isolate = v8_isolate.cast::<Isolate>();
        let data = source.impl_();
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = make_unique_background_compile_task(data, i_isolate, type_, options, source.compilation_details(), compile_hint_callback, compile_hint_callback_data));
        data.task.assign_move::<(), (), ()>(task.p());
        rt::new_at(
            rt::operator_new(size_of::<ScriptStreamingTask>()).cast::<ScriptStreamingTask>(),
            ScriptStreamingTask::new(data),
        )
    }
}

impl ConsumeCodeCacheTask {
    pub unsafe fn construct(
        &self,
        mut impl_: unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>,
    ) {
        let _impl = rt::guard(impl_.p());
        self.m().impl_ = unique_ptr::new_move(impl_.p());
    }

    pub unsafe fn destroy(&self) { self.impl_.destroy::<(), (), (), ()>(); }

    pub unsafe fn run(&self) { self.impl_.run(); }

    /// Provides the source text string and origin information to the consumption
    /// task. May be called before, during, or after Run(). This step checks
    /// whether the script matches an existing script in the Isolate's
    /// compilation cache. To check whether such a script was found, call
    /// should_merge_with_existing_script.
    ///
    /// The Isolate provided must be the same one used during
    /// start_consuming_code_cache and must be currently entered on the thread that
    /// calls this function. The source text and origin provided in this step
    /// must precisely match those used later in the ScriptCompiler::Source that
    /// will contain this ConsumeCodeCacheTask.
    pub unsafe fn source_text_available(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        source_text: Local<v8_primitive::String>,
        origin: Ptr<ScriptOrigin>,
    ) {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let str_ = Utils::open_handle_ptr(source_text.deref());
        let script_details = get_script_details(
            i_isolate,
            origin.resource_name(),
            origin.line_offset(),
            origin.column_offset(),
            origin.source_map_url(),
            origin.get_host_defined_options(),
            origin.options(),
        );
        self.impl_.source_text_available(i_isolate, str_, script_details.p());
    }

    /// Returns whether the embedder should call merge_with_existing_script. This
    /// function may be called from any thread, any number of times, but its
    /// return value is only meaningful after source_text_available has completed.
    pub unsafe fn should_merge_with_existing_script(&self) -> bool {
        if !V8_FLAGS.merge_background_deserialized_script_with_compilation_cache.to_value() {
            return false;
        }
        self.impl_.should_merge_with_existing_script()
    }

    /// Merges newly deserialized data into an existing script which was found
    /// during source_text_available. May be called only after Run() has completed.
    /// Can execute on any thread, like Run().
    pub unsafe fn merge_with_existing_script(&self) {
        // DCHECK(i::v8_flags.merge_background_deserialized_script_with_compilation_cache);
        self.impl_.merge_with_existing_script();
    }
}

impl ScriptCompiler {
    pub unsafe fn start_consuming_code_cache(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        mut cached_data: unique_ptr<CachedData, default_delete<CachedData>>,
    ) -> Ptr<ConsumeCodeCacheTask> {
        let _cached_data = rt::guard(cached_data.p());
        if !V8_FLAGS.concurrent_cache_deserialization.to_value() {
            return Ptr::null();
        }
        let i_isolate = v8_isolate.cast::<Isolate>();
        if i_isolate.requires_bytecode_for_code_coverage() {
            return Ptr::null();
        }
        let p = rt::operator_new(size_of::<ConsumeCodeCacheTask>()).cast::<ConsumeCodeCacheTask>();
        p.construct(make_unique_with_args_background_deserialize_task(i_isolate, cached_data.p()));
        p
    }

    pub unsafe fn start_consuming_code_cache_on_background(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        mut cached_data: unique_ptr<CachedData, default_delete<CachedData>>,
    ) -> Ptr<ConsumeCodeCacheTask> {
        let _cached_data = rt::guard(cached_data.p());
        if !V8_FLAGS.concurrent_cache_deserialization.to_value() {
            return Ptr::null();
        }
        let i_isolate = v8_isolate.cast::<Isolate>();
        if i_isolate.requires_bytecode_for_code_coverage() {
            return Ptr::null();
        }
        let p = rt::operator_new(size_of::<ConsumeCodeCacheTask>()).cast::<ConsumeCodeCacheTask>();
        p.construct(make_unique_with_args_background_deserialize_task(i_isolate, cached_data.p()));
        p
    }
}

pub unsafe fn compile_streamed_source(
    i_isolate: Ptr<Isolate>,
    v8_source: Ptr<StreamedSource>,
    full_source_string: Local<v8_primitive::String>,
    origin: Ptr<ScriptOrigin>,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    let str_ = Utils::open_handle_ptr(full_source_string.deref());
    let script_details = get_script_details(
        i_isolate,
        origin.resource_name(),
        origin.line_offset(),
        origin.column_offset(),
        origin.source_map_url(),
        origin.get_host_defined_options(),
        origin.options(),
    );
    let data = v8_source.impl_();
    let mut is_compiled_scope = IsCompiledScope::new();
    Compiler::get_shared_function_info_for_streamed_script(
        i_isolate,
        str_,
        script_details.p(),
        data,
        is_compiled_scope.p(),
        v8_source.compilation_details(),
    )
}

#[cfg(not(feature = "libv8.so"))]
impl ScriptCompiler {
    /// Compiles a streamed script (bound to current context).
    ///
    /// This can only be called after the streaming has finished
    /// (ScriptStreamingTask has been run). V8 doesn't construct the source string
    /// during streaming, so the embedder needs to pass the full source here.
    pub unsafe fn compile_streamed_source(
        context: Local<Context>,
        v8_source: Ptr<StreamedSource>,
        full_source_string: Local<v8_primitive::String>,
        origin: Ptr<ScriptOrigin>,
    ) -> MaybeLocal<v8_script::Script> {
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_ScriptCompiler_Compile)
        );
        let i_isolate = api_scope.i_isolate();
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC2981.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.compile".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC2981.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedScript".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedScript".p(),
                h,
            );
        }
        let mut sfi = <DirectHandle<SharedFunctionInfo>>::new();
        if !compile_streamed_source(i_isolate, v8_source, full_source_string, origin).to_handle(sfi.p()) {
            i_isolate.report_pending_messages(true);
            return MaybeLocal::new();
        }
        let generic = to_api_handle::<UnboundScript>(DirectHandle::from_direct_handle_shared_function_info(sfi));
        if generic.base.is_empty() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(api_scope.escape::<v8_script::Script>(generic.bind_to_current_context()))
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC2981: rt::Global<isize> = rt::Global::new(0);

#[cfg(not(feature = "libv8.so"))]
impl ScriptCompiler {
    /// Compiles a streamed module script.
    ///
    /// This can only be called after the streaming has finished
    /// (ScriptStreamingTask has been run). V8 doesn't construct the source string
    /// during streaming, so the embedder needs to pass the full source here.
    pub unsafe fn compile_module_context(
        context: Local<Context>,
        v8_source: Ptr<StreamedSource>,
        full_source_string: Local<v8_primitive::String>,
        origin: Ptr<ScriptOrigin>,
    ) -> MaybeLocal<v8_script::Module> {
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_ScriptCompiler_Compile)
        );
        let i_isolate = api_scope.i_isolate();
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC3001.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.compile".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC3001.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedModule".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedModule".p(),
                h,
            );
        }
        let mut sfi = <DirectHandle<SharedFunctionInfo>>::new();
        if !compile_streamed_source(i_isolate, v8_source, full_source_string, origin).to_handle(sfi.p()) {
            i_isolate.report_pending_messages(true);
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(api_scope.escape::<v8_script::Module>(to_api_handle::<v8_script::Module>(
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_source_text_module(
                i_isolate.factory().new_source_text_module(sfi),
            ),
        )))
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC3001: rt::Global<isize> = rt::Global::new(0);

impl ScriptCompiler {
    /// Return a version tag for CachedData for the current V8 version, embedder
    /// version string, and flags.
    ///
    /// This value is meant only for determining whether a previously generated
    /// CachedData instance is still valid; the tag has no other meaing.
    ///
    /// Background: The data carried by CachedData may depend on the exact
    ///  V8 version number, embedder version string, or current compiler flags.
    ///  This means that when persisting CachedData, the embedder must take care
    ///  to not pass in data from another V8 build, or the same build with
    ///  different features enabled.
    ///
    ///  The easiest way to do so is to clear the embedder's cache on any
    ///  such change.
    ///
    ///  Alternatively, this tag can be stored alongside the cached data and
    ///  compared when it is being used.
    pub unsafe fn cached_data_version_tag() -> u32 {
        hash_combine_with_2_args(Version::hash(), Ptr::to(&mut FlagList::hash())) as u32
    }

    /// Creates and returns code cache for the specified unbound_script.
    /// This will return nullptr if the script cannot be serialized. The
    /// CachedData returned by this function should be owned by the caller.
    pub unsafe fn create_code_cache(unbound_script: Local<UnboundScript>) -> Ptr<CachedData> {
        let shared = Utils::open_handle_unbound_script(unbound_script.deref());
        let i_isolate = Isolate::Current();
        Utils::api_check(
            !i_isolate.serializer_enabled(),
            c"ScriptCompiler::CreateCodeCache".p(),
            c"Cannot create code cache while creating a snapshot".p(),
        );
        // DCHECK(shared->is_toplevel());
        CodeSerializer::serialize(i_isolate, shared)
    }

    /// Creates and returns code cache for the specified unbound_module_script.
    /// This will return nullptr if the script cannot be serialized. The
    /// CachedData returned by this function should be owned by the caller.
    pub unsafe fn create_code_cache_unbound_module_script(
        unbound_module_script: Local<UnboundModuleScript>,
    ) -> Ptr<CachedData> {
        let shared = Utils::open_handle_unbound_module_script(unbound_module_script.deref());
        let i_isolate = Isolate::Current();
        Utils::api_check(
            !i_isolate.serializer_enabled(),
            c"ScriptCompiler::CreateCodeCache".p(),
            c"Cannot create code cache while creating a snapshot".p(),
        );
        // DCHECK(shared->is_toplevel());
        CodeSerializer::serialize(i_isolate, shared)
    }

    /// Creates and returns code cache for the specified function that was
    /// previously produced by compile_function.
    /// This will return nullptr if the script cannot be serialized. The
    /// CachedData returned by this function should be owned by the caller.
    pub unsafe fn create_code_cache_for_function(function: Local<Function>) -> Ptr<CachedData> {
        let js_function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(
            Utils::open_direct_handle_function(function.deref()),
        );
        let i_isolate = Isolate::Current();
        Utils::api_check(
            !i_isolate.serializer_enabled(),
            c"ScriptCompiler::CreateCodeCacheForFunction".p(),
            c"Cannot create code cache while creating a snapshot".p(),
        );
        let shared = Handle_2::with_object(js_function.shared(), i_isolate);
        Utils::api_check(
            shared.is_wrapped(),
            c"v8::ScriptCompiler::CreateCodeCacheForFunction".p(),
            c"Expected SharedFunctionInfo with wrapped source code".p(),
        );
        CodeSerializer::serialize(i_isolate, shared)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl v8_script::Script {
    /// A shorthand for ScriptCompiler::Compile().
    pub unsafe fn compile(
        context: Local<Context>,
        source: Local<v8_primitive::String>,
        origin: Ptr<ScriptOrigin>,
    ) -> MaybeLocal<Self> {
        if !origin.is_null() {
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::with_origin(source, origin, Ptr::null(), Ptr::null())
            );
            return ScriptCompiler::compile(
                context,
                script_source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            );
        }
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(source, Ptr::null(), Ptr::null()));
        ScriptCompiler::compile(
            context,
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        )
    }
}

impl TryCatch {
    /// Creates a new try/catch block and registers it with v8.  Note that
    /// all TryCatch blocks should be stack allocated because the memory
    /// location itself is compared against JavaScript try/catch blocks.
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>) {
        self.m().i_isolate = v8_isolate.cast();
        self.m().next = self.i_isolate.try_catch_handler();
        self.m().flags = BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(false)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true)
            | BitField::<bool, 2, 1, u8>::encode::<{ BIT_FIELD_SHIFT_2 }>(true)
            | BitField::<bool, 3, 1, u8>::encode::<{ BIT_FIELD_SHIFT_3 }>(false)
            | BitField::<bool, 4, 1, u8>::encode::<{ BIT_FIELD_SHIFT_4 }>(false);
        self.reset_internal();
        // Special handling for simulators which have a separate JS stack.
        self.m().js_stack_comparable_address = SimulatorStack::register_js_stack_comparable_address(self.i_isolate);
        self.i_isolate.register_try_catch_handler(self.p());
    }
}

pub unsafe fn to_object(object: Ptr<rt::c_void>) -> TaggedObject { TaggedObject::with_usize(object.raw() as usize) }

/// A v8::TryCatch must propagate (not swallow or clear) a termination exception
/// when there is an outer v8::TryCatch handler (next != nullptr) or when
/// execution is still nested inside an outer V8 API call (!call_depth_is_zero()).
/// It must also propagate termination when should_check_side_effects() is
/// active: v8::debug::SideEffectCheckScope may span multiple sequential
/// top-level V8 API calls where call_depth_is_zero() is true between calls, and the
/// side-effect termination exception must remain pending until
/// Debug::stop_side_effect_check_mode() converts it into an EvalError.
pub unsafe fn must_propagate_termination_exception(isolate: Ptr<Isolate>) -> bool {
    !isolate.thread_local_top_mut().call_depth_is_zero() || isolate.should_check_side_effects()
}

impl TryCatch {
    /// Unregisters and deletes this try/catch block.
    pub unsafe fn destroy(&self) {
        if self.has_caught() {
            if self.rethrow()
                || (self.has_terminated()
                    && (!self.next.is_null() || must_propagate_termination_exception(self.i_isolate)))
            {
                if self.capture_message() {
                    // If an exception was caught and rethrow is indicated, the saved
                    // message, script, and location need to be restored to Isolate TLS
                    // for reuse.  capture_message needs to be disabled so that Throw()
                    // does not create a new message.
                    self.i_isolate.thread_local_top_mut().m().rethrowing_message = true as u8;
                    self.i_isolate.set_pending_message(to_object(self.message_obj));
                }
                self.i_isolate.unregister_try_catch_handler(self.p());
                self.i_isolate.clear_internal_exception();
                self.i_isolate.throw(to_object(self.exception), Ptr::null(), false);
                return;
            }
            self.reset();
        }
        self.i_isolate.unregister_try_catch_handler(self.p());
        rt::dcheck!(!self.rethrow() || self.i_isolate.thread_local_top_mut().rethrowing_message == 0);
    }

    /// Declaring operator new and delete as deleted is not spec compliant.
    /// Therefore declare them private instead to disable dynamic alloc
    pub unsafe fn operator_new(p1: usize) -> Ptr<rt::c_void> { OS::abort() }

    pub unsafe fn operator_new_array(p1: usize) -> Ptr<rt::c_void> { OS::abort() }

    pub unsafe fn operator_delete(p1: Ptr<rt::c_void>, p2: usize) { OS::abort() }

    pub unsafe fn operator_delete_array(p1: Ptr<rt::c_void>, p2: usize) { OS::abort() }

    /// Returns true if an exception has been caught by this try/catch block.
    pub unsafe fn has_caught(&self) -> bool { !is_the_hole_object(to_object(self.exception)) }

    /// Returns true if an exception has been caught due to script execution
    /// being terminated.
    ///
    /// There is no JavaScript representation of an execution termination
    /// exception.  Such exceptions are thrown when the TerminateExecution
    /// methods are called to terminate a long-running script.
    ///
    /// If such an exception has been thrown, has_terminated will return true,
    /// indicating that it is possible to call cancel_terminate_execution in order
    /// to continue calling into the engine.
    pub unsafe fn has_terminated(&self) -> bool {
        to_object(self.exception).eq(ReadOnlyRoots::from_isolate(self.i_isolate).termination_exception().base.base.base)
    }

    /// Throws the exception caught by this TryCatch in a way that avoids
    /// it being caught again by this same TryCatch.  As with throw_exception
    /// it is illegal to execute any JavaScript operations after calling
    /// ReThrow; the caller must return immediately to where the exception
    /// is caught.
    pub unsafe fn re_throw(&self) -> Local<Value> {
        if !self.has_caught() {
            return Local::new();
        }
        self.set_rethrow(true);
        Local::from_local_primitive(undefined(self.i_isolate.cast()))
    }

    /// Returns the exception caught by this try/catch block.  If no exception has
    /// been caught an empty handle is returned.
    pub unsafe fn exception(&self) -> Local<Value> {
        if !self.has_caught() {
            return Local::new();
        }
        if self.has_terminated() {
            return Utils::to_local_null(self.i_isolate.factory().null_value());
        }
        Utils::to_local_object(direct_handle_tagged(to_object(self.exception), self.i_isolate))
    }

    /// Returns the .stack property of an object.  If no .stack
    /// property is present an empty handle is returned.
    pub unsafe fn stack_trace_with_exception(context: Local<Context>, exception: Local<Value>) -> MaybeLocal<Value> {
        let i_exception = Utils::open_direct_handle_data(exception.deref().cast());
        if !is_js_object(i_exception.deref_object()) {
            return MaybeLocal::new();
        }
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_TryCatch_StackTrace)
        );
        let i_isolate = api_scope.i_isolate();
        let obj = cast::<JSObject, Object, _, DirectHandle<JSObject>>(i_exception);
        let name = <DirectHandle<String>>::from_handle_internalized_string(i_isolate.factory().stack_string());
        let maybe = JSReceiver::has_property_isolate(
            i_isolate,
            DirectHandle::from_direct_handle_js_object(obj),
            DirectHandle::from_direct_handle(name),
        );
        if maybe.ne(Ptr::to(&mut just(true))) {
            return MaybeLocal::new();
        }
        api_scope.escape_maybe_value::<MaybeHandle<Object>, Value, Handle<Object>>(JSReceiver::get_property(
            i_isolate,
            DirectHandle::from_direct_handle_js_object(obj),
            DirectHandle::from_direct_handle(name),
        ))
    }

    /// Returns the .stack property of the thrown object.  If no .stack property is
    /// present or if this try/catch block has not caught an exception, an empty
    /// handle is returned.
    pub unsafe fn stack_trace(&self, context: Local<Context>) -> MaybeLocal<Value> {
        if !self.has_caught() {
            return MaybeLocal::new();
        }
        Self::stack_trace_with_exception(context, self.exception())
    }

    /// Returns the message associated with this exception.  If there is
    /// no message associated an empty handle is returned.
    pub unsafe fn message(&self) -> Local<Message> {
        let message = to_object(self.message_obj);
        rt::dcheck!(is_js_message_object(message) || is_the_hole_object(message));
        if self.has_caught() && !is_the_hole_object(message) {
            Utils::message_to_local_object(direct_handle_tagged(message, self.i_isolate))
        } else {
            Local::<Message>::new()
        }
    }

    /// Clears any exceptions that may have been caught by this try/catch block.
    /// After this method has been called, has_caught() will return false. Cancels
    /// the scheduled exception if it is caught and ReThrow() is not called before.
    ///
    /// It is not necessary to clear a try/catch block before using it again; if
    /// another exception is thrown the previously caught exception will just be
    /// overwritten.  However, it is often a good idea since it makes it easier
    /// to determine which operation threw a given exception.
    pub unsafe fn reset(&self) {
        if self.rethrow() {
            return;
        }
        if self.i_isolate.is_execution_terminating() && must_propagate_termination_exception(self.i_isolate) {
            return;
        }
        self.i_isolate.clear_internal_exception();
        self.i_isolate.clear_pending_message();
        self.reset_internal();
    }

    pub unsafe fn reset_internal(&self) {
        let the_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(self.i_isolate).the_hole_value().base.base.base);
        self.m().exception = Ptr::new(the_hole.ptr() as *mut rt::c_void);
        self.m().message_obj = Ptr::new(the_hole.ptr() as *mut rt::c_void);
    }

    /// For certain types of exceptions, it makes no sense to continue execution.
    ///
    /// If can_continue returns false, the correct action is to perform any C++
    /// cleanup needed and then return.  If can_continue returns false and
    /// has_terminated returns true, it is possible to call
    /// cancel_terminate_execution in order to continue calling into the engine.
    pub unsafe fn can_continue(&self) -> bool {
        BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(self.flags)
    }

    /// Set verbosity of the external exception handler.
    ///
    /// By default, exceptions that are caught by an external exception
    /// handler are not reported.  Call set_verbose with true on an
    /// external exception handler to have exceptions caught by the
    /// handler reported as if they were not caught.
    pub unsafe fn set_verbose(&self, value: bool) {
        self.m().flags =
            BitField::<bool, 0, 1, u8>::update::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0>(
                self.flags, value,
            );
    }

    /// Returns true if verbosity is enabled.
    pub unsafe fn is_verbose(&self) -> bool {
        BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(self.flags)
    }

    /// Set whether or not this TryCatch should capture a Message object
    /// which holds source information about where the exception
    /// occurred.  True by default.
    pub unsafe fn set_capture_message(&self, value: bool) {
        self.m().flags =
            BitField::<bool, 2, 1, u8>::update::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0>(
                self.flags, value,
            );
    }

    /// Helper methods for internal::Isolate.
    pub unsafe fn capture_message(&self) -> bool {
        BitField::<bool, 2, 1, u8>::decode::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }>(self.flags)
    }

    pub unsafe fn set_can_continue(&self, value: bool) {
        self.m().flags =
            BitField::<bool, 1, 1, u8>::update::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0>(
                self.flags, value,
            );
    }

    pub unsafe fn rethrow(&self) -> bool {
        BitField::<bool, 3, 1, u8>::decode::<{ BitField::<bool, 3, 1, u8>::MASK_BOOL }>(self.flags)
    }

    pub unsafe fn set_rethrow(&self, value: bool) {
        self.m().flags =
            BitField::<bool, 3, 1, u8>::update::<{ BitField::<bool, 3, 1, u8>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0>(
                self.flags, value,
            );
    }

    pub unsafe fn is_internal(&self) -> bool {
        BitField::<bool, 4, 1, u8>::decode::<{ BitField::<bool, 4, 1, u8>::MASK_BOOL }>(self.flags)
    }

    /// Set whether or not this TryCatch is internal.
    /// Internal TryCatch blocks are not treated as external handlers for the
    /// purposes of the debugger.
    pub unsafe fn set_is_internal(&self, value: bool) {
        self.m().flags =
            BitField::<bool, 4, 1, u8>::update::<{ BitField::<bool, 4, 1, u8>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0>(
                self.flags, value,
            );
    }
}

impl Message {
    // --- M e s s a g e ---

    pub unsafe fn get(&self) -> Local<v8_primitive::String> {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::object!(scope = InternalEscapableScope::construct(i_isolate));
        let result = Utils::to_local_string(MessageHandler::get_message(
            i_isolate,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_message_object(self_),
        ));
        scope.escape(result)
    }

    /// Returns the origin for the script from where the function causing the
    /// error originates.
    pub unsafe fn get_script_origin(&self) -> ScriptOrigin {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let script = <DirectHandle<Script>>::with_object(self_.script(), i_isolate);
        get_script_origin_for_script(i_isolate, script)
    }
}

impl ScriptOrigin {
    pub unsafe fn verify_host_defined_options(&self) {
        // TODO(cbruni, chromium:1244145): Remove checks once we allow arbitrary
        // host-defined options.
        if self.host_defined_options.base.is_empty() {
            return;
        }
        Utils::api_check(
            self.host_defined_options.is_fixed_array(),
            c"ScriptOrigin()".p(),
            c"Host-defined options has to be a PrimitiveArray".p(),
        );
        let options = Utils::open_direct_handle_fixed_array(self.host_defined_options.as_fixed_array().deref());
        let options_len = *Ptr::to(&mut options.ulength()).value_move();
        for i in 0..options_len {
            Utils::api_check(
                is_primitive(options.get(i)),
                c"ScriptOrigin()".p(),
                c"PrimitiveArray can only contain primtive values".p(),
            );
        }
    }
}

impl Message {
    /// Returns the resource name for the script from where the function causing
    /// the error originates.
    pub unsafe fn get_script_resource_name(&self) -> Local<Value> { self.get_script_origin().resource_name() }

    /// Exception stack trace. By default stack traces are not captured for
    /// uncaught exceptions. set_capture_stack_trace_for_uncaught_exceptions allows
    /// to change this option.
    pub unsafe fn get_stack_trace(&self) -> Local<StackTrace> {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::object!(scope = InternalEscapableScope::construct(i_isolate));
        let stack_trace = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(self_.stack_trace().base.base),
            i_isolate,
        );
        if !is_stack_trace_info(stack_trace.deref_object()) {
            return Local::new();
        }
        scope.escape(Utils::stack_trace_to_local_direct_handle(cast::<StackTraceInfo, Object, _, _>(stack_trace)))
    }

    /// Returns the number, 1-based, of the line where the error occurred.
    pub unsafe fn get_line_number(&self, context: Local<Context>) -> Maybe<i32> {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(i_isolate.cast()));
        JSMessageObject::ensure_source_positions_available(i_isolate, self_);
        just(self_.get_line_number())
    }

    /// Returns the index within the script of the first character where
    /// the error occurred. This is best effort and not guaranteed. It may be -1 or
    /// even > end_position in some cases.
    pub unsafe fn get_start_position(&self) -> i32 {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(i_isolate.cast()));
        JSMessageObject::ensure_source_positions_available(i_isolate, self_);
        self_.get_start_position()
    }

    /// Returns the index within the script of the last character where
    /// the error occurred. This is best effort and not guaranteed. It may be -1 or
    /// even < start_position in some cases.
    pub unsafe fn get_end_position(&self) -> i32 {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(i_isolate.cast()));
        JSMessageObject::ensure_source_positions_available(i_isolate, self_);
        self_.get_end_position()
    }

    /// Returns the error level of the message.
    pub unsafe fn error_level(&self) -> i32 {
        let self_ = Utils::open_direct_handle_message(self.p());
        self_.error_level()
    }

    /// Returns the index within the line of the first character where
    /// the error occurred.
    pub unsafe fn get_start_column(&self) -> i32 {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(i_isolate.cast()));
        JSMessageObject::ensure_source_positions_available(i_isolate, self_);
        self_.get_column_number()
    }

    /// Returns the Wasm function index where the error occurred. Returns -1 if
    /// message is not from a Wasm script.
    pub unsafe fn get_wasm_function_index(&self) -> i32 {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(i_isolate.cast()));
        JSMessageObject::ensure_source_positions_available(i_isolate, self_);
        let start_position = self_.get_column_number();
        if start_position == -1 {
            return Self::NO_WASM_FUNCTION_INDEX_INFO;
        }
        let script = <DirectHandle<Script>>::with_object(self_.script(), i_isolate);
        if !matches!(script.type_(), ScriptType::Wasm) {
            return Self::NO_WASM_FUNCTION_INDEX_INFO;
        }
        let debug_script = to_api_handle::<debug_interface::Script>(DirectHandle::from_direct_handle_script(script));
        Local::<WasmScript>::cast_script(debug_script).get_containing_function(start_position)
    }

    pub unsafe fn get_start_column_with_context(&self, context: Local<Context>) -> Maybe<i32> {
        just(self.get_start_column())
    }

    /// Returns the index within the line of the last character where
    /// the error occurred.
    pub unsafe fn get_end_column(&self) -> i32 {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(i_isolate.cast()));
        JSMessageObject::ensure_source_positions_available(i_isolate, self_);
        let column_number = self_.get_column_number();
        if column_number == -1 {
            return -1;
        }
        let start = self_.get_start_position();
        let end = self_.get_end_position();
        column_number.wrapping_add(end.wrapping_sub(start))
    }

    pub unsafe fn get_end_column_with_context(&self, context: Local<Context>) -> Maybe<i32> {
        just(self.get_end_column())
    }

    /// Passes on the value set by the embedder when it fed the script from which
    /// this Message was generated to V8.
    pub unsafe fn is_shared_cross_origin(&self) -> bool {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        self_.script().origin_options().is_shared_cross_origin()
    }

    pub unsafe fn is_opaque(&self) -> bool {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        self_.script().origin_options().is_opaque()
    }

    pub unsafe fn get_source(&self, context: Local<Context>) -> MaybeLocal<v8_primitive::String> {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::object!(handle_scope = InternalEscapableScope::construct(i_isolate));
        MaybeLocal::from_local(
            handle_scope.escape(Utils::to_local_string(direct_handle_tagged(self_.get_source(), i_isolate))),
        )
    }

    pub unsafe fn get_source_line(&self, context: Local<Context>) -> MaybeLocal<v8_primitive::String> {
        let self_ = Utils::open_direct_handle_message(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::object!(handle_scope = InternalEscapableScope::construct(i_isolate));
        JSMessageObject::ensure_source_positions_available(i_isolate, self_);
        MaybeLocal::from_local(handle_scope.escape(Utils::to_local_string(self_.get_source_line())))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// If provided, the callback can be used to selectively include
    /// or redact frames based on their script names. (true to include a frame)
    pub unsafe fn print_current_stack_trace(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        out: Ptr<ostream>,
        should_include_frame_callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        i_isolate.print_current_stack_trace(out, should_include_frame_callback);
    }
}

impl StackTrace {
    // --- S t a c k T r a c e ---

    /// Returns the (unique) ID of this stack trace.
    pub unsafe fn get_id(&self) -> i32 {
        let self_ = Utils::open_direct_handle_stack_trace(self.p());
        self_.id()
    }

    /// Returns a StackFrame at a particular index.
    pub unsafe fn get_frame(&self, v8_isolate: Ptr<v8_isolate::Isolate>, index: u32) -> Local<StackFrame> {
        let self_ = Utils::open_direct_handle_stack_trace(self.p());
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::stack_frame_to_local(direct_handle_tagged(self_.get(index as i32), i_isolate))
    }

    /// Returns the number of StackFrames.
    pub unsafe fn get_frame_count(&self) -> i32 {
        let self_ = Utils::open_direct_handle_stack_trace(self.p());
        self_.length()
    }

    /// Grab a snapshot of the current JavaScript execution stack.
    ///
    /// \param frame_limit The maximum number of stack frames we want to capture.
    /// \param options Enumerates the set of things we will capture for each
    ///  StackFrame.
    pub unsafe fn current_stack_trace(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        frame_limit: i32,
        options: StackTraceOptions,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let stack_trace = i_isolate.capture_detailed_stack_trace(frame_limit, options);
        Utils::stack_trace_to_local_direct_handle(stack_trace)
    }

    /// Returns the first valid script name or source URL starting at the top of
    /// the JS stack. The returned string is either an empty handle if no script
    /// name/url was found or a non-zero-length string.
    ///
    /// This method is equivalent to calling StackTrace::current_stack_trace and
    /// walking the resulting frames from the beginning until a non-empty script
    /// name/url is found. The difference is that this method won't allocate
    /// a stack trace.
    pub unsafe fn current_script_name_or_source_url(
        v8_isolate: Ptr<v8_isolate::Isolate>,
    ) -> Local<v8_primitive::String> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let name_or_source_url = i_isolate.current_script_name_or_source_url();
        Utils::to_local_string(name_or_source_url)
    }

    /// Returns the first valid script id at the top of the JS stack. The returned
    /// value is Message::NO_SCRIPT_ID_INFO if no id was found.
    ///
    /// This method is equivalent to calling StackTrace::current_stack_trace and
    /// walking the resulting frames from the beginning until a non-empty id is
    /// found. The difference is that this method won't allocate a stack trace.
    pub unsafe fn current_script_id(v8_isolate: Ptr<v8_isolate::Isolate>) -> i32 {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        i_isolate.current_script_id()
    }

    /// Writes up to the first `frame_data.size()` valid script ids and function
    /// contexts at the top of the JS stack into the given span. Returns a span
    /// sized to the number of frames worth of data written. It's similar to the
    /// current_stack_trace method but doesn't allocate a stack trace. Further, it
    /// skips frames that don't have valid script ids or function contexts. The
    /// final difference is that the script id written for evals or regexp is that
    /// of the script that ran eval() or regexp, not the current context.
    pub unsafe fn current_script_ids_and_contexts(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        frame_data: span<ScriptIdAndContext>,
    ) -> span<ScriptIdAndContext> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let written = i_isolate.current_script_ids_and_contexts(frame_data);
        span::with_first(frame_data.data(), written)
    }

    /// Writes up to the first `frame_data.size()` valid script ids, functions, and
    /// contexts at the top of the JS stack into the given span. Returns a span
    /// sized to the number of frames worth of data written. It's similar to the
    /// current_stack_trace method but doesn't allocate a stack trace. Further, it
    /// skips non-js frames and frames that don't have valid script ids or function
    /// contexts. The final difference is that the script id written for evals or
    /// regexp is that of the script that ran eval() or regexp, not the current
    /// context.
    ///
    /// WARNING: This is an unfinished experimental feature. Semantics and
    /// implementation may change frequently.
    pub unsafe fn current_script_data(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        frame_data: span<StackTraceScriptData>,
    ) -> span<StackTraceScriptData> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let written = i_isolate.current_script_data(frame_data);
        span::with_first(frame_data.data(), written)
    }
}

impl StackFrame {
    // --- S t a c k F r a m e ---

    /// Returns the source location, 0-based, for the associated function call.
    pub unsafe fn get_location(&self) -> Location {
        let self_ = Utils::open_direct_handle_stack_frame(self.p());
        let i_isolate = Isolate::Current();
        let script = <DirectHandle<Script>>::with_object(self_.script(), i_isolate);
        let mut info = ScriptPositionInfo::new();
        check!(
            Script::get_position_info_script(
                script,
                StackFrameInfo::get_source_position(self_),
                info.p(),
                OffsetFlag::WithOffset
            ),
            c"i::Script::GetPositionInfo( script, i::StackFrameInfo::GetSourcePosition(self), &info)"
        );
        if script.has_source_url_comment() {
            info.line = info.line.wrapping_sub(script.line_offset());
            if info.line == 0 {
                info.column = info.column.wrapping_sub(script.column_offset());
            }
        }
        Location::new(info.line, info.column)
    }

    /// Returns zero based source position (character offset) for the associated
    /// function.
    pub unsafe fn get_source_position(&self) -> i32 {
        let self_ = Utils::open_handle_stack_frame(self.p());
        StackFrameInfo::get_source_position(DirectHandle::from_handle(self_))
    }

    /// Returns the id of the script for the function for this StackFrame.
    /// This method will return Message::NO_SCRIPT_ID_INFO if it is unable to
    /// retrieve the script id, or if SCRIPT_ID was not passed as an option when
    /// capturing the StackTrace.
    pub unsafe fn get_script_id(&self) -> i32 { Utils::open_direct_handle_stack_frame(self.p()).script().id() }

    /// Returns the name of the resource that contains the script for the
    /// function for this StackFrame.
    pub unsafe fn get_script_name(&self) -> Local<v8_primitive::String> {
        let self_ = Utils::open_direct_handle_stack_frame(self.p());
        let i_isolate = Isolate::Current();
        let name = DirectHandle::<Object, Handle<Object>>::with_object_object(self_.script().name(), i_isolate);
        if !is_string(name.deref_object()) {
            return Local::new();
        }
        Utils::to_local_string(cast::<String, Object, _, _>(name))
    }

    /// Returns the name of the resource that contains the script for the
    /// function for this StackFrame or sourceURL value if the script name
    /// is undefined and its source ends with //# sourceURL=... string or
    /// deprecated //@ sourceURL=... string.
    pub unsafe fn get_script_name_or_source_url(&self) -> Local<v8_primitive::String> {
        let self_ = Utils::open_direct_handle_stack_frame(self.p());
        let i_isolate = Isolate::Current();
        let name_or_source_url = DirectHandle::<Object, Handle<Object>>::with_object_object(
            self_.script().get_name_or_source_url(),
            i_isolate,
        );
        if !is_string(name_or_source_url.deref_object()) {
            return Local::new();
        }
        Utils::to_local_string(cast::<String, Object, _, _>(name_or_source_url))
    }

    /// Returns the source of the script for the function for this StackFrame.
    pub unsafe fn get_script_source(&self) -> Local<v8_primitive::String> {
        let self_ = Utils::open_direct_handle_stack_frame(self.p());
        let i_isolate = Isolate::Current();
        if !self_.script().has_valid_source() {
            return Local::new();
        }
        let source = <DirectHandle<PrimitiveHeapObject>>::with_object(
            <Tagged<PrimitiveHeapObject>>::from_tagged_union(self_.script().source()),
            i_isolate,
        );
        if !is_string_heap_object(source.deref().base) {
            return Local::new();
        }
        Utils::to_local_string(cast::<String, PrimitiveHeapObject, _, _>(source))
    }

    /// Returns the source mapping URL (if one is present) of the script for
    /// the function for this StackFrame.
    pub unsafe fn get_script_source_mapping_url(&self) -> Local<v8_primitive::String> {
        let self_ = Utils::open_direct_handle_stack_frame(self.p());
        let i_isolate = Isolate::Current();
        let source_mapping_url =
            DirectHandle::<Object, Handle<Object>>::with_object_object(self_.script().source_mapping_url(), i_isolate);
        if !is_string(source_mapping_url.deref_object()) {
            return Local::new();
        }
        Utils::to_local_string(cast::<String, Object, _, _>(source_mapping_url))
    }

    /// Returns the name of the function associated with this stack frame.
    pub unsafe fn get_function_name(&self) -> Local<v8_primitive::String> {
        let self_ = Utils::open_direct_handle_stack_frame(self.p());
        let i_isolate = Isolate::Current();
        let name = <DirectHandle<String>>::with_object(self_.function_name(), i_isolate);
        if name.length() == 0 {
            return Local::new();
        }
        Utils::to_local_string(name)
    }

    /// Returns whether or not the associated function is compiled via a call to
    /// eval().
    pub unsafe fn is_eval(&self) -> bool {
        let self_ = Utils::open_direct_handle_stack_frame(self.p());
        self_.script().has_eval_origin()
    }

    /// Returns whether or not the associated function is called as a
    /// constructor via "new".
    pub unsafe fn is_constructor(&self) -> bool { Utils::open_direct_handle_stack_frame(self.p()).is_constructor() }

    /// Returns whether or not the associated functions is defined in wasm.
    pub unsafe fn is_wasm(&self) -> bool { !self.is_user_java_script() }

    /// Returns whether or not the associated function is defined by the user.
    pub unsafe fn is_user_java_script(&self) -> bool {
        Utils::open_direct_handle_stack_frame(self.p()).script().is_user_java_script()
    }

    /// Returns whether the script was compiled with resource_is_opaque set in its
    /// ScriptOrigin.
    pub unsafe fn is_script_opaque(&self) -> bool {
        Utils::open_direct_handle_stack_frame(self.p()).script().origin_options().is_opaque()
    }
}

impl JSON {
    // --- J S O N ---

    /// Tries to parse the string |json_string| and returns it as value if
    /// successful.
    ///
    /// \param the context in which to parse and create the value.
    /// \param json_string The string to parse.
    /// \param origin Optional script origin to use for error reporting.
    /// If not provided, error reporting will use default origin options
    /// or attempt to infer origin from the current stack.
    /// \return The corresponding value if successfully parsed.
    pub unsafe fn parse(
        context: Local<Context>,
        json_string: Local<v8_primitive::String>,
        origin: OptionalScriptOrigin,
    ) -> MaybeLocal<Value> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_JSON_Parse));
        let i_isolate = api_scope.i_isolate();
        let string = Utils::open_handle_ptr(json_string.deref());
        let source = String::flatten_isolate_string_handle(i_isolate, string, AllocationType::Young);
        let undefined = Handle::<Object>::from_handle(i_isolate.factory().undefined_value());
        let script_details = OptionalScriptDetails::new();
        if __optional_storage_base::<ScriptOrigin, OptionalDestructBaseTrue<ScriptOrigin>>::has_value_2(&origin.base) {
            let script_origin = origin.value_mut();
            script_details.emplace_with_arg::<ScriptDetails, _>(Ptr::to(&mut get_script_details(
                i_isolate,
                script_origin.resource_name(),
                script_origin.line_offset(),
                script_origin.column_offset(),
                script_origin.source_map_url(),
                script_origin.get_host_defined_options(),
                script_origin.options(),
            )));
        }
        let maybe_result: MaybeHandle<Object> = if String::is_one_byte_representation_underneath(source.deref()) {
            JsonParser::<u8>::parse::<125, 0, 58, 0, 93, 0, 44, 0, 34, 0>(i_isolate, source, undefined, script_details)
        } else {
            JsonParser::<u16>::parse::<0, 125, 0, 58, 0, 93, 0, 44, 0, 34>(i_isolate, source, undefined, script_details)
        };
        api_scope.escape_maybe_value::<MaybeHandle<Object>, Value, Handle<Object>>(maybe_result)
    }

    /// Tries to stringify the JSON-serializable object |json_object| and returns
    /// it as string if successful.
    ///
    /// \param json_object The JSON-serializable object to stringify.
    /// \return The corresponding string if successfully stringified.
    pub unsafe fn stringify(
        context: Local<Context>,
        json_object: Local<Value>,
        gap: Local<v8_primitive::String>,
    ) -> MaybeLocal<v8_primitive::String> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_JSON_Stringify));
        let i_isolate = api_scope.i_isolate();
        let mut object = Handle::<JSAny>::new();
        if !Utils::api_check(
            try_cast_object::<_, CastTraitsImplUnion<JSAny>, _>(
                Utils::open_handle_data(json_object.deref().cast()),
                object.p(),
            ),
            c"JSON::Stringify".p(),
            c"Invalid object, must be a JSON-serializable object.".p(),
        ) {
            return MaybeLocal::new();
        }
        let replacer = i_isolate.factory().undefined_value();
        let gap_string: Handle_2<String> = if gap.base.is_empty() {
            Handle_2::<String>::from_handle(i_isolate.factory().empty_string())
        } else {
            Utils::open_handle_ptr(gap.deref())
        };
        let mut maybe = DirectHandle::<Object, Handle<Object>>::new();
        if !json_stringify(i_isolate, object, Handle::from_handle(replacer), Handle::from_handle(gap_string))
            .to_handle_direct_handle_ptr(maybe.p())
        {
            return MaybeLocal::new();
        }
        api_scope.escape_maybe_value::<MaybeDirectHandle<String>, v8_primitive::String, Handle_2<String>>(
            Object::to_string_object_direct_handle(i_isolate, maybe),
        )
    }
}

impl SharedValueConveyor {
    // --- V a l u e   S e r i a l i z a t i o n ---

    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().private = unique_ptr::new_move(other.private.p());
    }

    pub unsafe fn destroy(&self) { self.private.destroy::<(), (), (), ()>(); }

    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.private.assign_move::<(), (), ()>(other.private.p());
        self.p()
    }

    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>) {
        self.m().private = make_unique_shared_object_conveyor_handles(v8_isolate.cast());
    }
}

impl ValueSerializerDelegate {
    /// The embedder overrides this method to write some kind of host object, if
    /// possible. If not, a suitable exception should be thrown and
    /// Nothing<bool>() returned.
    pub unsafe fn write_host_object(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        object: Local<v8_object::Object>,
    ) -> Maybe<bool> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        i_isolate.throw(
            TaggedObject::from_tagged_impl(
                i_isolate
                    .factory()
                    .new_error_js_function_js_receiver(
                        <DirectHandle<JSFunction>>::from_handle(i_isolate.error_function()),
                        MessageTemplate::DataCloneError,
                        Utils::open_direct_handle_object(object.deref()),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }

    /// The embedder overrides this method to enable custom host object filter
    /// with Delegate::is_host_object.
    ///
    /// This method is called at most once per serializer.
    pub unsafe fn has_custom_host_object(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> bool { false }

    /// The embedder overrides this method to determine if an JS object is a
    /// host object and needs to be serialized by the host.
    pub unsafe fn is_host_object(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        object: Local<v8_object::Object>,
    ) -> Maybe<bool> {
        let js_object =
            cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(object.deref()));
        just(JSObject::get_embedder_field_count_with_map(js_object.map()) != 0)
    }

    /// Called when the ValueSerializer is going to serialize a
    /// SharedArrayBuffer object. The embedder must return an ID for the
    /// object, using the same ID if this SharedArrayBuffer has already been
    /// serialized in this buffer. When deserializing, this ID will be passed to
    /// ValueDeserializer::get_shared_array_buffer_from_id as |clone_id|.
    ///
    /// If the object cannot be serialized, an
    /// exception should be thrown and Nothing<uint32_t>() returned.
    pub unsafe fn get_shared_array_buffer_id(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        shared_array_buffer: Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        i_isolate.throw(
            TaggedObject::from_tagged_impl(
                i_isolate
                    .factory()
                    .new_error_js_function_js_array_buffer(
                        DirectHandle::from_handle(i_isolate.error_function()),
                        MessageTemplate::DataCloneError,
                        Utils::open_direct_handle_shared_array_buffer(shared_array_buffer.deref()),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        Maybe::<u32>::new_2()
    }

    pub unsafe fn get_wasm_module_transfer_id(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        module: Local<v8_wasm::WasmModuleObject>,
    ) -> Maybe<u32> {
        Maybe::<u32>::new_2()
    }

    /// Called when the first shared value is serialized. All subsequent shared
    /// values will use the same conveyor.
    ///
    /// The embedder must ensure the lifetime of the conveyor matches the
    /// lifetime of the serialized data.
    ///
    /// If the embedder supports serializing shared values, this method should
    /// return true. Otherwise the embedder should throw an exception and return
    /// false.
    ///
    /// This method is called at most once per serializer.
    pub unsafe fn adopt_shared_value_conveyor(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        conveyor: Ptr<SharedValueConveyor>,
    ) -> bool {
        let i_isolate = v8_isolate.cast::<Isolate>();
        i_isolate.throw(
            TaggedObject::from_tagged_impl(
                i_isolate
                    .factory()
                    .new_error_js_function_string_handle(
                        DirectHandle::from_handle(i_isolate.error_function()),
                        MessageTemplate::DataCloneError,
                        i_isolate.factory().new_string_from_ascii_checked(c"shared value".p(), AllocationType::Young),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        false
    }

    /// Allocates memory for the buffer of at least the size provided. The actual
    /// size (which may be greater or equal) is written to |actual_size|. If no
    /// buffer has been allocated yet, nullptr will be provided.
    ///
    /// If the memory cannot be allocated, nullptr should be returned.
    /// |actual_size| will be ignored. It is assumed that |old_buffer| is still
    /// valid in this case and has not been modified.
    ///
    /// The default implementation uses the stdlib's `realloc()` function.
    pub unsafe fn reallocate_buffer_memory(
        &self,
        old_buffer: Ptr<rt::c_void>,
        size: usize,
        actual_size: Ptr<usize>,
    ) -> Ptr<rt::c_void> {
        *actual_size.m() = size;
        realloc(old_buffer, size)
    }

    /// Frees a buffer allocated with |reallocate_buffer_memory|.
    ///
    /// The default implementation uses the stdlib's `free()` function.
    pub unsafe fn free_buffer_memory(&self, buffer: Ptr<rt::c_void>) { free(buffer); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializerPrivateData {
    pub isolate: Ptr<Isolate>,
    pub serializer: ValueSerializer,
}

impl ValueSerializerPrivateData {
    #[inline]
    pub unsafe fn destroy(&self) { self.serializer.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        i: Ptr<Isolate>,
        delegate: Ptr<ValueSerializerDelegate>,
        share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    ) {
        self.m().isolate = i;
        self.serializer.construct_with_delegate(i, delegate, share_immutable_array_buffer);
    }
}

impl v8_value_serializer::ValueSerializer {
    pub unsafe fn construct(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    ) {
        self.construct_with_delegate(v8_isolate, Ptr::null(), share_immutable_array_buffer);
    }

    pub unsafe fn construct_with_delegate(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        delegate: Ptr<ValueSerializerDelegate>,
        share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    ) {
        let p = rt::operator_new(size_of::<ValueSerializerPrivateData>()).cast::<ValueSerializerPrivateData>();
        p.construct(v8_isolate.cast(), delegate, share_immutable_array_buffer);
        self.m().private = p;
    }

    pub unsafe fn destroy(&self) {
        if !self.private.is_null() {
            self.private.destroy();
            rt::operator_delete(self.private.cast::<rt::c_void>());
        }
    }

    /// Writes out a header, which includes the format version.
    pub unsafe fn write_header(&self) { self.private.serializer.write_header(); }

    /// Indicate whether to treat ArrayBufferView objects as host objects,
    /// i.e. pass them to Delegate::write_host_object. This should not be
    /// called when no Delegate was passed.
    ///
    /// The default is not to treat ArrayBufferViews as host objects.
    pub unsafe fn set_treat_array_buffer_views_as_host_objects(&self, mode: bool) {
        self.private.serializer.set_treat_array_buffer_views_as_host_objects(mode);
    }

    /// Returns the backing stores of all immutable JSArrayBuffers that were
    /// serialized without copying.
    ///
    /// When SharedImmutableArrayBufferMode::kEnabled is passed to the constructor,
    /// the embedder MUST call this method after serialization and transmit these
    /// backing stores to the receiver, where they must be passed to
    /// ValueDeserializer::set_shared_immutable_backing_stores.
    pub unsafe fn release_shared_immutable_backing_stores(&self, ret: Ptr<VectorBackingStore>) {
        rt::object!(VectorBackingStore_2, mut i_stores = self.private.serializer.release_shared_immutable_backing_stores());
        *ret.m() = VectorBackingStore::new();
        let _result = rt::guard(ret);
        ret.reserve(i_stores.size());
        for bs in rt::each(i_stores.begin_mut().__i, i_stores.end_mut().__i) {
            rt::scoped!(
                shared_ptr<BackingStoreBase>,
                bs_base = <shared_ptr<BackingStoreBase>>::from_shared_ptr_copy(*bs)
            );
            ret.push_back(Ptr::to(&mut rt::scoped(static_pointer_cast::<BackingStore>(bs_base)).0));
        }
        core::mem::forget(_result);
    }

    /// Serializes a JavaScript value into the buffer.
    pub unsafe fn write_value(&self, context: Local<Context>, value: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_ValueSerializer_WriteValue
            )
        );
        let object = Utils::open_handle_data(value.deref().cast());
        self.private.serializer.write_object(DirectHandle::from_handle(object))
    }

    /// Returns the stored data (allocated using the delegate's
    /// reallocate_buffer_memory) and its size. This serializer should not be used
    /// once the buffer is released. The contents are undefined if a previous write
    /// has failed. Ownership of the buffer is transferred to the caller.
    pub unsafe fn release(&self) -> pair<Ptr<u8>, usize> { self.private.serializer.release() }

    /// Marks an ArrayBuffer as havings its contents transferred out of band.
    /// Pass the corresponding ArrayBuffer in the deserializing context to
    /// ValueDeserializer::transfer_array_buffer.
    pub unsafe fn transfer_array_buffer(&self, transfer_id: u32, array_buffer: Local<ArrayBuffer>) {
        self.private
            .serializer
            .transfer_array_buffer(transfer_id, Utils::open_direct_handle_array_buffer(array_buffer.deref()));
    }

    /// Write raw data in various common formats to the buffer.
    /// Note that integer types are written in base-128 varint format, not with a
    /// binary copy. For use during an override of Delegate::write_host_object.
    pub unsafe fn write_uint32(&self, value: u32) { self.private.serializer.write_uint32(value); }

    pub unsafe fn write_uint64(&self, value: usize) { self.private.serializer.write_uint64(value); }

    pub unsafe fn write_double(&self, value: f64) { self.private.serializer.write_double(value); }

    pub unsafe fn write_raw_bytes(&self, source: Ptr<rt::c_void>, length: usize) {
        self.private.serializer.write_raw_bytes(source, length);
    }
}

impl ValueDeserializerDelegate {
    /// The embedder overrides this method to read some kind of host object, if
    /// possible. If not, a suitable exception should be thrown and
    /// MaybeLocal<Object>() returned.
    pub unsafe fn read_host_object(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> MaybeLocal<v8_object::Object> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        i_isolate.throw(
            TaggedObject::from_tagged_impl(
                i_isolate
                    .factory()
                    .new_error_js_function_js_function(
                        DirectHandle::from_handle(i_isolate.error_function()),
                        MessageTemplate::DataCloneDeserializationError,
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        MaybeLocal::new()
    }

    /// Get a WasmModuleObject given a transfer_id previously provided
    /// by ValueSerializer::Delegate::get_wasm_module_transfer_id
    pub unsafe fn get_wasm_module_from_id(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        id: u32,
    ) -> MaybeLocal<v8_wasm::WasmModuleObject> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        i_isolate.throw(
            TaggedObject::from_tagged_impl(
                i_isolate
                    .factory()
                    .new_error_js_function_js_function(
                        DirectHandle::from_handle(i_isolate.error_function()),
                        MessageTemplate::DataCloneDeserializationError,
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        MaybeLocal::new()
    }

    /// Get a SharedArrayBuffer given a clone_id previously provided
    /// by ValueSerializer::Delegate::get_shared_array_buffer_id
    pub unsafe fn get_shared_array_buffer_from_id(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        id: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        i_isolate.throw(
            TaggedObject::from_tagged_impl(
                i_isolate
                    .factory()
                    .new_error_js_function_js_function(
                        DirectHandle::from_handle(i_isolate.error_function()),
                        MessageTemplate::DataCloneDeserializationError,
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        MaybeLocal::new()
    }

    /// Get the SharedValueConveyor previously provided by
    /// ValueSerializer::Delegate::adopt_shared_value_conveyor.
    pub unsafe fn get_shared_value_conveyor(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> Ptr<SharedValueConveyor> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        i_isolate.throw(
            TaggedObject::from_tagged_impl(
                i_isolate
                    .factory()
                    .new_error_js_function_js_function(
                        DirectHandle::from_handle(i_isolate.error_function()),
                        MessageTemplate::DataCloneDeserializationError,
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        Ptr::null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializerPrivateData {
    pub isolate: Ptr<Isolate>,
    pub deserializer: ValueDeserializer,
    pub supports_legacy_wire_format: bool,
}

impl ValueDeserializerPrivateData {
    #[inline]
    pub unsafe fn destroy(&self) { self.deserializer.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        i_isolate: Ptr<Isolate>,
        data: Vector<u8>,
        delegate: Ptr<ValueDeserializerDelegate>,
    ) {
        self.m().isolate = i_isolate;
        self.deserializer.construct(i_isolate, data, delegate);
        self.m().supports_legacy_wire_format = false;
    }
}

impl v8_value_serializer::ValueDeserializer {
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>, data: Ptr<u8>, size: usize) {
        self.construct_with_delegate(v8_isolate, data, size, Ptr::null());
    }

    pub unsafe fn construct_with_delegate(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        data: Ptr<u8>,
        size: usize,
        delegate: Ptr<ValueDeserializerDelegate>,
    ) {
        let p = rt::operator_new(size_of::<ValueDeserializerPrivateData>()).cast::<ValueDeserializerPrivateData>();
        p.construct(v8_isolate.cast(), Vector::with_data(data, size), delegate);
        self.m().private = p;
    }

    pub unsafe fn destroy(&self) {
        if !self.private.is_null() {
            self.private.destroy();
            rt::operator_delete(self.private.cast::<rt::c_void>());
        }
    }

    /// Reads and validates a header (including the format version).
    /// May, for example, reject an invalid or unsupported wire format.
    pub unsafe fn read_header(&self, context: Local<Context>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_ValueDeserializer_ReadHeader
            )
        );
        let mut read_header = false;
        if !self.private.deserializer.read_header().to(read_header.p()) {
            return Maybe::<bool>::new_bool();
        }
        rt::dcheck!(read_header);
        if self.get_wire_format_version() < MINIMUM_NON_LEGACY_VERSION && !self.private.supports_legacy_wire_format {
            i_isolate.throw(
                TaggedObject::from_tagged_impl(
                    i_isolate
                        .factory()
                        .new_error(MessageTemplate::DataCloneDeserializationVersionError)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }
}

pub const MINIMUM_NON_LEGACY_VERSION: u32 = 13;

impl v8_value_serializer::ValueDeserializer {
    /// Must be called before read_header to enable support for reading the legacy
    /// wire format (i.e., which predates this being shipped).
    ///
    /// Don't use this unless you need to read data written by previous versions of
    /// blink::ScriptValueSerializer.
    pub unsafe fn set_supports_legacy_wire_format(&self, supports_legacy_wire_format: bool) {
        self.private.m().supports_legacy_wire_format = supports_legacy_wire_format;
    }

    /// Reads the underlying wire format version. Likely mostly to be useful to
    /// legacy code reading old wire format versions. Must be called after
    /// read_header.
    pub unsafe fn get_wire_format_version(&self) -> u32 { self.private.deserializer.get_wire_format_version() }

    /// Deserializes a JavaScript value from the buffer.
    pub unsafe fn read_value(&self, context: Local<Context>) -> MaybeLocal<Value> {
        rt::object!(
            api_scope =
                PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_ValueDeserializer_ReadValue)
        );
        let result: MaybeDirectHandle<Object> = if self.get_wire_format_version() > 0 {
            self.private.deserializer.read_object_wrapper()
        } else {
            self.private.deserializer.read_object_using_entire_buffer_for_legacy_format()
        };
        api_scope.escape_maybe_value::<MaybeDirectHandle<Object>, Value, Handle<Object>>(result)
    }

    /// Accepts the array buffer corresponding to the one passed previously to
    /// ValueSerializer::transfer_array_buffer.
    pub unsafe fn transfer_array_buffer(&self, transfer_id: u32, array_buffer: Local<ArrayBuffer>) {
        self.private
            .deserializer
            .transfer_array_buffer(transfer_id, Utils::open_direct_handle_array_buffer(array_buffer.deref()));
    }

    /// Similar to transfer_array_buffer, but for SharedArrayBuffer.
    /// The id is not necessarily in the same namespace as unshared ArrayBuffer
    /// objects.
    pub unsafe fn transfer_shared_array_buffer(&self, transfer_id: u32, shared_array_buffer: Local<SharedArrayBuffer>) {
        self.private.deserializer.transfer_array_buffer(
            transfer_id,
            Utils::open_direct_handle_shared_array_buffer(shared_array_buffer.deref()),
        );
    }

    /// Accepts shared immutable backing stores from ValueSerializer.
    pub unsafe fn set_shared_immutable_backing_stores(&self, backing_stores: Ptr<VectorBackingStore>) {
        rt::scoped!(VectorBackingStore_2, i_stores = VectorBackingStore_2::new());
        i_stores.reserve(backing_stores.size());
        for bs in rt::each(backing_stores.begin_mut().__i, backing_stores.end_mut().__i) {
            rt::scoped!(
                shared_ptr<BackingStoreBase>,
                bs_base = <shared_ptr<BackingStoreBase>>::from_shared_ptr_copy(*bs)
            );
            i_stores.push_back(Ptr::to(&mut rt::scoped(static_pointer_cast::<backing_store::BackingStore>(bs_base)).0));
        }
        self.private.deserializer.set_shared_immutable_backing_stores(Ptr::to(
            &mut rt::scoped(VectorBackingStore_2::new_move(i_stores.p())).0,
        ));
    }

    /// Reads raw data in various common formats to the buffer.
    /// Note that integer types are read in base-128 varint format, not with a
    /// binary copy. For use during an override of Delegate::read_host_object.
    pub unsafe fn read_uint32(&self, value: Ptr<u32>) -> bool { self.private.deserializer.read_uint32(value) }

    pub unsafe fn read_uint64(&self, value: Ptr<usize>) -> bool { self.private.deserializer.read_uint64(value) }

    pub unsafe fn read_double(&self, value: Ptr<f64>) -> bool {
        self.private.deserializer.read_double_with_value(value)
    }

    pub unsafe fn read_raw_bytes(&self, length: usize, data: Ptr<Ptr<rt::c_void>>) -> bool {
        self.private.deserializer.read_raw_bytes_with_data(length, data)
    }
}

impl Value {
    // --- D a t a ---

    pub unsafe fn full_is_undefined(&self) -> bool {
        let result = is_undefined_object(Utils::open_direct_handle_data(self.p().cast()).deref_object());
        rt::dcheck!(result == self.quick_is_undefined());
        result
    }

    pub unsafe fn full_is_null(&self) -> bool {
        let result = is_null_object(Utils::open_direct_handle_data(self.p().cast()).deref_object());
        rt::dcheck!(result == self.quick_is_null());
        result
    }

    pub unsafe fn full_is_true(&self) -> bool {
        let object = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        if is_smi_object(object) {
            return false;
        }
        is_true_object(object)
    }

    pub unsafe fn full_is_false(&self) -> bool {
        let object = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        if is_smi_object(object) {
            return false;
        }
        is_false_object(object)
    }

    /// Returns true if the value is a primitive.
    pub unsafe fn is_primitive(&self) -> bool {
        let object = Utils::open_direct_handle_data(self.p().cast());
        is_primitive(object.deref_object()) && !is_private_symbol(object.deref_object())
    }

    /// Returns true if this value is a function.
    ///
    /// This is equivalent to `typeof value === 'function'` in JS.
    pub unsafe fn is_function(&self) -> bool {
        is_callable(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a symbol or a string.
    ///
    /// This is equivalent to
    /// `typeof value === 'string' || typeof value === 'symbol'` in JS.
    pub unsafe fn is_name(&self) -> bool { is_name(Utils::open_direct_handle_data(self.p().cast()).deref_object()) }

    pub unsafe fn full_is_string(&self) -> bool {
        let result = is_string(Utils::open_direct_handle_data(self.p().cast()).deref_object());
        rt::dcheck!(result == self.quick_is_string());
        result
    }

    /// Returns true if this value is a symbol.
    ///
    /// This is equivalent to `typeof value === 'symbol'` in JS.
    pub unsafe fn is_symbol(&self) -> bool {
        is_public_symbol(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is an array. Note that it will return false for
    /// an Proxy for an array.
    pub unsafe fn is_array(&self) -> bool {
        is_js_array(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is an ArrayBuffer or SharedArrayBuffer.
    pub unsafe fn is_array_buffer_base(&self) -> bool {
        is_js_array_buffer(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is an ArrayBuffer.
    pub unsafe fn is_array_buffer(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        if !is_js_array_buffer(obj) {
            return false;
        }
        !*cast::<JSArrayBuffer, Object, _, Tagged<JSArrayBuffer>>(obj).is_shared().to_ref()
    }

    /// Returns true if this value is an ArrayBufferView.
    pub unsafe fn is_array_buffer_view(&self) -> bool {
        is_js_array_buffer_view(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is one of TypedArrays.
    pub unsafe fn is_typed_array(&self) -> bool {
        is_js_typed_array(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a BigInt64Array.
    pub unsafe fn is_bigint64_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_BIGINT64_ARRAY
    }

    pub unsafe fn is_big_uint64_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_BIG_UINT64_ARRAY
    }

    pub unsafe fn is_float16_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_FLOAT16_ARRAY
    }

    pub unsafe fn is_float32_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_FLOAT32_ARRAY
    }

    pub unsafe fn is_float64_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_FLOAT64_ARRAY
    }

    pub unsafe fn is_int16_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_INT16_ARRAY
    }

    pub unsafe fn is_int32_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_INT32_ARRAY
    }

    pub unsafe fn is_int8_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_INT8_ARRAY
    }

    pub unsafe fn is_uint16_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_UINT16_ARRAY
    }

    pub unsafe fn is_uint32_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_UINT32_ARRAY
    }

    pub unsafe fn is_uint8_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_UINT8_ARRAY
    }

    pub unsafe fn is_uint8_clamped_array(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_typed_array(obj)
            && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_UINT8_CLAMPED_ARRAY
    }

    /// Returns true if this value is a DataView.
    pub unsafe fn is_data_view(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_data_view(obj) || is_js_rab_gsab_data_view(obj)
    }

    /// Returns true if this value is a SharedArrayBuffer.
    pub unsafe fn is_shared_array_buffer(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        if !is_js_array_buffer(obj) {
            return false;
        }
        *Ptr::to(&mut cast::<JSArrayBuffer, Object, _, Tagged<JSArrayBuffer>>(obj).is_shared()).value_move()
    }

    /// Returns true if this value is an object.
    pub unsafe fn is_object(&self) -> bool {
        is_js_receiver(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a number.
    ///
    /// This is equivalent to `typeof value === 'number'` in JS.
    pub unsafe fn is_number(&self) -> bool { is_number(Utils::open_direct_handle_data(self.p().cast()).deref_object()) }

    /// Returns true if this value is a bigint.
    ///
    /// This is equivalent to `typeof value === 'bigint'` in JS.
    pub unsafe fn is_bigint(&self) -> bool { is_bigint(Utils::open_direct_handle_data(self.p().cast()).deref_object()) }

    /// Returns true if this value is a JavaScript Proxy.
    pub unsafe fn is_proxy(&self) -> bool {
        is_js_proxy(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is an Arguments object.
    pub unsafe fn is_arguments_object(&self) -> bool {
        is_js_arguments_object(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a BigInt object.
    pub unsafe fn is_bigint_object(&self) -> bool {
        is_bigint_wrapper(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a Boolean object.
    pub unsafe fn is_boolean_object(&self) -> bool {
        is_boolean_wrapper(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a Number object.
    pub unsafe fn is_number_object(&self) -> bool {
        is_number_wrapper(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a String object.
    pub unsafe fn is_string_object(&self) -> bool {
        is_string_wrapper(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a Symbol object.
    pub unsafe fn is_symbol_object(&self) -> bool {
        is_symbol_wrapper(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a Date.
    pub unsafe fn is_date(&self) -> bool { is_js_date(Utils::open_direct_handle_data(self.p().cast()).deref_object()) }

    /// Returns true if this value is a Map.
    pub unsafe fn is_map(&self) -> bool { is_js_map(Utils::open_direct_handle_data(self.p().cast()).deref_object()) }

    /// Returns true if this value is a Set.
    pub unsafe fn is_set(&self) -> bool { is_js_set(Utils::open_direct_handle_data(self.p().cast()).deref_object()) }

    /// Returns true if this value is a WasmMemoryObject.
    pub unsafe fn is_wasm_memory_object(&self) -> bool {
        is_wasm_memory_object(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a WasmModuleObject.
    pub unsafe fn is_wasm_module_object(&self) -> bool {
        is_wasm_module_object(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is the WasmNull object.
    pub unsafe fn is_wasm_null(&self) -> bool {
        is_wasm_null(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a WeakMap.
    pub unsafe fn is_weak_map(&self) -> bool {
        is_js_weak_map(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a WeakSet.
    pub unsafe fn is_weak_set(&self) -> bool {
        is_js_weak_set(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a WeakRef.
    pub unsafe fn is_weak_ref(&self) -> bool {
        is_js_weak_ref(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is boolean.
    ///
    /// This is equivalent to `typeof value === 'boolean'` in JS.
    pub unsafe fn is_boolean(&self) -> bool {
        is_boolean(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is an `External` object.
    pub unsafe fn is_external(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        is_js_external_object(obj)
    }

    /// Returns true if this value is a 32-bit signed integer.
    pub unsafe fn is_int32(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        if is_smi_object(obj) {
            return true;
        }
        if is_number(obj) {
            return is_int32_double(Object::number_value(cast::<Number, Object, _, _>(obj)));
        }
        false
    }

    /// Returns true if this value is a 32-bit unsigned integer.
    pub unsafe fn is_uint32(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        if is_smi_object(obj) {
            return Smi::to_int(obj) >= 0;
        }
        if is_number(obj) {
            let value = Object::number_value(cast::<Number, Object, _, _>(obj));
            return !is_minus_zero(value)
                && value >= 0.0
                && value <= MAX_UINT32 as f64
                && value == fast_ui2_d(fast_d2_ui(value));
        }
        false
    }

    /// Returns true if this value is a NativeError.
    pub unsafe fn is_native_error(&self) -> bool {
        is_js_error(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a RegExp.
    pub unsafe fn is_regexp(&self) -> bool {
        is_js_regexp(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is an async function.
    pub unsafe fn is_async_function(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        if !is_js_function(obj) {
            return false;
        }
        let func = cast::<JSFunction, Object, _, Tagged<JSFunction>>(obj);
        is_async_function(func.shared().kind())
    }

    /// Returns true if this value is a Generator function.
    pub unsafe fn is_generator_function(&self) -> bool {
        let obj = Utils::open_direct_handle_data(self.p().cast()).deref_object();
        if !is_js_function(obj) {
            return false;
        }
        let func = cast::<JSFunction, Object, _, Tagged<JSFunction>>(obj);
        is_generator_function(func.shared().kind())
    }

    /// Returns true if this value is a Generator object (iterator).
    pub unsafe fn is_generator_object(&self) -> bool {
        is_js_generator_object(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a Map Iterator.
    pub unsafe fn is_map_iterator(&self) -> bool {
        is_js_map_iterator(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a Set Iterator.
    pub unsafe fn is_set_iterator(&self) -> bool {
        is_js_set_iterator(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if this value is a Promise.
    pub unsafe fn is_promise(&self) -> bool {
        is_js_promise(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if the value is a Module Namespace Object.
    pub unsafe fn is_module_namespace_object(&self) -> bool {
        is_js_module_namespace(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Returns true if the value is a Deferred Module Namespace Object, i.e. the
    /// namespace object created by `import defer * as ns from ...`. Note that
    /// is_module_namespace_object() is also true for such values.
    pub unsafe fn is_deferred_module_namespace_object(&self) -> bool {
        is_js_deferred_module_namespace(Utils::open_direct_handle_data(self.p().cast()).deref_object())
    }

    /// Perform the equivalent of `String(value)` in JS.
    pub unsafe fn to_string(&self, context: Local<Context>) -> MaybeLocal<v8_primitive::String> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_string(obj.deref_object()) {
            return MaybeLocal::from_local(to_api_handle::<v8_primitive::String>(obj));
        }
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ToString)
        );
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe_value::<MaybeDirectHandle<String>, v8_primitive::String, Handle_2<String>>(
            Object::to_string_object_direct_handle(i_isolate, obj),
        )
    }

    /// Provide a string representation of this value usable for debugging.
    /// This operation has no observable side effects and will succeed
    /// unless e.g. execution is being terminated.
    pub unsafe fn to_detail_string(&self, context: Local<Context>) -> MaybeLocal<v8_primitive::String> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_string(obj.deref_object()) {
            return MaybeLocal::from_local(to_api_handle::<v8_primitive::String>(obj));
        }
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        MaybeLocal::from_local(Utils::to_local_string(Object::no_side_effects_to_string(i_isolate, obj)))
    }

    /// Perform the equivalent of `Tagged<Object>(value)` in JS.
    pub unsafe fn to_object(&self, context: Local<Context>) -> MaybeLocal<v8_object::Object> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_js_receiver(obj.deref_object()) {
            return MaybeLocal::from_local(to_api_handle::<v8_object::Object>(obj));
        }
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ToObject)
        );
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe_value::<MaybeDirectHandle<JSReceiver>, v8_object::Object, Handle_2<JSReceiver>>(
            Object::to_object_object_direct_handle(i_isolate, obj, Ptr::null()),
        )
    }

    /// Perform the equivalent of `BigInt(value)` in JS.
    pub unsafe fn to_bigint(&self, context: Local<Context>) -> MaybeLocal<v8_primitive::BigInt> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_bigint(obj.deref_object()) {
            return MaybeLocal::from_local(to_api_handle::<v8_primitive::BigInt>(obj));
        }
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ToBigInt)
        );
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe_value::<MaybeDirectHandle<BigInt>, v8_primitive::BigInt, Handle_2<BigInt>>(
            BigInt::from_object_direct_handle(i_isolate, obj),
        )
    }

    /// Returns the equivalent of `ToBoolean()->Value()`.
    pub unsafe fn boolean_value(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> bool {
        Object::boolean_value::<Isolate>(
            Utils::open_direct_handle_data(self.p().cast()).deref_object(),
            v8_isolate.cast(),
        )
    }

    /// Perform `to_primitive(value)` as specified in:
    /// https://tc39.es/ecma262/#sec-toprimitive.
    pub unsafe fn to_primitive(&self, context: Local<Context>) -> MaybeLocal<Primitive> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_primitive(obj.deref_object()) {
            return MaybeLocal::from_local(to_api_handle::<Primitive>(obj));
        }
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ToPrimitive)
        );
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe::<Primitive>(
            Utils::to_maybe_local_maybe_direct_handle::<_, Self, Handle<Object>>(
                Object::to_primitive_object_direct_handle(i_isolate, obj, ToPrimitiveHint::Default),
            )
            .as_::<Primitive>(),
        )
    }

    /// Perform `ToNumeric(value)` as specified in:
    /// https://tc39.es/ecma262/#sec-tonumeric.
    pub unsafe fn to_numeric(&self, context: Local<Context>) -> MaybeLocal<Numeric> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_numeric(obj.deref_object()) {
            return MaybeLocal::from_local(to_api_handle::<Numeric>(obj));
        }
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ToNumeric)
        );
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe::<Numeric>(
            Utils::to_maybe_local_maybe_direct_handle::<_, Self, Handle<Object>>(Object::to_numeric_direct_handle(
                i_isolate, obj,
            ))
            .as_::<Numeric>(),
        )
    }

    /// Perform the equivalent of `Boolean(value)` in JS. This can never fail.
    pub unsafe fn to_boolean(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Boolean> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        to_api_handle(DirectHandle::<Object, Handle<Object>>::from_handle_boolean(
            i_isolate.factory().to_boolean(self.boolean_value(v8_isolate)),
        ))
    }

    /// Perform the equivalent of `Number(value)` in JS.
    pub unsafe fn to_number(&self, context: Local<Context>) -> MaybeLocal<v8_primitive::Number> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_number(obj.deref_object()) {
            return MaybeLocal::from_local(to_api_handle::<v8_primitive::Number>(obj));
        }
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ToNumber)
        );
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe::<v8_primitive::Number>(
            Utils::to_maybe_local_number(Object::to_number_object_direct_handle(i_isolate, obj))
                .as_::<v8_primitive::Number>(),
        )
    }

    /// Perform the equivalent of `Number(value)` in JS and convert the result
    /// to an integer. Negative values are rounded up, positive values are rounded
    /// down. NaN is converted to 0. Infinite values yield undefined results.
    pub unsafe fn to_integer(&self, context: Local<Context>) -> MaybeLocal<Integer> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_smi_object(obj.deref_object()) {
            return MaybeLocal::from_local(to_api_handle::<Integer>(obj));
        }
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ToInteger)
        );
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe::<Integer>(
            Utils::to_maybe_local_number(Object::to_integer_direct_handle(i_isolate, obj)).as_::<Integer>(),
        )
    }

    /// Perform the equivalent of `Number(value)` in JS and convert the result
    /// to a signed 32-bit integer by performing the steps in
    /// https://tc39.es/ecma262/#sec-toint32.
    pub unsafe fn to_int32(&self, context: Local<Context>) -> MaybeLocal<Int32> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_smi_object(obj.deref_object()) {
            return MaybeLocal::from_local(to_api_handle::<Int32>(obj));
        }
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ToInt32));
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe::<Int32>(
            Utils::to_maybe_local_number(Object::to_int32_direct_handle(i_isolate, obj)).as_::<Int32>(),
        )
    }

    /// Perform the equivalent of `Number(value)` in JS and convert the result
    /// to an unsigned 32-bit integer by performing the steps in
    /// https://tc39.es/ecma262/#sec-touint32.
    pub unsafe fn to_uint32(&self, context: Local<Context>) -> MaybeLocal<Uint32> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_smi_object(obj.deref_object()) && Smi::to_int(obj.deref_object()) >= 0 {
            return MaybeLocal::from_local(to_api_handle::<Uint32>(obj));
        }
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ToUint32)
        );
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe::<Uint32>(
            Utils::to_maybe_local_number(Object::to_uint32_isolate(i_isolate, obj)).as_::<Uint32>(),
        )
    }
}

/// Note: This method is deprecated.
pub unsafe fn isolate_from_never_read_only_space_object(obj: usize) -> Ptr<Isolate> { Isolate::Current() }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn should_throw_on_error(i_isolate: Ptr<Isolate>) -> bool {
    matches!(get_should_throw(i_isolate, nothing::<ShouldThrow>()), ShouldThrow::ThrowOnError)
}

impl Internals {
    pub unsafe fn check_initialized_impl(external_isolate: Ptr<v8_isolate::Isolate>) {
        let i_isolate = external_isolate.cast::<Isolate>();
        Utils::api_check(
            !i_isolate.is_null() && !i_isolate.is_dead(),
            c"i::Internals::CheckInitialized".p(),
            c"Isolate is not initialized or V8 has died".p(),
        );
    }
}

impl Value {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        Utils::api_check(that.is_value(), c"v8::Value::Cast".p(), c"Data is not a Value".p());
    }
}

impl External {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        Utils::api_check(
            that.is_value() && Value::cast(that).is_external(),
            c"v8::External::Cast".p(),
            c"Value is not an External".p(),
        );
    }
}

impl v8_object::Object {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast());
        Utils::api_check(is_js_receiver(obj.deref_object()), c"v8::Object::Cast".p(), c"Value is not an Object".p());
    }
}

impl Function {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast());
        Utils::api_check(is_callable(obj.deref_object()), c"v8::Function::Cast".p(), c"Value is not a Function".p());
    }
}

impl Boolean {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(is_boolean(obj.deref_object()), c"v8::Boolean::Cast".p(), c"Value is not a Boolean".p());
    }
}

impl v8_primitive::Name {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(is_name(obj.deref_object()), c"v8::Name::Cast".p(), c"Value is not a Name".p());
    }
}

impl v8_primitive::String {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(is_string(obj.deref_object()), c"v8::String::Cast".p(), c"Value is not a String".p());
    }
}

impl v8_primitive::Symbol {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(is_symbol(obj.deref_object()), c"v8::Symbol::Cast".p(), c"Value is not a Symbol".p());
    }
}

impl Private {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(
            is_symbol(obj.deref_object()) && cast::<Symbol, Object, _, DirectHandle<Symbol>>(obj).is_any_private(),
            c"v8::Private::Cast".p(),
            c"Value is not a Private".p(),
        );
    }
}

impl v8_data::FixedArray {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(
            is_fixed_array(obj.deref_object()),
            c"v8::FixedArray::Cast".p(),
            c"Value is not a FixedArray".p(),
        );
    }
}

impl ModuleRequest {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(
            is_module_request(obj.deref_object()),
            c"v8::ModuleRequest::Cast".p(),
            c"Value is not a ModuleRequest".p(),
        );
    }
}

impl v8_script::Module {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(is_module(obj.deref_object()), c"v8::Module::Cast".p(), c"Value is not a Module".p());
    }
}

impl Numeric {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(is_numeric(obj.deref_object()), c"v8::Numeric::Cast()".p(), c"Value is not a Numeric".p());
    }
}

impl v8_primitive::Number {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(is_number(obj.deref_object()), c"v8::Number::Cast()".p(), c"Value is not a Number".p());
    }
}

impl Integer {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(is_number(obj.deref_object()), c"v8::Integer::Cast".p(), c"Value is not an Integer".p());
    }
}

impl Int32 {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        Utils::api_check(
            Value::cast(that).is_int32(),
            c"v8::Int32::Cast".p(),
            c"Value is not a 32-bit signed integer".p(),
        );
    }
}

impl Uint32 {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        Utils::api_check(
            Value::cast(that).is_uint32(),
            c"v8::Uint32::Cast".p(),
            c"Value is not a 32-bit unsigned integer".p(),
        );
    }
}

impl v8_primitive::BigInt {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        Utils::api_check(Value::cast(that).is_bigint(), c"v8::BigInt::Cast".p(), c"Value is not a BigInt".p());
    }
}

impl Context {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(is_context(obj.deref_object()), c"v8::Context::Cast".p(), c"Value is not a Context".p());
    }
}

impl Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast());
        Utils::api_check(is_js_array(obj.deref_object()), c"v8::Array::Cast".p(), c"Value is not an Array".p());
    }
}

impl Map {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast());
        Utils::api_check(is_js_map(obj.deref_object()), c"v8::Map::Cast".p(), c"Value is not a Map".p());
    }
}

impl Set {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast());
        Utils::api_check(is_js_set(obj.deref_object()), c"v8_Set_Cast".p(), c"Value is not a Set".p());
    }
}

impl Promise {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        Utils::api_check(that.is_promise(), c"v8::Promise::Cast".p(), c"Value is not a Promise".p());
    }
}

impl PromiseResolver {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        Utils::api_check(
            that.is_promise(),
            c"v8::Promise::Resolver::Cast".p(),
            c"Value is not a Promise::Resolver".p(),
        );
    }
}

impl Proxy {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        Utils::api_check(that.is_proxy(), c"v8::Proxy::Cast".p(), c"Value is not a Proxy".p());
    }
}

impl v8_wasm::WasmMemoryObject {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        Utils::api_check(
            that.is_wasm_memory_object(),
            c"v8::WasmMemoryObject::Cast".p(),
            c"Value is not a WasmMemoryObject".p(),
        );
    }
}

impl v8_wasm::WasmModuleObject {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        Utils::api_check(
            that.is_wasm_module_object(),
            c"v8::WasmModuleObject::Cast".p(),
            c"Value is not a WasmModuleObject".p(),
        );
    }
}

impl CppHeapExternal {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        Utils::api_check(
            that.is_cpp_heap_external(),
            c"v8::CppHeapExternal::Cast".p(),
            c"Value is not a CppHeapExternal".p(),
        );
    }
}

impl BackingStore {
    pub unsafe fn destroy(&self) {
        let i_this = self.p().cast::<backing_store::BackingStore>();
        i_this.destroy(); // manually call internal destructor
    }

    /// Return a pointer to the beginning of the memory block for this backing
    /// store. The pointer is only valid as long as this backing store object
    /// lives.
    pub unsafe fn data(&self) -> Ptr<rt::c_void> { self.p().cast::<backing_store::BackingStore>().buffer_start() }

    /// The length (in bytes) of this backing store.
    pub unsafe fn byte_length(&self) -> usize {
        self.p().cast::<backing_store::BackingStore>().byte_length(MEMORY_ORDER_RELAXED)
    }

    /// Returns the contents of this backing store as a span of bytes.
    pub unsafe fn byte_span(&self) -> span<u8> { span::with_first(self.data().cast(), self.byte_length()) }

    /// The maximum length (in bytes) that this backing store may grow to.
    ///
    /// If this backing store was created for a resizable ArrayBuffer or a growable
    /// SharedArrayBuffer, it is >= byte_length(). Otherwise it is ==
    /// byte_length().
    pub unsafe fn max_byte_length(&self) -> usize { self.p().cast::<backing_store::BackingStore>().max_byte_length() }

    /// Indicates whether the backing store was created for an ArrayBuffer or
    /// a SharedArrayBuffer.
    pub unsafe fn is_shared(&self) -> bool {
        *Ptr::to(&mut self.p().cast::<backing_store::BackingStore>().is_shared()).value_move()
    }

    /// Indicates whether the backing store is immutable.
    pub unsafe fn is_immutable(&self) -> bool {
        *Ptr::to(&mut self.p().cast::<backing_store::BackingStore>().is_immutable()).value_move()
    }

    /// Indicates whether the backing store was created for a resizable ArrayBuffer
    /// or a growable SharedArrayBuffer, and thus may be resized by user JavaScript
    /// code.
    pub unsafe fn is_resizable_by_user_java_script(&self) -> bool {
        *Ptr::to(&mut self.p().cast::<backing_store::BackingStore>().is_resizable_by_js()).value_move()
    }

    /// If the memory block of a BackingStore is static or is managed manually,
    /// then this empty deleter along with nullptr deleter_data can be passed to
    /// ArrayBuffer::new_backing_store to indicate that.
    ///
    /// The manually managed case should be used with caution and only when it
    /// is guaranteed that the memory block freeing happens after detaching its
    /// ArrayBuffer.
    // DCHECK_NULL(deleter_data);
    pub unsafe fn empty_deleter(data: Ptr<rt::c_void>, length: usize, deleter_data: Ptr<rt::c_void>) {}
}

impl ArrayBufferBase {
    /// Get a shared pointer to the backing store of this array buffer. This
    /// pointer coordinates the lifetime management of the internal storage
    /// with any live ArrayBuffers on the heap, even across isolates. The embedder
    /// should not attempt to manage lifetime of the storage through other means.
    ///
    /// The returned shared pointer will not be empty, even if the ArrayBuffer has
    /// been detached. Use |was_detached| to tell if it has been detached instead.
    pub unsafe fn get_backing_store(&self) -> shared_ptr<BackingStore> {
        let self_ = Utils::open_direct_handle_array_buffer_base(self.p());
        rt::scoped!(shared_ptr<backing_store::BackingStore>, backing_store = self_.get_backing_store());
        if !backing_store.to_bool() {
            backing_store.assign_unique_ptr::<default_delete<backing_store::BackingStore>, _>(Ptr::to(
                &mut rt::scoped(backing_store::BackingStore::empty_backing_store(self_.is_shared())).0,
            ));
        }
        rt::scoped!(
            shared_ptr<BackingStoreBase>,
            bs_base = <shared_ptr<BackingStoreBase>>::from_shared_ptr_copy(backing_store)
        );
        static_pointer_cast(bs_base)
    }

    /// More efficient shortcut for get_backing_store()->Data(). The returned pointer
    /// is valid as long as the ArrayBuffer is alive.
    pub unsafe fn data(&self) -> Ptr<rt::c_void> {
        Utils::open_direct_handle_array_buffer_base(self.p()).backing_store()
    }

    /// More efficient shortcut for
    /// get_backing_store()->is_resizable_by_user_java_script().
    pub unsafe fn is_resizable_by_user_java_script(&self) -> bool {
        *Ptr::to(&mut Utils::open_direct_handle_array_buffer_base(self.p()).is_resizable_by_js()).value_move()
    }
}

pub unsafe fn copy_array_buffer_bytes_impl_no_is_shared(
    source_buffer: Ptr<rt::c_void>,
    mut source_start: usize,
    source_length: usize,
    target_buffer: Ptr<rt::c_void>,
    mut target_start: usize,
    target_length: usize,
    mut bytes_to_copy: usize,
) -> usize {
    source_start = source_start.min(source_length);
    target_start = target_start.min(target_length);
    let source_size = source_length.wrapping_sub(source_start);
    let target_size = target_length.wrapping_sub(target_start);
    bytes_to_copy = bytes_to_copy.min(source_size).min(target_size);
    if bytes_to_copy == 0 {
        return 0;
    }
    let src = source_buffer.cast::<i8>().add(source_start);
    let dst = target_buffer.cast::<i8>().add(target_start);
    rt::memmove(dst.cast::<rt::c_void>(), src.cast::<rt::c_void>(), bytes_to_copy);
    bytes_to_copy
}

pub unsafe fn copy_array_buffer_bytes_impl_is_shared(
    source_buffer: Ptr<rt::c_void>,
    mut source_start: usize,
    source_length: usize,
    target_buffer: Ptr<rt::c_void>,
    mut target_start: usize,
    target_length: usize,
    mut bytes_to_copy: usize,
) -> usize {
    source_start = source_start.min(source_length);
    target_start = target_start.min(target_length);
    let source_size = source_length.wrapping_sub(source_start);
    let target_size = target_length.wrapping_sub(target_start);
    bytes_to_copy = bytes_to_copy.min(source_size).min(target_size);
    if bytes_to_copy == 0 {
        return 0;
    }
    let src = source_buffer.cast::<i8>().add(source_start);
    let dst = target_buffer.cast::<i8>().add(target_start);
    relaxed_memmove(dst, src, bytes_to_copy);
    bytes_to_copy
}

impl ArrayBufferBase {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        Utils::api_check(
            is_js_array_buffer(Utils::open_direct_handle_data(that.cast()).deref_object()),
            c"v8::ArrayBufferBase::Cast()".p(),
            c"Value is not an ArrayBuffer or SharedArrayBuffer".p(),
        );
    }
}

impl ArrayBuffer {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_array_buffer(obj)
                && !*cast::<JSArrayBuffer, Object, _, Tagged<JSArrayBuffer>>(obj).is_shared().to_ref(),
            c"v8::ArrayBuffer::Cast()".p(),
            c"Value is not an ArrayBuffer".p(),
        );
    }
}

impl ArrayBufferView {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_array_buffer_view(obj),
            c"v8::ArrayBufferView::Cast()".p(),
            c"Value is not an ArrayBufferView".p(),
        );
    }
}

impl TypedArray {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(is_js_typed_array(obj), c"v8::TypedArray::Cast()".p(), c"Value is not a TypedArray".p());
    }
}

impl BigInt64Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_BIGINT64_ARRAY,
            c"v8::BigInt64Array::Cast()".p(),
            c"Value is not a BigInt64Array".p(),
        );
    }
}

impl BigUint64Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_BIG_UINT64_ARRAY,
            c"v8::BigUint64Array::Cast()".p(),
            c"Value is not a BigUint64Array".p(),
        );
    }
}

impl Float16Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_FLOAT16_ARRAY,
            c"v8::Float16Array::Cast()".p(),
            c"Value is not a Float16Array".p(),
        );
    }
}

impl Float32Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_FLOAT32_ARRAY,
            c"v8::Float32Array::Cast()".p(),
            c"Value is not a Float32Array".p(),
        );
    }
}

impl Float64Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_FLOAT64_ARRAY,
            c"v8::Float64Array::Cast()".p(),
            c"Value is not a Float64Array".p(),
        );
    }
}

impl Int16Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_INT16_ARRAY,
            c"v8::Int16Array::Cast()".p(),
            c"Value is not a Int16Array".p(),
        );
    }
}

impl Int32Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_INT32_ARRAY,
            c"v8::Int32Array::Cast()".p(),
            c"Value is not a Int32Array".p(),
        );
    }
}

impl Int8Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_INT8_ARRAY,
            c"v8::Int8Array::Cast()".p(),
            c"Value is not a Int8Array".p(),
        );
    }
}

impl Uint16Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_UINT16_ARRAY,
            c"v8::Uint16Array::Cast()".p(),
            c"Value is not a Uint16Array".p(),
        );
    }
}

impl Uint32Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_UINT32_ARRAY,
            c"v8::Uint32Array::Cast()".p(),
            c"Value is not a Uint32Array".p(),
        );
    }
}

impl Uint8Array {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_UINT8_ARRAY,
            c"v8::Uint8Array::Cast()".p(),
            c"Value is not a Uint8Array".p(),
        );
    }
}

impl Uint8ClampedArray {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_typed_array(obj)
                && cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(obj).type_() == EXTERNAL_UINT8_CLAMPED_ARRAY,
            c"v8::Uint8ClampedArray::Cast()".p(),
            c"Value is not a Uint8ClampedArray".p(),
        );
    }
}

impl DataView {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_data_view(obj) || is_js_rab_gsab_data_view(obj),
            c"v8::DataView::Cast()".p(),
            c"Value is not a DataView".p(),
        );
    }
}

impl SharedArrayBuffer {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_js_array_buffer(obj)
                && *cast::<JSArrayBuffer, Object, _, Tagged<JSArrayBuffer>>(obj).is_shared().to_ref(),
            c"v8::SharedArrayBuffer::Cast()".p(),
            c"Value is not a SharedArrayBuffer".p(),
        );
    }
}

impl Date {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(is_js_date(obj), c"v8::Date::Cast()".p(), c"Value is not a Date".p());
    }
}

impl StringObject {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(is_string_wrapper(obj), c"v8::StringObject::Cast()".p(), c"Value is not a StringObject".p());
    }
}

impl SymbolObject {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(is_symbol_wrapper(obj), c"v8::SymbolObject::Cast()".p(), c"Value is not a SymbolObject".p());
    }
}

impl NumberObject {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(is_number_wrapper(obj), c"v8::NumberObject::Cast()".p(), c"Value is not a NumberObject".p());
    }
}

impl BigIntObject {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(is_bigint_wrapper(obj), c"v8::BigIntObject::Cast()".p(), c"Value is not a BigIntObject".p());
    }
}

impl BooleanObject {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(
            is_boolean_wrapper(obj),
            c"v8::BooleanObject::Cast()".p(),
            c"Value is not a BooleanObject".p(),
        );
    }
}

impl RegExp {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast()).deref_object();
        Utils::api_check(is_js_regexp(obj), c"v8::RegExp::Cast()".p(), c"Value is not a RegExp".p());
    }
}

impl Value {
    /// Returns the equivalent of `to_number()->Value()`.
    pub unsafe fn number_value(&self, context: Local<Context>) -> Maybe<f64> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_number(obj.deref_object()) {
            return just(Object::number_value(cast::<Number, Object, _, _>(obj.deref_object())));
        }
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Value_NumberValue)
        );
        let mut num = DirectHandle::<Number, Handle<Number>>::new();
        if !Object::to_number_object_direct_handle(i_isolate, obj).to_handle_direct_handle_ptr(num.p()) {
            return Maybe::<f64>::new_f64();
        }
        just(Object::number_value(num.deref()))
    }

    /// Returns the equivalent of `to_integer()->Value()`.
    pub unsafe fn integer_value(&self, context: Local<Context>) -> Maybe<isize> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_number(obj.deref_object()) {
            return just(number_to_int64(obj.deref_object()));
        }
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Value_IntegerValue
            )
        );
        let mut num = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::to_integer_direct_handle(i_isolate, obj).to_handle_number(num.p()) {
            return Maybe::<isize>::new_isize();
        }
        just(number_to_int64(num.deref_object()))
    }

    /// Returns the equivalent of `to_int32()->Value()`.
    pub unsafe fn int32_value(&self, context: Local<Context>) -> Maybe<i32> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_number(obj.deref_object()) {
            return just(number_to_int32(obj.deref_object()));
        }
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Value_Int32Value)
        );
        let mut num = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::to_int32_direct_handle(i_isolate, obj).to_handle_number(num.p()) {
            return Maybe::<i32>::new_i32();
        }
        just(if is_smi_object(num.deref_object()) {
            Smi::to_int(num.deref_object())
        } else {
            rt::f64_to_i32(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(num.deref_object()).value())
        })
    }

    /// Returns the equivalent of `to_uint32()->Value()`.
    pub unsafe fn uint32_value(&self, context: Local<Context>) -> Maybe<u32> {
        let obj = Utils::open_direct_handle_data(self.p().cast());
        if is_number(obj.deref_object()) {
            return just(number_to_uint32(obj.deref_object()));
        }
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Value_Uint32Value)
        );
        let mut num = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::to_uint32_isolate(i_isolate, obj).to_handle_number(num.p()) {
            return Maybe::<u32>::new_2();
        }
        just(if is_smi_object(num.deref_object()) {
            Smi::to_int(num.deref_object()) as u32
        } else {
            rt::f64_to_u32(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(num.deref_object()).value())
        })
    }

    /// Attempts to convert a string to an array index.
    /// Returns an empty handle if the conversion fails.
    pub unsafe fn to_array_index(&self, context: Local<Context>) -> MaybeLocal<Uint32> {
        let self_ = Utils::open_direct_handle_data(self.p().cast());
        if is_smi_object(self_.deref_object()) {
            if Smi::to_int(self_.deref_object()) >= 0 {
                return MaybeLocal::from_local(Utils::uint32_to_local(self_));
            }
            return MaybeLocal::new();
        }
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ToArrayIndex)
        );
        let i_isolate = api_scope.i_isolate();
        let mut string_obj = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::to_string_object_direct_handle(i_isolate, self_).to_handle_string(string_obj.p()) {
            return MaybeLocal::new();
        }
        let str_ = cast::<String, Object, _, DirectHandle<String>>(string_obj);
        let mut index: u32 = 0;
        if !str_.as_array_index(index.p()) {
            return MaybeLocal::new();
        }
        let value: DirectHandle<Number, Handle<Number>> = if index <= Smi::MAX_VALUE as u32 {
            direct_handle_tagged::<Number, _, Handle<Number>>(
                TaggedUnion::<Number, TaggedObject>::from_tagged_smi(Smi::from_int(index as i32)),
                i_isolate,
            )
        } else {
            DirectHandle::<Number, Handle<Number>>::from_handle(i_isolate.factory().new_number_young(index as f64))
        };
        MaybeLocal::from_local(api_scope.escape::<Uint32>(Utils::uint32_to_local(
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_number(value),
        )))
    }

    /// JS ==
    pub unsafe fn equals(&self, context: Local<Context>, that: Local<Self>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Value_Equals)
        );
        let self_ = Utils::open_direct_handle_data(self.p().cast());
        let other = Utils::open_direct_handle_data(that.deref().cast());
        Object::equals(i_isolate, self_, other)
    }

    pub unsafe fn strict_equals(&self, that: Local<Self>) -> bool {
        let self_ = Utils::open_direct_handle_data(self.p().cast());
        let other = Utils::open_direct_handle_data(that.deref().cast());
        Object::strict_equals(self_.deref_object(), other.deref_object())
    }

    pub unsafe fn same_value(&self, that: Local<Self>) -> bool {
        let self_ = Utils::open_direct_handle_data(self.p().cast());
        let other = Utils::open_direct_handle_data(that.deref().cast());
        Object::same_value(self_.deref_object(), other.deref_object())
    }

    pub unsafe fn type_of(&self, external_isolate: Ptr<v8_isolate::Isolate>) -> Local<v8_primitive::String> {
        let i_isolate = external_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        Utils::to_local::<String, _, v8_primitive::String>(Object::type_of(
            i_isolate,
            Utils::open_direct_handle_data(self.p().cast()),
        ))
    }

    pub unsafe fn instance_of(&self, context: Local<Context>, object: Local<v8_object::Object>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Value_InstanceOf)
        );
        let mut left = DirectHandle::<JSAny, Handle<JSAny>>::new();
        if !Utils::api_check(
            try_cast_direct_handle::<_, _, _, _, TaggedObject, CastTraitsImplUnion<JSAny>, (), _, _, _, _>(
                Utils::open_direct_handle_data(self.p().cast()),
                left.p(),
            ),
            c"Value::InstanceOf".p(),
            c"Invalid type, must be a JS primitive or object.".p(),
        ) {
            return Maybe::<bool>::new_bool();
        }
        let right = Utils::open_direct_handle_object(object.deref());
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::instance_of(i_isolate, left, DirectHandle::from_direct_handle_js_receiver(right))
            .to_handle_direct_handle_direct_handle_ptr(result.p())
        {
            return Maybe::<bool>::new_bool();
        }
        just(is_true_object(result.deref_object()))
    }

    /// Get the hash of this value. The hash is not guaranteed to be
    /// unique. For |Object| and |Name| instances the result is equal to
    /// |get_identity_hash|. Hashes are not guaranteed to be stable across
    /// different isolates or processes.
    pub unsafe fn get_hash(&self) -> u32 {
        let self_ = Utils::open_direct_handle_data(self.p().cast());
        let hash = Object::get_hash(self_.deref_object());
        if is_smi_object(hash) {
            return cast::<Smi, Object, _, TaggedSmi>(hash).value() as u32;
        }
        let obj = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(self_);
        let i_isolate = Isolate::Current();
        obj.get_or_create_identity_hash(i_isolate).value() as u32
    }
}

impl v8_object::Object {
    /// Set only return just(true) or Empty(), so if it should never fail, use
    /// result.Check().
    pub unsafe fn set(&self, context: Local<Context>, key: Local<Value>, value: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Object_Set)
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_data(key.deref().cast());
        let value_obj = Utils::open_direct_handle_data(value.deref().cast());
        if Runtime::set_object_property(
            i_isolate,
            DirectHandle::from_direct_handle_js_receiver(self_),
            key_obj,
            value_obj,
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::DontThrow),
        )
        .is_null()
        {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }

    pub unsafe fn set_with_receiver(
        &self,
        context: Local<Context>,
        key: Local<Value>,
        value: Local<Value>,
        receiver: MaybeLocal<Self>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Object_Set)
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_data(key.deref().cast());
        let value_obj = Utils::open_direct_handle_data(value.deref().cast());
        let mut receiver_obj = MaybeDirectHandle::<JSReceiver>::new();
        if !receiver.is_empty() {
            receiver_obj = MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_object(
                receiver.to_local_checked().deref(),
            ));
        }
        if Runtime::set_object_property_js_any(
            i_isolate,
            DirectHandle::from_direct_handle_js_receiver(self_),
            key_obj,
            value_obj,
            MaybeDirectHandle::from_maybe_direct_handle(receiver_obj),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::DontThrow),
        )
        .is_null()
        {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }

    pub unsafe fn set_u32(&self, context: Local<Context>, index: u32, value: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Object_Set)
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let value_obj = Utils::open_handle_data(value.deref().cast());
        if Object::set_element(
            i_isolate,
            DirectHandle::from_direct_handle_js_receiver(self_),
            index,
            DirectHandle::from_handle(value_obj),
            ShouldThrow::DontThrow,
        )
        .is_null()
        {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }

    /// Implements create_data_property(O, P, V), see
    /// https://tc39.es/ecma262/#sec-createdataproperty.
    ///
    /// Defines a configurable, writable, enumerable property with the given value
    /// on the object unless the property already exists and is not configurable
    /// or the object is not extensible.
    ///
    /// Returns true on success.
    pub unsafe fn create_data_property(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
        value: Local<Value>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_name(key.deref());
        let value_obj = Utils::open_direct_handle_data(value.deref().cast());
        rt::local!(lookup_key = PropertyKey::construct_direct_handle(i_isolate, key_obj));
        if is_js_object_heap_object(self_.deref().base) {
            rt::object!(
                api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                    i_isolate,
                    context,
                    RuntimeCallCounterId::API_Object_CreateDataProperty
                )
            );
            return JSObject::create_data_property(
                i_isolate,
                cast::<JSObject, JSReceiver, _, _>(self_),
                *lookup_key,
                value_obj,
                just(ShouldThrow::DontThrow),
            );
        }
        // JSProxy or WasmObject or other non-JSObject.
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_CreateDataProperty
            )
        );
        JSReceiver::create_data_property_property_key(
            i_isolate,
            self_,
            *lookup_key,
            value_obj,
            just(ShouldThrow::DontThrow),
        )
    }

    pub unsafe fn create_data_property_u32(
        &self,
        context: Local<Context>,
        index: u32,
        value: Local<Value>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        let self_ = Utils::open_direct_handle_object(self.p());
        let value_obj = Utils::open_direct_handle_data(value.deref().cast());
        let lookup_key = PropertyKey::new(i_isolate, index as f64);
        if is_js_object_heap_object(self_.deref().base) {
            rt::object!(
                api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                    i_isolate,
                    context,
                    RuntimeCallCounterId::API_Object_CreateDataProperty
                )
            );
            return JSObject::create_data_property(
                i_isolate,
                cast::<JSObject, JSReceiver, _, _>(self_),
                lookup_key,
                value_obj,
                just(ShouldThrow::DontThrow),
            );
        }
        // JSProxy or WasmObject or other non-JSObject.
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_CreateDataProperty
            )
        );
        JSReceiver::create_data_property_property_key(
            i_isolate,
            self_,
            lookup_key,
            value_obj,
            just(ShouldThrow::DontThrow),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorPrivateData {
    pub desc: property_descriptor::PropertyDescriptor,
}

impl PropertyDescriptorPrivateData {
    #[inline]
    pub unsafe fn new() -> Self { Self { desc: property_descriptor::PropertyDescriptor::new() } }
}

impl PropertyDescriptor {
    /// GenericDescriptor
    pub unsafe fn construct(&self) {
        self.m().private = rt::new_at(
            rt::operator_new(size_of::<PropertyDescriptorPrivateData>()).cast::<PropertyDescriptorPrivateData>(),
            PropertyDescriptorPrivateData::new(),
        );
    }

    /// DataDescriptor
    pub unsafe fn construct_with_value(&self, value: Local<Value>) {
        self.m().private = rt::new_at(
            rt::operator_new(size_of::<PropertyDescriptorPrivateData>()).cast::<PropertyDescriptorPrivateData>(),
            PropertyDescriptorPrivateData::new(),
        );
        self.private.desc.set_value(cast::<JSAny, Object, _, _>(Utils::open_direct_handle_data(value.deref().cast())));
    }

    /// DataDescriptor with writable property
    /// DataDescriptor with writable field
    pub unsafe fn construct_with_value_and_writable(&self, value: Local<Value>, writable: bool) {
        self.m().private = rt::new_at(
            rt::operator_new(size_of::<PropertyDescriptorPrivateData>()).cast::<PropertyDescriptorPrivateData>(),
            PropertyDescriptorPrivateData::new(),
        );
        self.private.desc.set_value(cast::<JSAny, Object, _, _>(Utils::open_direct_handle_data(value.deref().cast())));
        self.private.desc.set_writable(writable);
    }

    /// AccessorDescriptor
    pub unsafe fn construct_with_get(&self, get: Local<Value>, set: Local<Value>) {
        self.m().private = rt::new_at(
            rt::operator_new(size_of::<PropertyDescriptorPrivateData>()).cast::<PropertyDescriptorPrivateData>(),
            PropertyDescriptorPrivateData::new(),
        );
        // DCHECK(get.is_empty() || get->IsUndefined() || get->is_function());
        // DCHECK(set.is_empty() || set->IsUndefined() || set->is_function());
        self.private.desc.set_get(DirectHandle::from_direct_handle_js_any(cast::<JSAny, Object, _, _>(
            Utils::open_direct_handle_data(get.deref().cast()),
        )));
        self.private.desc.set_set(DirectHandle::from_direct_handle_js_any(cast::<JSAny, Object, _, _>(
            Utils::open_direct_handle_data(set.deref().cast()),
        )));
    }

    pub unsafe fn destroy(&self) {
        if !self.private.is_null() {
            rt::operator_delete(self.private.cast::<rt::c_void>());
        }
    }

    // DCHECK(private->desc.has_value());
    pub unsafe fn value(&self) -> Local<Value> { Utils::to_local_js_any(self.private.desc.value()) }

    // DCHECK(private->desc.has_get());
    pub unsafe fn get(&self) -> Local<Value> { Utils::to_local_smi(self.private.desc.get()) }

    // DCHECK(private->desc.has_set());
    pub unsafe fn set(&self) -> Local<Value> { Utils::to_local_smi(self.private.desc.set()) }

    pub unsafe fn has_value(&self) -> bool { self.private.desc.has_value() }

    pub unsafe fn has_get(&self) -> bool { self.private.desc.has_get() }

    pub unsafe fn has_set(&self) -> bool { self.private.desc.has_set() }

    // DCHECK(private->desc.has_writable());
    pub unsafe fn writable(&self) -> bool { self.private.desc.writable() }

    pub unsafe fn has_writable(&self) -> bool { self.private.desc.has_writable() }

    pub unsafe fn set_enumerable(&self, enumerable: bool) { self.private.desc.set_enumerable(enumerable); }

    // DCHECK(private->desc.has_enumerable());
    pub unsafe fn enumerable(&self) -> bool { self.private.desc.enumerable() }

    pub unsafe fn has_enumerable(&self) -> bool { self.private.desc.has_enumerable() }

    pub unsafe fn set_configurable(&self, configurable: bool) { self.private.desc.set_configurable(configurable); }

    // DCHECK(private->desc.has_configurable());
    pub unsafe fn configurable(&self) -> bool { self.private.desc.configurable() }

    pub unsafe fn has_configurable(&self) -> bool { self.private.desc.has_configurable() }
}

impl v8_object::Object {
    /// Implements [[define_own_property]] for data property case, see
    /// https://tc39.es/ecma262/#table-essential-internal-methods.
    ///
    /// In general, create_data_property will be faster, however, does not allow
    /// for specifying attributes.
    ///
    /// Returns true on success.
    pub unsafe fn define_own_property(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
        value: Local<Value>,
        attributes: PropertyAttribute,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_name(key.deref());
        let value_obj = Utils::open_direct_handle_data(value.deref().cast());
        let mut desc = property_descriptor::PropertyDescriptor::new();
        desc.set_writable((attributes & READ_ONLY) as i32 == 0);
        desc.set_enumerable((attributes & DONT_ENUM) as i32 == 0);
        desc.set_configurable((attributes & DONT_DELETE) as i32 == 0);
        desc.set_value(cast::<JSAny, Object, _, _>(value_obj));
        if is_js_object_heap_object(self_.deref().base) {
            // If it's not a JSProxy, i::JSReceiver::define_own_property should never run
            // a script.
            rt::object!(
                api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                    i_isolate,
                    context,
                    RuntimeCallCounterId::API_Object_DefineOwnProperty
                )
            );
            return JSReceiver::define_own_property(
                i_isolate,
                self_,
                DirectHandle::from_direct_handle_name(key_obj),
                desc.p(),
                just(ShouldThrow::DontThrow),
            );
        }
        // JSProxy or WasmObject or other non-JSObject.
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_DefineOwnProperty
            )
        );
        // Even though we said DontThrow, there might be accessors that do throw.
        JSReceiver::define_own_property(
            i_isolate,
            self_,
            DirectHandle::from_direct_handle_name(key_obj),
            desc.p(),
            just(ShouldThrow::DontThrow),
        )
    }

    /// Implements Object.defineProperty(O, P, Attributes), see
    /// https://tc39.es/ecma262/#sec-object.defineproperty.
    ///
    /// The defineProperty function is used to add an own property or
    /// update the attributes of an existing own property of an object.
    ///
    /// Both data and accessor descriptors can be used.
    ///
    /// In general, create_data_property is faster, however, does not allow
    /// for specifying attributes or an accessor descriptor.
    ///
    /// The PropertyDescriptor can change when redefining a property.
    ///
    /// Returns true on success.
    pub unsafe fn define_property(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
        descriptor: Ptr<PropertyDescriptor>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_DefineOwnProperty
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_name(key.deref());
        JSReceiver::define_own_property(
            i_isolate,
            self_,
            DirectHandle::from_direct_handle_name(key_obj),
            descriptor.get_private().desc.p(),
            just(ShouldThrow::DontThrow),
        )
    }

    pub unsafe fn set_private(&self, context: Local<Context>, key: Local<Private>, value: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_SetPrivate
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_name(key.deref().cast());
        let value_obj = Utils::open_direct_handle_data(value.deref().cast());
        if is_js_object_heap_object(self_.deref().base) {
            let js_object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(self_);
            rt::local!(
                it = LookupIterator::construct_with_lookup_start_object(
                    i_isolate,
                    DirectHandle::from_direct_handle_js_object(js_object),
                    key_obj,
                    DirectHandle::from_direct_handle_js_object(js_object),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            if JSObject::define_own_property_ignore_attributes_object_direct_handle(
                it,
                value_obj,
                property_details::DONT_ENUM,
                AccessorInfoHandling::DONT_FORCE_FIELD,
                EnforceDefineSemantics::Set,
            )
            .is_null()
            {
                return Maybe::<bool>::new_bool();
            }
            return just(true);
        }
        if is_js_proxy_heap_object(self_.deref().base) {
            let mut desc = property_descriptor::PropertyDescriptor::new();
            desc.set_writable(true);
            desc.set_enumerable(false);
            desc.set_configurable(true);
            desc.set_value(cast::<JSAny, Object, _, _>(value_obj));
            return JSProxy::set_private_symbol(
                i_isolate,
                cast::<JSProxy, JSReceiver, _, _>(self_),
                cast::<Symbol, Name, _, _>(key_obj),
                desc.p(),
                just(ShouldThrow::DontThrow),
            );
        }
        // Wasm object, or other kind of special object not supported here.
        just(false)
    }

    pub unsafe fn get(&self, context: Local<Context>, key: Local<Value>) -> MaybeLocal<Value> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_Get));
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_data(key.deref().cast());
        api_scope.escape_maybe_value::<MaybeDirectHandle<Object>, Value, Handle<Object>>(Runtime::get_object_property(
            i_isolate,
            DirectHandle::from_direct_handle_js_receiver(self_),
            key_obj,
            DirectHandle::new(),
            Ptr::null(),
        ))
    }

    pub unsafe fn get_with_receiver(
        &self,
        context: Local<Context>,
        key: Local<Value>,
        receiver: MaybeLocal<Self>,
    ) -> MaybeLocal<Value> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_Get));
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_data(key.deref().cast());
        let mut receiver_obj = <DirectHandle<JSReceiver>>::new();
        if !receiver.is_empty() {
            receiver_obj = Utils::open_direct_handle_object(receiver.to_local_checked().deref());
        }
        api_scope.escape_maybe_value::<MaybeDirectHandle<Object>, Value, Handle<Object>>(Runtime::get_object_property(
            i_isolate,
            DirectHandle::from_direct_handle_js_receiver(self_),
            key_obj,
            DirectHandle::from_direct_handle_js_receiver(receiver_obj),
            Ptr::null(),
        ))
    }

    pub unsafe fn get_u32(&self, context: Local<Context>, index: u32) -> MaybeLocal<Value> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_Get));
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_object(self.p());
        api_scope.escape_maybe_value::<MaybeHandle<Object>, Value, Handle<Object>>(JSReceiver::get_element(
            i_isolate, self_, index,
        ))
    }

    /// Like Get(), but only succeeds if the property can be read without side
    /// effects, i.e. without running JavaScript or any embedder callback that may
    /// have side effects.
    ///
    /// Returns the value if reading the property is determined to have no side
    /// effects, or an empty handle without throwing otherwise.
    ///
    /// For example, this can succeed if the lookup ends at a data property or a
    /// native data property whose getter is declared as
    /// SideEffectType::HasNoSideEffect. It will return an empty handle if reading
    /// the property would require calling an accessor getter, an interceptor, or a
    /// Proxy trap, or if the lookup fails an access check.
    pub unsafe fn try_get_with_no_side_effects(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
    ) -> MaybeLocal<Value> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<InternalEscapableScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_TryGetWithNoSideEffects
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_name(key.deref());
        rt::local!(lookup_key = PropertyKey::construct_direct_handle(i_isolate, key_obj));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                i_isolate,
                DirectHandle::from_direct_handle_js_receiver(self_),
                *lookup_key,
                DirectHandle::from_direct_handle_js_receiver(self_),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        api_scope
            .escape_maybe_value::<MaybeHandle<Object>, Value, Handle<Object>>(JSReceiver::try_get_data_property(it))
    }

    pub unsafe fn get_private(&self, context: Local<Context>, key: Local<Private>) -> MaybeLocal<Value> {
        self.get(context, key.unsafe_as::<Value>())
    }

    /// Gets the property attributes of a property which can be None or
    /// any combination of ReadOnly, DontEnum and DontDelete. Returns
    /// None when the property doesn't exist.
    ///
    /// This method will be deprecated soon, since it doesn't provide a way
    /// to return "property does not exist" result. Use get_property_attributes with
    /// PropertyAttribute* instead.
    pub unsafe fn get_property_attributes(&self, context: Local<Context>, key: Local<Value>) -> Maybe<u32> {
        let mut attributes = v8_object::NONE;
        let result = self.get_property_attributes_with_out_attributes(context, key, attributes.p());
        if result.is_nothing() {
            return Maybe::<u32>::new_2();
        }
        // This will confusingly return None when the property doesn't exist.
        just_copy(attributes)
    }

    /// Gets the property attributes of a property which can be None or
    /// any combination of ReadOnly, DontEnum and DontDelete.
    ///
    /// Returns true and sets *out_attributes if the property exists, false if
    /// not or empty Maybe if an exception is thrown. In the latter two cases,
    /// the value of *out_attributes is not modified.
    pub unsafe fn get_property_attributes_with_out_attributes(
        &self,
        context: Local<Context>,
        key: Local<Value>,
        out_attributes: Ptr<PropertyAttribute>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_GetPropertyAttributes
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let mut key_obj = Utils::open_direct_handle_data(key.deref().cast());
        if !is_name(key_obj.deref_object()) {
            if !Object::to_string_object_direct_handle(i_isolate, key_obj).to_handle_string(key_obj.p()) {
                return Maybe::<bool>::new_bool();
            }
        }
        let key_name = cast::<Name, Object, _, DirectHandle<Name>>(key_obj);
        let result = JSReceiver::get_property_attributes_isolate(i_isolate, self_, key_name);
        if result.is_nothing() {
            return Maybe::<bool>::new_bool();
        }
        if result.from_just() == ABSENT {
            return just(false);
        }
        *out_attributes.m() = result.from_just();
        just(true)
    }

    /// Implements Object.getOwnPropertyDescriptor(O, P), see
    /// https://tc39.es/ecma262/#sec-object.getownpropertydescriptor.
    pub unsafe fn get_own_property_descriptor(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
    ) -> MaybeLocal<Value> {
        rt::object!(
            api_scope =
                PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_GetOwnPropertyDescriptor)
        );
        let i_isolate = api_scope.i_isolate();
        let obj = Utils::open_direct_handle_object(self.p());
        let key_name = Utils::open_direct_handle_name(key.deref());
        let mut desc = property_descriptor::PropertyDescriptor::new();
        let found = JSReceiver::get_own_property_descriptor_isolate(
            i_isolate,
            obj,
            DirectHandle::from_direct_handle_name(key_name),
            desc.p(),
        );
        if found.is_nothing() {
            return MaybeLocal::new();
        }
        if !found.from_just() {
            return MaybeLocal::from_local_2(undefined(i_isolate.cast()));
        }
        MaybeLocal::from_local_2(api_scope.escape::<Self>(Utils::to_local_js_object(desc.to_object(i_isolate))))
    }

    /// Get the prototype object (same as calling Object.getPrototypeOf(..)).
    /// This does not consult the security handler.
    pub unsafe fn get_prototype(&self) -> Local<Value> {
        let self_ = Utils::open_direct_handle_object(self.p());
        let i_isolate = Isolate::Current();
        rt::local!(
            iter =
                PrototypeIterator::construct(i_isolate, self_, WhereToStart::StartAtPrototype, WhereToEnd::END_AT_NULL)
        );
        if is_js_global_proxy_heap_object(self_.deref().base) {
            // Skip hidden prototype (i.e. JSGlobalObject).
            iter.advance();
        }
        // DCHECK(!i::is_js_global_object(*i::PrototypeIterator::get_current(iter)));
        Utils::to_local_object(DirectHandle::from_direct_handle_js_prototype(
            PrototypeIterator::get_current_with_iterator::<JSPrototype, Handle<JSPrototype>>(iter),
        ))
    }
}

pub unsafe fn set_prototype_impl(
    this__: Ptr<v8_object::Object>,
    context: Local<Context>,
    value: Local<Value>,
    from_javascript: bool,
) -> Maybe<bool> {
    let i_isolate = Isolate::Current();
    let self_ = Utils::open_direct_handle_object(this__);
    let value_obj = Utils::open_direct_handle_data(value.deref().cast());
    // TODO(333672197): turn this to DCHECK once it's no longer possible
    // to get JSGlobalObject via API.
    check_implies!(
        from_javascript,
        !is_js_global_object(value_obj.deref_object()),
        c"from_javascript implies !i::IsJSGlobalObject(*value_obj)"
    );
    if is_js_object_heap_object(self_.deref().base) {
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        // TODO(333672197): turn this to DCHECK once it's no longer possible
        // to get JSGlobalObject via API.
        check_implies!(
            from_javascript,
            !is_js_global_object_heap_object(self_.deref().base),
            c"from_javascript implies !i::IsJSGlobalObject(*self)"
        );
        let result = JSObject::set_prototype(
            i_isolate,
            cast::<JSObject, JSReceiver, _, _>(self_),
            value_obj,
            from_javascript,
            ShouldThrow::DontThrow,
        );
        // Convert just(false) to Nothing.
        if !result.from_just() {
            return Maybe::<bool>::new_bool();
        }
        return result;
    }
    if is_js_proxy_heap_object(self_.deref().base) {
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_SetPrototype
            )
        );
        // We do not allow exceptions thrown while setting the prototype
        // to propagate outside.
        rt::object!(try_catch = TryCatch::construct(i_isolate.cast()));
        if !is_js_receiver(value_obj.deref_object()) && !is_null_object(value_obj.deref_object()) {
            return Maybe::<bool>::new_bool();
        }
        let result = JSProxy::set_prototype(
            i_isolate,
            cast::<JSProxy, JSReceiver, _, _>(self_),
            cast::<JSPrototype, Object, _, _>(value_obj),
            from_javascript,
            ShouldThrow::ThrowOnError,
        );
        if result.is_nothing() {
            return Maybe::<bool>::new_bool();
        }
        // Convert just(false) to just(true).
        return just(true);
    }
    // Wasm object or other kind of special object not supported here.
    Maybe::<bool>::new_bool()
}

impl v8_object::Object {
    /// Set the prototype object (same as calling Object.setPrototypeOf(..)).
    /// This does not consult the security handler.
    pub unsafe fn set_prototype(&self, context: Local<Context>, value: Local<Value>) -> Maybe<bool> {
        set_prototype_impl(self.p(), context, value, FROM_JAVASCRIPT)
    }
}

pub const FROM_JAVASCRIPT: bool = true;

impl v8_object::Object {
    /// Finds an instance of the given function template in the prototype
    /// chain.
    pub unsafe fn find_instance_in_prototype_chain(&self, tmpl: Local<FunctionTemplate>) -> Local<Self> {
        let self_ = Utils::open_direct_handle_object(self.p());
        let i_isolate = Isolate::Current();
        let tmpl_info = Utils::open_direct_handle_function_template(tmpl.deref()).deref();
        {
            rt::local!(
                iter = PrototypeIterator::construct_tagged(
                    i_isolate,
                    self_.deref(),
                    WhereToStart::StartAtReceiver,
                    WhereToEnd::END_AT_NULL
                )
            );
            while !iter.is_at_end() {
                if is_js_object_heap_object(iter.get_current::<JSPrototype, TaggedUnion<JSPrototype>>().base)
                    && tmpl_info.is_template_for(iter.get_current::<JSObject, Tagged<JSObject>>())
                {
                    return Utils::to_local_js_object(direct_handle_tagged(
                        iter.get_current::<JSObject, Tagged<JSObject>>(),
                        i_isolate,
                    ));
                }
                iter.advance();
            }
        }
        Local::new()
    }

    /// Returns an array containing the names of the enumerable properties
    /// of this object, including properties from prototype objects.  The
    /// array returned by this method contains the same values as would
    /// be enumerated by a for-in statement over this object.
    pub unsafe fn get_property_names(&self, context: Local<Context>) -> MaybeLocal<Array> {
        self.get_property_names_with_mode(
            context,
            KeyCollectionMode::IncludePrototypes,
            ONLY_ENUMERABLE | SKIP_SYMBOLS,
            IndexFilter::IncludeIndices,
            KeyConversionMode::KeepNumbers,
        )
    }

    pub unsafe fn get_property_names_with_mode(
        &self,
        context: Local<Context>,
        mode: KeyCollectionMode,
        property_filter: PropertyFilter,
        index_filter: IndexFilter,
        key_conversion: KeyConversionMode,
    ) -> MaybeLocal<Array> {
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_GetPropertyNames)
        );
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_object(self.p());
        let accumulator =
            KeyAccumulator::new(i_isolate, keys::KeyCollectionMode::from_raw(mode as i32), property_filter);
        accumulator.set_skip_indices(matches!(index_filter, IndexFilter::SkipIndices));
        if accumulator.collect_keys(self_, self_).is_nothing() {
            return MaybeLocal::new();
        }
        let value = <DirectHandle<FixedArray>>::from_handle(
            accumulator.get_keys(GetKeysConversion::from_raw(key_conversion as i32)),
        );
        // DCHECK(self->map()->enum_length() == i::INVALID_ENUM_CACHE_SENTINEL || self->map()->enum_length() == 0 ||
        //     self->map()->instance_descriptors()->enum_cache()->keys() != *value);
        let result = i_isolate.factory().new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(value),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        );
        MaybeLocal::from_local(api_scope.escape::<Array>(Utils::to_local::<JSArray, _, Array>(result)))
    }

    /// This function has the same functionality as get_property_names but
    /// the returned array doesn't contain the names of properties from
    /// prototype objects.
    pub unsafe fn get_own_property_names(&self, context: Local<Context>) -> MaybeLocal<Array> {
        self.get_own_property_names_with_filter(context, ONLY_ENUMERABLE | SKIP_SYMBOLS, KeyConversionMode::KeepNumbers)
    }

    /// Returns an array containing the names of the filtered properties
    /// of this object, including properties from prototype objects.  The
    /// array returned by this method contains the same values as would
    /// be enumerated by a for-in statement over this object.
    pub unsafe fn get_own_property_names_with_filter(
        &self,
        context: Local<Context>,
        filter: PropertyFilter,
        key_conversion: KeyConversionMode,
    ) -> MaybeLocal<Array> {
        self.get_property_names_with_mode(
            context,
            KeyCollectionMode::OwnOnly,
            filter,
            IndexFilter::IncludeIndices,
            key_conversion,
        )
    }

    /// Call builtin Object.prototype.toString on this object.
    /// This is different from Value::ToString() that may call
    /// user-defined toString function. This one does not.
    pub unsafe fn object_proto_to_string(&self, context: Local<Context>) -> MaybeLocal<v8_primitive::String> {
        rt::object!(
            api_scope =
                PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_ObjectProtoToString)
        );
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_object(self.p());
        api_scope.escape_maybe_value::<MaybeHandle<String>, v8_primitive::String, Handle_2<String>>(cast::<
            String,
            Object,
            _,
            MaybeHandle<String>,
        >(
            Execution::call_builtin(
                i_isolate,
                DirectHandle::from_handle(i_isolate.object_to_string()),
                DirectHandle::from_direct_handle_js_receiver(self_),
                Vector::new(),
            ),
        ))
    }

    /// Returns the name of the function invoked as a constructor for this object.
    pub unsafe fn get_constructor_name(&self) -> Local<v8_primitive::String> {
        // TODO(v8:12547): Consider adding get_constructor_name(Local<Context>).
        let self_ = Utils::open_direct_handle_object(self.p());
        let i_isolate: Ptr<Isolate> = if HeapLayout::in_writable_shared_space(self_.deref().base) {
            Isolate::Current()
        } else {
            Isolate::Current()
        };
        let name = JSReceiver::get_constructor_name(i_isolate, self_);
        Utils::to_local_string(name)
    }

    /// Sets the integrity level of the object.
    pub unsafe fn set_integrity_level(&self, context: Local<Context>, level_: IntegrityLevel) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_SetIntegrityLevel
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let i_level: PropertyAttributes = if matches!(level_, IntegrityLevel::Frozen) { FROZEN } else { SEALED };
        JSReceiver::set_integrity_level(i_isolate, self_, i_level, ShouldThrow::ThrowOnError)
    }

    pub unsafe fn delete(&self, context: Local<Context>, key: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_data(key.deref().cast());
        if is_js_proxy_heap_object(self_.deref().base) {
            rt::object!(
                api_scope =
                    EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Object_Delete)
            );
            Runtime::delete_object_property(i_isolate, self_, key_obj, LanguageMode::Sloppy)
        } else {
            // If it's not a JSProxy, i::Runtime::delete_object_property should never run
            // a script.
            // DCHECK(i::is_js_object(*self) || i::is_wasm_object(*self));
            rt::object!(
                api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                    i_isolate,
                    context,
                    RuntimeCallCounterId::API_Object_Delete
                )
            );
            Runtime::delete_object_property(i_isolate, self_, key_obj, LanguageMode::Sloppy)
        }
    }

    pub unsafe fn delete_private(&self, context: Local<Context>, key: Local<Private>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        // In case of private symbols, i::Runtime::delete_object_property does not run
        // any author script.
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_Delete
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_data(key.deref().cast());
        Runtime::delete_object_property(i_isolate, self_, key_obj, LanguageMode::Sloppy)
    }

    /// Object::Has() calls the abstract operation has_property(O, P), see
    /// https://tc39.es/ecma262/#sec-hasproperty. Has() returns
    /// true, if the object has the property, either own or on the prototype chain.
    /// Interceptors, i.e., PropertyQueryCallbacks, are called if present.
    ///
    /// Has() has the same side effects as JavaScript's `variable in object`.
    /// For example, calling Has() on a revoked proxy will throw an exception.
    ///
    /// \note Has() converts the key to a name, which possibly calls back into
    /// JavaScript.
    ///
    /// See also v8::Object::has_own_property() and
    /// v8::Object::has_real_named_property().
    pub unsafe fn has(&self, context: Local<Context>, key: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Object_Has)
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_data(key.deref().cast());
        // Check if the given key is an array index.
        let mut index: u32 = 0;
        if Object::to_array_index(key_obj.deref_object(), index.p()) {
            return JSReceiver::has_element(i_isolate, self_, index);
        }
        // Convert the key to a name - possibly by calling back into JavaScript.
        let mut name = <DirectHandle<Name>>::new();
        if Object::to_name_direct_handle(i_isolate, key_obj).to_handle(name.p()) {
            return JSReceiver::has_property_isolate(i_isolate, self_, name);
        }
        Maybe::<bool>::new_bool()
    }

    /// Functionality for private properties.
    /// This is an experimental feature, use at your own risk.
    /// Note: Private properties are not inherited. Do not rely on this, since it
    /// may change.
    pub unsafe fn has_private(&self, context: Local<Context>, key: Local<Private>) -> Maybe<bool> {
        self.has_own_property(context, key.unsafe_as::<v8_primitive::Name>())
    }

    pub unsafe fn delete_u32(&self, context: Local<Context>, index: u32) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Object_Delete)
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        JSReceiver::delete_element(i_isolate, self_, index, LanguageMode::Sloppy)
    }

    pub unsafe fn has_u32(&self, context: Local<Context>, index: u32) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Object_Has)
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        JSReceiver::has_element(i_isolate, self_, index)
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn object_set_accessor(
    context: Local<Context>,
    self_: Ptr<v8_object::Object>,
    name: Local<v8_primitive::Name>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
    data: Local<Data>,
    attributes: PropertyAttribute,
    replace_on_access: bool,
    getter_side_effect_type: SideEffectType,
    setter_side_effect_type: SideEffectType,
) -> Maybe<bool> {
    let i_isolate = Isolate::Current();
    rt::object!(
        api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
            i_isolate,
            context,
            RuntimeCallCounterId::API_Object_SetAccessor
        )
    );
    if !is_js_object_heap_object(Utils::open_direct_handle_object(self_).deref().base) {
        return just(false);
    }
    let obj = cast::<JSObject, JSReceiver, _, Handle_2<JSObject>>(Utils::open_handle_object(self_));
    let info = make_accessor_info(i_isolate, name, getter, setter, data, replace_on_access);
    info.set_getter_side_effect_type(getter_side_effect_type);
    info.set_setter_side_effect_type(setter_side_effect_type);
    if info.is_null() {
        return Maybe::<bool>::new_bool();
    }
    let fast = obj.has_fast_properties();
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    let accessor_name = <DirectHandle<Name>>::with_object(info.name(), i_isolate);
    let attrs = attributes;
    if !JSObject::set_accessor(DirectHandle::from_handle(obj), accessor_name, info, attrs)
        .to_handle_direct_handle_ptr(result.p())
    {
        return Maybe::<bool>::new_bool();
    }
    if is_undefined_object(result.deref_object()) {
        return just(false);
    }
    if fast {
        JSObject::migrate_slow_to_fast(DirectHandle::from_handle(obj), 0, c"APISetAccessor".p());
    }
    just(true)
}

impl v8_object::Object {
    /// Sets an accessor property like Template::set_accessor_property, but
    /// this method sets on this object directly.
    pub unsafe fn set_accessor_property(
        &self,
        name: Local<v8_primitive::Name>,
        getter: Local<Function>,
        setter: Local<Function>,
        attributes: PropertyAttribute,
    ) {
        let self_ = Utils::open_direct_handle_object(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        if !is_js_object_heap_object(self_.deref().base) {
            return;
        }
        let getter_i = Utils::open_direct_handle_function(getter.deref());
        let mut setter_i = DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_js_receiver(
            Utils::open_direct_handle_function(setter.deref()),
        );
        if setter_i.is_null() {
            setter_i = DirectHandle::<JSAny, Handle<JSAny>>::from_handle_null(i_isolate.factory().null_value());
        }
        let mut desc = property_descriptor::PropertyDescriptor::new();
        desc.set_enumerable((attributes & DONT_ENUM) as i32 == 0);
        desc.set_configurable((attributes & DONT_DELETE) as i32 == 0);
        desc.set_get(DirectHandle::from_direct_handle_js_receiver(getter_i));
        desc.set_set(DirectHandle::from_direct_handle_js_any(setter_i));
        let name_i = Utils::open_direct_handle_name(name.deref());
        // define_own_property might still throw if the receiver is a JSProxy and it
        // might fail if the receiver is non-extensible or already has this property
        // as non-configurable.
        JSReceiver::define_own_property(
            i_isolate,
            self_,
            DirectHandle::from_direct_handle_name(name_i),
            desc.p(),
            just(ShouldThrow::DontThrow),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets a native data property like Template::set_native_data_property, but
    /// this method sets on this object directly.
    pub unsafe fn set_native_data_property(
        &self,
        context: Local<Context>,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
        setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
        data: Local<Data>,
        attributes: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) -> Maybe<bool> {
        object_set_accessor(
            context,
            self.p(),
            name,
            getter,
            setter,
            data,
            attributes,
            false,
            getter_side_effect_type,
            setter_side_effect_type,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Attempts to create a property with the given name which behaves like a data
    /// property, except that the provided getter is invoked (and provided with the
    /// data value) to supply its value the first time it is read. After the
    /// property is accessed once, it is replaced with an ordinary data property.
    ///
    /// Analogous to Template::set_lazy_data_property.
    pub unsafe fn set_lazy_data_property(
        &self,
        context: Local<Context>,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
        data: Local<Data>,
        attributes: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) -> Maybe<bool> {
        object_set_accessor(
            context,
            self.p(),
            name,
            getter,
            None,
            data,
            attributes,
            true,
            getter_side_effect_type,
            setter_side_effect_type,
        )
    }

    /// has_own_property() is like JavaScript's
    /// Object.prototype.hasOwnProperty().
    ///
    /// See also v8::Object::Has() and v8::Object::has_real_named_property().
    pub unsafe fn has_own_property(&self, context: Local<Context>, key: Local<v8_primitive::Name>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_HasOwnProperty
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_val = Utils::open_direct_handle_name(key.deref());
        JSReceiver::has_own_property_name(i_isolate, self_, key_val)
    }

    pub unsafe fn has_own_property_u32(&self, context: Local<Context>, index: u32) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_HasOwnProperty
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        JSReceiver::has_own_property(i_isolate, self_, index as usize)
    }

    /// Use has_real_named_property() if you want to check if an object has an own
    /// property without causing side effects, i.e., without calling interceptors.
    ///
    /// This function is similar to v8::Object::has_own_property(), but it does not
    /// call interceptors.
    ///
    /// \note Consider using non-masking interceptors, i.e., the interceptors are
    /// not called if the receiver has the real named property. See
    /// `v8::PropertyHandlerFlags::NON_MASKING`.
    ///
    /// See also v8::Object::Has().
    pub unsafe fn has_real_named_property(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_HasRealNamedProperty
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        if !is_js_object_heap_object(self_.deref().base) {
            return just(false);
        }
        let key_val = Utils::open_direct_handle_name(key.deref());
        JSObject::has_real_named_property(i_isolate, cast::<JSObject, JSReceiver, _, _>(self_), key_val)
    }

    pub unsafe fn has_real_indexed_property(&self, context: Local<Context>, index: u32) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_HasRealIndexedProperty
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        if !is_js_object_heap_object(self_.deref().base) {
            return just(false);
        }
        JSObject::has_real_element_property(i_isolate, cast::<JSObject, JSReceiver, _, _>(self_), index)
    }

    pub unsafe fn has_real_named_callback_property(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_HasRealNamedCallbackProperty
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        if !is_js_object_heap_object(self_.deref().base) {
            return just(false);
        }
        let key_val = Utils::open_direct_handle_name(key.deref());
        JSObject::has_real_named_callback_property(i_isolate, cast::<JSObject, JSReceiver, _, _>(self_), key_val)
    }

    /// Tests for a named lookup interceptor.
    pub unsafe fn has_named_lookup_interceptor(&self) -> bool {
        let self_ = Utils::open_direct_handle_object(self.p()).deref();
        if !is_js_object_heap_object(self_.base) {
            return false;
        }
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(self_).has_named_interceptor()
    }

    /// Tests for an index lookup interceptor.
    pub unsafe fn has_indexed_lookup_interceptor(&self) -> bool {
        let self_ = Utils::open_direct_handle_object(self.p()).deref();
        if !is_js_object_heap_object(self_.base) {
            return false;
        }
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(self_).has_indexed_interceptor()
    }

    /// If result.is_empty() no real property was located in the prototype chain.
    /// This means interceptors in the prototype chain are not called.
    pub unsafe fn get_real_named_property_in_prototype_chain(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
    ) -> MaybeLocal<Value> {
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(
                context,
                RuntimeCallCounterId::API_Object_GetRealNamedPropertyInPrototypeChain
            )
        );
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_object(self.p());
        if !is_js_object_heap_object(self_.deref().base) && !is_wasm_object_heap_object(self_.deref().base) {
            return MaybeLocal::new();
        }
        let key_obj = Utils::open_direct_handle_name(key.deref());
        rt::local!(
            iter =
                PrototypeIterator::construct(i_isolate, self_, WhereToStart::StartAtPrototype, WhereToEnd::END_AT_NULL)
        );
        if iter.is_at_end() {
            return MaybeLocal::new();
        }
        let proto = PrototypeIterator::get_current_with_iterator::<JSReceiver, Handle_2<JSReceiver>>(iter);
        rt::local!(lookup_key = PropertyKey::construct_direct_handle(i_isolate, key_obj));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                i_isolate,
                DirectHandle::from_direct_handle_js_receiver(self_),
                *lookup_key,
                DirectHandle::from_direct_handle_js_receiver(proto),
                LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
            )
        );
        let result = Utils::to_maybe_local::<_, Value, Handle<Object>>(Object::get_property(it, false));
        if !it.is_found() {
            return MaybeLocal::new();
        }
        api_scope.escape_maybe::<Value>(result)
    }

    /// Gets the property attributes of a real property in the prototype chain,
    /// which can be None or any combination of ReadOnly, DontEnum and DontDelete.
    /// Interceptors in the prototype chain are not called.
    pub unsafe fn get_real_named_property_attributes_in_prototype_chain(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
    ) -> Maybe<u32> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_GetRealNamedPropertyAttributesInPrototypeChain
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        if !is_js_object_heap_object(self_.deref().base) && !is_wasm_object_heap_object(self_.deref().base) {
            return Maybe::<u32>::new_2();
        }
        let key_obj = Utils::open_direct_handle_name(key.deref());
        rt::local!(
            iter =
                PrototypeIterator::construct(i_isolate, self_, WhereToStart::StartAtPrototype, WhereToEnd::END_AT_NULL)
        );
        if iter.is_at_end() {
            return Maybe::<u32>::new_2();
        }
        let proto = PrototypeIterator::get_current_with_iterator::<JSReceiver, Handle_2<JSReceiver>>(iter);
        rt::local!(lookup_key = PropertyKey::construct_direct_handle(i_isolate, key_obj));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                i_isolate,
                DirectHandle::from_direct_handle_js_receiver(self_),
                *lookup_key,
                DirectHandle::from_direct_handle_js_receiver(proto),
                LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
            )
        );
        let result = JSReceiver::get_property_attributes(it);
        if result.is_nothing() {
            return Maybe::<u32>::new_2();
        }
        if !it.is_found() {
            return Maybe::<u32>::new_2();
        }
        if result.from_just() == ABSENT {
            return just(v8_object::NONE);
        }
        just(result.from_just())
    }

    /// If result.is_empty() no real property was located on the object or
    /// in the prototype chain.
    /// This means interceptors in the prototype chain are not called.
    pub unsafe fn get_real_named_property(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
    ) -> MaybeLocal<Value> {
        rt::object!(
            api_scope =
                PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Object_GetRealNamedProperty)
        );
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_name(key.deref());
        rt::local!(lookup_key = PropertyKey::construct_direct_handle(i_isolate, key_obj));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                i_isolate,
                DirectHandle::from_direct_handle_js_receiver(self_),
                *lookup_key,
                DirectHandle::from_direct_handle_js_receiver(self_),
                LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
            )
        );
        let result = Utils::to_maybe_local::<_, Value, Handle<Object>>(Object::get_property(it, false));
        if !it.is_found() {
            return MaybeLocal::new();
        }
        api_scope.escape_maybe::<Value>(result)
    }

    /// Gets the property attributes of a real property which can be
    /// None or any combination of ReadOnly, DontEnum and DontDelete.
    /// Interceptors in the prototype chain are not called.
    pub unsafe fn get_real_named_property_attributes(
        &self,
        context: Local<Context>,
        key: Local<v8_primitive::Name>,
    ) -> Maybe<u32> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_GetRealNamedPropertyAttributes
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p());
        let key_obj = Utils::open_direct_handle_name(key.deref());
        rt::local!(lookup_key = PropertyKey::construct_direct_handle(i_isolate, key_obj));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                i_isolate,
                DirectHandle::from_direct_handle_js_receiver(self_),
                *lookup_key,
                DirectHandle::from_direct_handle_js_receiver(self_),
                LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
            )
        );
        let result = JSReceiver::get_property_attributes(it);
        if result.is_nothing() {
            return Maybe::<u32>::new_2();
        }
        if !it.is_found() {
            return Maybe::<u32>::new_2();
        }
        if result.from_just() == ABSENT {
            return just(NONE);
        }
        just(result.from_just())
    }

    /// Clone this object with a fast but shallow copy. Values will point to the
    /// same values as the original object.
    ///
    /// Prefer using version with Isolate parameter.
    pub unsafe fn clone_with_isolate(&self, isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let self_ = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(self.p()));
        let i_isolate = isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let result = <DirectHandle<JSObject>>::from_handle(i_isolate.factory().copy_js_object(self_));
        Utils::to_local_js_object(result)
    }

    pub unsafe fn clone(&self) -> Local<Self> { self.clone_with_isolate(Isolate::Current().cast()) }
}

#[inline(always)]
pub unsafe fn get_creation_context_impl(
    object: DirectHandle<JSReceiver>,
    i_isolate: Ptr<Isolate>,
) -> MaybeLocal<Context> {
    let mut context = <DirectHandle<NativeContext>>::new();
    if object.get_creation_context_with_isolate(i_isolate).to_handle(context.p()) {
        return MaybeLocal::from_local(Utils::to_local_native_context(context));
    }
    MaybeLocal::new()
}

impl v8_object::Object {
    /// Returns the context in which the object was created.
    ///
    /// Prefer using version with Isolate parameter.
    pub unsafe fn get_creation_context_with_isolate(&self, isolate: Ptr<v8_isolate::Isolate>) -> MaybeLocal<Context> {
        let self_ = Utils::open_direct_handle_object(self.p());
        let i_isolate = isolate.cast::<Isolate>();
        get_creation_context_impl(self_, i_isolate)
    }

    pub unsafe fn get_creation_context(&self) -> MaybeLocal<Context> {
        let self_ = Utils::open_direct_handle_object(self.p());
        get_creation_context_impl(self_, Isolate::Current())
    }
}

#[inline(always)]
pub unsafe fn get_creation_context_checked_impl(
    object: DirectHandle<JSReceiver>,
    i_isolate: Ptr<Isolate>,
) -> Local<Context> {
    let mut context = <DirectHandle<NativeContext>>::new();
    Utils::api_check(
        object.get_creation_context_with_isolate(i_isolate).to_handle(context.p()),
        c"v8::Object::GetCreationContextChecked".p(),
        c"No creation context available".p(),
    );
    Utils::to_local_native_context(context)
}

impl v8_object::Object {
    /// Shortcut for get_creation_context(...).to_local_checked().
    ///
    /// Prefer using version with Isolate parameter.
    pub unsafe fn get_creation_context_checked_with_isolate(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
    ) -> Local<Context> {
        let self_ = Utils::open_direct_handle_object(self.p());
        let i_isolate = isolate.cast::<Isolate>();
        get_creation_context_checked_impl(self_, i_isolate)
    }

    pub unsafe fn get_creation_context_checked(&self) -> Local<Context> {
        let self_ = Utils::open_direct_handle_object(self.p());
        get_creation_context_checked_impl(self_, Isolate::Current())
    }
}

#[inline(always)]
pub unsafe fn get_aligned_pointer_from_embedder_data_in_creation_context_impl_cpp_heap_pointer_tag(
    object: DirectHandle<JSReceiver>,
    i_isolate: Ptr<Isolate>,
    index: i32,
    tag: CppHeapPointerTag,
) -> Ptr<rt::c_void> {
    let location = c"v8::Object::GetAlignedPointerFromEmbedderDataInCreationContext()".p();
    let maybe_context = object.get_creation_context();
    let native_context: Tagged<NativeContext> = if maybe_context.base.base.base.base.base.has_value() {
        *maybe_context.value_mut()
    } else {
        // This happens when we're accessing a global property but passed its (now
        // detached) global proxy as holder. If the global proxy is detached because
        // of navigation, it won't have a context-specific metamap anymore (it gets
        // cleared on Detach to avoid leaks). Since we're doing a global proxy
        // access though, the Isolate's current native context must be the native
        // context we care about.
        let context = i_isolate.context();
        check_eq_5!(context.global_proxy(), object.deref(), c"context->global_proxy() == *object");
        context.native_context()
    };
    // The code below mostly mimics Context::get_aligned_pointer_from_embedder_data()
    // but it doesn't try to expand the EmbedderDataArray instance.
    // This macro requires a real Isolate while |i_isolate_for_sandbox| might be
    // nullptr if the V8 sandbox is not enabled.
    // TODO(ishell): remove cast once embedder_data slot has a proper type.
    let data = cast::<EmbedderDataArray, HeapObject, _, Tagged<EmbedderDataArray>>(native_context.embedder_data());
    if (index as u32) < data.length() as u32 {
        let mut result = Ptr::<rt::c_void>::null();
        Utils::api_check(
            EmbedderDataSlot::new(data, index).to_aligned_pointer(
                IsolateForPointerCompression::new(i_isolate),
                result.p(),
                CppHeapPointerTagRange::new(tag),
            ),
            location,
            c"Pointer is not aligned".p(),
        );
        return result;
    }
    // Bad index, report an API error.
    Utils::api_check(index >= 0, location, c"Negative index".p());
    Utils::api_check(index < EMBEDDER_DATA_ARRAY_MAX_LENGTH, location, c"Index too large".p());
    Ptr::null()
}

#[inline(always)]
pub unsafe fn get_aligned_pointer_from_embedder_data_in_creation_context_impl_external_pointer_tag(
    object: DirectHandle<JSReceiver>,
    i_isolate: Ptr<Isolate>,
    index: i32,
    tag: ExternalPointerTag,
) -> Ptr<rt::c_void> {
    let location = c"v8::Object::GetAlignedPointerFromEmbedderDataInCreationContext()".p();
    let maybe_context = object.get_creation_context();
    let native_context: Tagged<NativeContext> = if maybe_context.base.base.base.base.base.has_value() {
        *maybe_context.value_mut()
    } else {
        // This happens when we're accessing a global property but passed its (now
        // detached) global proxy as holder. If the global proxy is detached because
        // of navigation, it won't have a context-specific metamap anymore (it gets
        // cleared on Detach to avoid leaks). Since we're doing a global proxy
        // access though, the Isolate's current native context must be the native
        // context we care about.
        let context = i_isolate.context();
        check_eq_5!(context.global_proxy(), object.deref(), c"context->global_proxy() == *object");
        context.native_context()
    };
    // The code below mostly mimics Context::get_aligned_pointer_from_embedder_data()
    // but it doesn't try to expand the EmbedderDataArray instance.
    // This macro requires a real Isolate while |i_isolate_for_sandbox| might be
    // nullptr if the V8 sandbox is not enabled.
    // TODO(ishell): remove cast once embedder_data slot has a proper type.
    let data = cast::<EmbedderDataArray, HeapObject, _, Tagged<EmbedderDataArray>>(native_context.embedder_data());
    if (index as u32) < data.length() as u32 {
        let mut result = Ptr::<rt::c_void>::null();
        Utils::api_check(
            EmbedderDataSlot::new(data, index).to_aligned_pointer_external_pointer_tag_range(
                IsolateForPointerCompression::new(i_isolate),
                result.p(),
                CppHeapPointerTagRange::new(tag),
            ),
            location,
            c"Pointer is not aligned".p(),
        );
        return result;
    }
    // Bad index, report an API error.
    Utils::api_check(index >= 0, location, c"Negative index".p());
    Utils::api_check(index < EMBEDDER_DATA_ARRAY_MAX_LENGTH, location, c"Index too large".p());
    Ptr::null()
}

impl v8_object::Object {
    /// Gets the context in which the object was created (see get_creation_context())
    /// and if it's available reads respective embedder field value.
    /// If the context can't be obtained nullptr is returned.
    /// Basically it's a shortcut for
    ///  obj->get_creation_context().get_aligned_pointer_from_embedder_data(index)
    /// which doesn't create a handle for Context object on the way and doesn't
    /// try to expand the embedder data attached to the context.
    /// In case the Local<Context> is already available because of other reasons,
    /// it's fine to keep using Context::get_aligned_pointer_from_embedder_data().
    ///
    /// Prefer using version with Isolate parameter if you have an Isolate,
    /// otherwise use the other one.
    ///
    /// The type tag has to match the type tag used for storing the value in the
    /// embedder field.
    /// If type tags are not used in the embedder, the default value
    /// `EMBEDDER_DATA_TYPE_TAG_DEFAULT` can be used.
    pub unsafe fn get_aligned_pointer_from_embedder_data_in_creation_context_isolate(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        index: i32,
        tag: u16,
    ) -> Ptr<rt::c_void> {
        let self_ = Utils::open_direct_handle_object(self.p());
        let i_isolate = isolate.cast::<Isolate>();
        get_aligned_pointer_from_embedder_data_in_creation_context_impl_external_pointer_tag(
            self_,
            i_isolate,
            index,
            to_external_pointer_tag(tag),
        )
    }

    pub unsafe fn get_aligned_pointer_from_embedder_data_in_creation_context(
        &self,
        index: i32,
        tag: u16,
    ) -> Ptr<rt::c_void> {
        let self_ = Utils::open_direct_handle_object(self.p());
        get_aligned_pointer_from_embedder_data_in_creation_context_impl_external_pointer_tag(
            self_,
            Isolate::Current(),
            index,
            to_external_pointer_tag(tag),
        )
    }

    pub unsafe fn get_aligned_pointer_from_embedder_data_in_creation_context_isolate_cpp_heap_pointer_tag(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> Ptr<rt::c_void> {
        let self_ = Utils::open_direct_handle_object(self.p());
        let i_isolate = isolate.cast::<Isolate>();
        get_aligned_pointer_from_embedder_data_in_creation_context_impl_cpp_heap_pointer_tag(
            self_, i_isolate, index, tag,
        )
    }

    /// Returns the identity hash for this object. The current implementation
    /// uses a hidden property on the object to store the identity hash.
    ///
    /// The return value will never be 0. Also, it is not guaranteed to be
    /// unique.
    pub unsafe fn get_identity_hash(&self) -> i32 {
        let self_ = Utils::open_direct_handle_object(self.p());
        let i_isolate = Isolate::Current();
        self_.get_or_create_identity_hash(i_isolate).value()
    }

    /// Checks whether a callback is set by the
    /// ObjectTemplate::set_call_as_function_handler method.
    /// When an Object is callable this method returns true.
    pub unsafe fn is_callable(&self) -> bool {
        is_callable_heap_object(Utils::open_direct_handle_object(self.p()).deref().base)
    }

    /// True if this object is a constructor.
    pub unsafe fn is_constructor(&self) -> bool {
        is_constructor_heap_object(Utils::open_direct_handle_object(self.p()).deref().base)
    }

    /// Returns true if this object can be generally used to wrap object objects.
    /// This means that the object either follows the convention of using embedder
    /// fields to denote type/instance pointers or is using the Wrap()/Unwrap()
    /// APIs for the same purpose. Returns false otherwise.
    ///
    /// Note that there may be other objects that use embedder fields but are not
    /// used as API wrapper objects. E.g., v8::Promise may in certain configuration
    /// use embedder fields but promises are not generally supported as API
    /// wrappers. The method will return false in those cases.
    pub unsafe fn is_api_wrapper(&self) -> bool {
        let self_ = Utils::open_direct_handle_object(self.p());
        // This checks whether an object of a given instance type can serve as API
        // object. It does not check whether the JS object is wrapped via embedder
        // fields or Wrap()/Unwrap() API.
        is_js_api_wrapper_object(self_.deref().base)
    }

    /// True if this object was created from an object template which was marked
    /// as undetectable. See v8::ObjectTemplate::mark_as_undetectable for more
    /// information.
    pub unsafe fn is_undetectable(&self) -> bool {
        let self_ = Utils::open_direct_handle_object(self.p());
        is_undetectable_heap_object(self_.deref().base)
    }
}

pub unsafe fn prepare_arguments(argc: i32, argv: Ptr<Local<Value>>) -> Vector<DirectHandle<Object, Handle<Object>>> {
    Vector::with_data(argv.cast(), argc as usize)
}

impl v8_object::Object {
    /// Call an Object as a function if a callback is set by the
    /// ObjectTemplate::set_call_as_function_handler method.
    pub unsafe fn call_as_function(
        &self,
        context: Local<Context>,
        recv: Local<Value>,
        argc: i32,
        argv: Ptr<Local<Value>>,
    ) -> MaybeLocal<Value> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<InternalEscapableScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_CallAsFunction
            )
        );
        rt::object!(timer_scope = TimerEventScope::<TimerEventExecute>::construct(i_isolate));
        rt::object!(execute_timer = NestedTimedHistogramScope::construct(i_isolate.counters().execute(), i_isolate));
        let self_ = Utils::open_direct_handle_object(self.p());
        let recv_obj = Utils::open_direct_handle_data(recv.deref().cast());
        let args = prepare_arguments(argc, argv);
        api_scope.escape_maybe::<Value>(Utils::to_maybe_local::<_, Value, Handle<Object>>(Execution::call(
            i_isolate,
            DirectHandle::from_direct_handle_js_receiver(self_),
            recv_obj,
            args.to_vector(),
        )))
    }

    /// Call an Object as a constructor if a callback is set by the
    /// ObjectTemplate::set_call_as_function_handler method.
    /// Note: This method behaves like the Function::new_instance method.
    pub unsafe fn call_as_constructor(
        &self,
        context: Local<Context>,
        argc: i32,
        argv: Ptr<Local<Value>>,
    ) -> MaybeLocal<Value> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<InternalEscapableScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Object_CallAsConstructor
            )
        );
        rt::object!(timer_scope = TimerEventScope::<TimerEventExecute>::construct(i_isolate));
        rt::object!(execute_timer = NestedTimedHistogramScope::construct(i_isolate.counters().execute(), i_isolate));
        let self_ = Utils::open_direct_handle_object(self.p());
        let args = prepare_arguments(argc, argv);
        MaybeLocal::from_maybe_local(api_scope.escape_maybe::<Self>(Utils::to_maybe_local_maybe_direct_handle::<
            _,
            Self,
            Handle_2<JSReceiver>,
        >(Execution::make_object(
            i_isolate,
            DirectHandle::from_direct_handle_js_receiver(self_),
            DirectHandle::from_direct_handle_js_receiver(self_),
            args.to_vector(),
            SideEffectType::HasSideEffect,
        ))))
    }
}

impl Function {
    #[cfg(not(feature = "libv8.so"))]
    /// Create a function in the current execution context
    /// for a given FunctionCallback.
    pub unsafe fn make(
        context: Local<Context>,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
        length: i32,
        behavior: ConstructorBehavior,
        side_effect_type: SideEffectType,
    ) -> MaybeLocal<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let templ = function_template_new(
            i_isolate,
            callback,
            data,
            Local::new(),
            length,
            behavior,
            true,
            Local::new(),
            side_effect_type,
            Ptr::to(&mut span::<CFunction>::new()),
        );
        Utils::to_local_function_template_info(templ).get_function(context)
    }

    pub unsafe fn new_instance_with_argc(
        &self,
        context: Local<Context>,
        argc: i32,
        argv: Ptr<Local<Value>>,
    ) -> MaybeLocal<v8_object::Object> {
        self.new_instance_with_side_effect_type(context, argc, argv, SideEffectType::HasSideEffect)
    }

    /// When side effect checks are enabled, passing HasNoSideEffect allows the
    /// constructor to be invoked without throwing. Calls made within the
    /// constructor are still checked.
    ///
    /// Passing HasNoSideEffect also allows an API constructor to be instantiated
    /// inside a DisallowJavascriptExecutionScope, provided the constructor
    /// callback itself does not execute JavaScript.
    pub unsafe fn new_instance_with_side_effect_type(
        &self,
        context: Local<Context>,
        argc: i32,
        argv: Ptr<Local<Value>>,
        side_effect_type: SideEffectType,
    ) -> MaybeLocal<v8_object::Object> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<InternalEscapableScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Function_NewInstance
            )
        );
        rt::object!(timer_scope = TimerEventScope::<TimerEventExecute>::construct(i_isolate));
        rt::object!(execute_timer = NestedTimedHistogramScope::construct(i_isolate.counters().execute(), i_isolate));
        let self_ = Utils::open_direct_handle_function(self.p());
        if matches!(side_effect_type, SideEffectType::HasNoSideEffect) {
            check!(
                is_js_function_heap_object(self_.deref().base)
                    && cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_.deref()).shared().is_api_function(),
                c"IsJSFunction(*self) && i::Cast<i::JSFunction>(*self)->shared()->IsApiFunction()"
            );
            if i_isolate.should_check_side_effects() {
                let func_data =
                    cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_.deref()).shared().api_func_data();
                if func_data.has_callback(i_isolate) {
                    if func_data.has_side_effects() {
                        i_isolate.debug().ignore_side_effects_on_next_call_to(handle(func_data, i_isolate));
                    }
                }
            }
        }
        let args = prepare_arguments(argc, argv);
        api_scope.escape_maybe::<v8_object::Object>(Utils::to_maybe_local_maybe_direct_handle::<
            _,
            v8_object::Object,
            Handle_2<JSReceiver>,
        >(Execution::make_object(
            i_isolate,
            DirectHandle::from_direct_handle_js_receiver(self_),
            DirectHandle::from_direct_handle_js_receiver(self_),
            args.to_vector(),
            side_effect_type,
        )))
    }

    pub unsafe fn call_isolate(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        context: Local<Context>,
        recv: Local<Value>,
        argc: i32,
        argv: Ptr<Local<Value>>,
    ) -> MaybeLocal<Value> {
        let i_isolate = isolate.cast::<Isolate>();
        rt::object!(
            api_scope = EnterV8Scope::<InternalEscapableScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Function_Call
            )
        );
        rt::object!(timer_scope = TimerEventScope::<TimerEventExecute>::construct(i_isolate));
        rt::object!(execute_timer = NestedTimedHistogramScope::construct(i_isolate.counters().execute(), i_isolate));
        let self_ = Utils::open_direct_handle_function(self.p());
        Utils::api_check(!self_.is_null(), c"v8::Function::Call".p(), c"Function to be called is a null pointer".p());
        let recv_obj = Utils::open_direct_handle_data(recv.deref().cast());
        let args = prepare_arguments(argc, argv);
        api_scope.escape_maybe::<Value>(Utils::to_maybe_local::<_, Value, Handle<Object>>(Execution::call(
            i_isolate,
            DirectHandle::from_direct_handle_js_receiver(self_),
            recv_obj,
            args.to_vector(),
        )))
    }

    pub unsafe fn call(
        &self,
        context: Local<Context>,
        recv: Local<Value>,
        argc: i32,
        argv: Ptr<Local<Value>>,
    ) -> MaybeLocal<Value> {
        self.call_isolate(v8_isolate::Isolate::get_current(), context, recv, argc, argv)
    }

    pub unsafe fn set_name(&self, name: Local<v8_primitive::String>) {
        let self_ = Utils::open_direct_handle_function(self.p());
        if !is_js_function_heap_object(self_.deref().base) {
            return;
        }
        let func = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(self_);
        func.shared().set_name(Utils::open_direct_handle_string(name.deref()).deref());
    }

    pub unsafe fn get_name(&self) -> Local<Value> {
        let self_ = Utils::open_direct_handle_function(self.p());
        let i_isolate = Isolate::Current();
        if is_js_bound_function_heap_object(self_.deref().base) {
            let func = cast::<JSBoundFunction, JSReceiver, _, DirectHandle<JSBoundFunction>>(self_);
            let mut name = DirectHandle::<Object, Handle<Object>>::new();
            if !JSBoundFunction::get_name(i_isolate, func).to_direct_handle_string(name.p()) {
                rt::dcheck!(i_isolate.has_exception());
                return Local::<Value>::new();
            }
            return Utils::to_local_object(name);
        }
        if is_js_function_heap_object(self_.deref().base) {
            let func = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(self_);
            return Local::from_local(Utils::to_local_string(direct_handle_tagged(func.shared().name(), i_isolate)));
        }
        Local::from_local_primitive(to_api_handle(DirectHandle::from_handle_undefined(
            i_isolate.factory().undefined_value(),
        )))
    }

    /// Name inferred from variable or property assignment of this function.
    /// Used to facilitate debugging and profiling of JavaScript code written
    /// in an OO style, where many functions are anonymous but are assigned
    /// to object properties.
    pub unsafe fn get_inferred_name(&self) -> Local<Value> {
        let self_ = Utils::open_direct_handle_function(self.p());
        let isolate = Isolate::Current();
        if !is_js_function_heap_object(self_.deref().base) {
            return Local::from_local_primitive(to_api_handle(DirectHandle::from_handle_undefined(
                isolate.factory().undefined_value(),
            )));
        }
        let func = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(self_);
        Local::from_local(Utils::to_local_string(direct_handle_tagged(func.shared().inferred_name(), isolate)))
    }

    /// displayName if it is set, otherwise name if it is configured, otherwise
    /// function name, otherwise inferred name.
    pub unsafe fn get_debug_name(&self) -> Local<Value> {
        let self_ = Utils::open_direct_handle_function(self.p());
        let i_isolate = Isolate::Current();
        if !is_js_function_heap_object(self_.deref().base) {
            return Local::from_local_primitive(to_api_handle(DirectHandle::from_handle_undefined(
                i_isolate.factory().undefined_value(),
            )));
        }
        let func = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(self_);
        let name = JSFunction::get_debug_name(i_isolate, func, AllowAllocation::new(true));
        Local::from_local(Utils::to_local_string(direct_handle_tagged(name.deref(), i_isolate)))
    }

    pub unsafe fn get_script_origin(&self) -> ScriptOrigin {
        let self_ = Utils::open_direct_handle_function(self.p());
        if !is_js_function_heap_object(self_.deref().base) {
            rt::local!(
                v = ScriptOrigin::construct(
                    Local::new(),
                    0,
                    0,
                    false,
                    -1,
                    Local::new(),
                    false,
                    false,
                    false,
                    Local::new()
                )
            );
            return *v;
        }
        let func = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(self_);
        let shared = func.shared();
        if is_script_heap_object(shared.script()) {
            let script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                Isolate::Current(),
            );
            return get_script_origin_for_script(Isolate::Current(), script);
        }
        rt::local!(
            v = ScriptOrigin::construct(Local::new(), 0, 0, false, -1, Local::new(), false, false, false, Local::new())
        );
        *v
    }
}

#[cfg(not(feature = "libv8.so"))]
pub static LINE_OFFSET_NOT_FOUND: rt::Const<i32> = rt::Const::new(-1);

impl Function {
    #[cfg(not(feature = "libv8.so"))]
    /// Returns zero based line number of function body and
    /// LINE_OFFSET_NOT_FOUND if no information available.
    pub unsafe fn get_script_line_number(&self) -> i32 {
        let self_ = Utils::open_direct_handle_function(self.p()).deref();
        if !is_js_function_heap_object(self_.base) {
            return *LINE_OFFSET_NOT_FOUND.p();
        }
        let func = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_);
        let shared = func.shared();
        if is_script_heap_object(shared.script()) {
            let script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                Isolate::Current(),
            );
            return Script::get_line_number_script(script, shared.start_position());
        }
        *LINE_OFFSET_NOT_FOUND.p()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns zero based column number of function body and
    /// LINE_OFFSET_NOT_FOUND if no information available.
    pub unsafe fn get_script_column_number(&self) -> i32 {
        let self_ = Utils::open_direct_handle_function(self.p()).deref();
        if !is_js_function_heap_object(self_.base) {
            return *LINE_OFFSET_NOT_FOUND.p();
        }
        let func = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_);
        let shared = func.shared();
        if is_script_heap_object(shared.script()) {
            let script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                Isolate::Current(),
            );
            return Script::get_column_number_script(script, shared.start_position());
        }
        *LINE_OFFSET_NOT_FOUND.p()
    }

    /// Returns zero based line and column number of function body, else returns
    /// {-1, -1}.
    pub unsafe fn get_script_location(&self) -> Location {
        let self_ = Utils::open_direct_handle_function(self.p()).deref();
        if !is_js_function_heap_object(self_.base) {
            return Location::new(-1, -1);
        }
        let func = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_);
        let shared = func.shared();
        if is_script_heap_object(shared.script()) {
            let script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                Isolate::Current(),
            );
            return Location::new(
                Script::get_line_number_script(script, shared.start_position()),
                Script::get_column_number_script(script, shared.start_position()),
            );
        }
        Location::new(-1, -1)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns zero based start position (character offset) of function body and
    /// LINE_OFFSET_NOT_FOUND if no information available.
    pub unsafe fn get_script_start_position(&self) -> i32 {
        let self_ = Utils::open_direct_handle_function(self.p()).deref();
        if !is_js_function_heap_object(self_.base) {
            return *LINE_OFFSET_NOT_FOUND.p();
        }
        let func = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_);
        let shared = func.shared();
        if is_script_heap_object(shared.script()) {
            return shared.start_position();
        }
        *LINE_OFFSET_NOT_FOUND.p()
    }

    /// Returns scriptId.
    pub unsafe fn script_id(&self) -> i32 {
        let self_ = Utils::open_direct_handle_function(self.p()).deref();
        if !is_js_function_heap_object(self_.base) {
            return UnboundScript::NO_SCRIPT_ID;
        }
        let func = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_);
        let script = func.shared().script();
        if !is_script_heap_object(script) {
            return UnboundScript::NO_SCRIPT_ID;
        }
        cast::<Script, HeapObject, _, Tagged<Script>>(script).id()
    }

    /// Returns the original function if this function is bound, else returns
    /// v8::Undefined.
    pub unsafe fn get_bound_function(&self) -> Local<Value> {
        let self_ = Utils::open_direct_handle_function(self.p());
        if is_js_bound_function_heap_object(self_.deref().base) {
            let bound_function = cast::<JSBoundFunction, JSReceiver, _, DirectHandle<JSBoundFunction>>(self_);
            let bound_target_function = direct_handle_tagged::<JSCallable, _, Handle<JSCallable>>(
                bound_function.bound_target_function(),
                Isolate::Current(),
            );
            return Local::from_local_function(Utils::callable_to_local(DirectHandle::from_direct_handle_js_callable(
                bound_target_function,
            )));
        }
        Local::from_local_primitive(undefined(Isolate::Current().cast()))
    }

    /// Returns true if the function does nothing.
    /// The function returns false on error.
    /// Note that this function is experimental. Embedders should not rely on
    /// this existing. We may remove this function in the future.
    pub unsafe fn experimental_is_nop_function(&self) -> bool {
        let self_ = Utils::open_direct_handle_function(self.p());
        if !is_js_function_heap_object(self_.deref().base) {
            return false;
        }
        let mut sfi = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_.deref()).shared();
        let i_isolate = Isolate::Current();
        let mut is_compiled_scope = sfi.is_compiled_scope_isolate(i_isolate);
        if !is_compiled_scope.is_compiled()
            && !Compiler::compile_shared_function_info(
                i_isolate,
                handle(sfi, i_isolate),
                ClearExceptionFlag::CLEAR_EXCEPTION,
                is_compiled_scope.p(),
                CreateSourcePositions::new(false),
            )
        {
            return false;
        }
        rt::dcheck!(is_compiled_scope.is_compiled());
        // Since |sfi| can be GC'ed, we get it again.
        sfi = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_.deref()).shared();
        if !sfi.has_bytecode_array() {
            return false;
        }
        let bytecode_array = Handle_2::with_object(sfi.get_bytecode_array_isolate(i_isolate), i_isolate);
        rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
        if !matches!(it.current_bytecode(), Bytecode::LdaUndefined) {
            return false;
        }
        it.advance();
        rt::dcheck!(!it.done());
        if !matches!(it.current_bytecode(), Bytecode::Return) {
            return false;
        }
        it.advance();
        rt::dcheck!(it.done());
        true
    }

    /// Calls builtin Function.prototype.toString on this function.
    /// This is different from Value::ToString() that may call a user-defined
    /// toString() function, and different than Object::object_proto_to_string() which
    /// always serializes "[object Function]".
    pub unsafe fn function_proto_to_string(&self, context: Local<Context>) -> MaybeLocal<v8_primitive::String> {
        rt::object!(
            api_scope =
                PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Function_FunctionProtoToString)
        );
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_function(self.p());
        api_scope.escape_maybe_value::<MaybeHandle<String>, v8_primitive::String, Handle_2<String>>(cast::<
            String,
            Object,
            _,
            MaybeHandle<String>,
        >(
            Execution::call_builtin(
                i_isolate,
                DirectHandle::from_handle(i_isolate.function_to_string()),
                DirectHandle::from_direct_handle_js_receiver(self_),
                Vector::new(),
            ),
        ))
    }
}

impl v8_primitive::Name {
    /// Returns the identity hash for this object. The current implementation
    /// uses an inline property on the object to store the identity hash.
    ///
    /// The return value will never be 0. Also, it is not guaranteed to be
    /// unique.
    pub unsafe fn get_identity_hash(&self) -> i32 { Utils::open_direct_handle_name(self.p()).ensure_hash() as i32 }
}

impl v8_primitive::String {
    /// Returns the number of characters (UTF-16 code units) in this string.
    pub unsafe fn length(&self) -> i32 { Utils::open_direct_handle_string(self.p()).length() as i32 }

    /// Returns whether this string is known to contain only one byte data,
    /// i.e. ISO-8859-1 code points.
    /// Does not read the string.
    /// False negatives are possible.
    pub unsafe fn is_one_byte(&self) -> bool { Utils::open_direct_handle_string(self.p()).is_one_byte_representation() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsOnlyOneByteHelper {
    pub is_one_byte: bool,
}

impl ContainsOnlyOneByteHelper {
    #[inline]
    pub unsafe fn new() -> Self { Self { is_one_byte: true } }

    #[inline]
    pub unsafe fn check(&self, string: Tagged<String>) -> bool {
        let cons_string = String::visit_flat(self.p(), string, 0);
        if cons_string.base.is_null() {
            return self.is_one_byte;
        }
        self.check_cons(cons_string)
    }

    #[inline]
    pub unsafe fn visit_one_byte_string(&self, chars: Ptr<u8>, length: i32) {
        // Nothing to do.
    }

    #[inline]
    pub unsafe fn visit_two_byte_string(&self, chars: Ptr<u16>, length: i32) {
        self.m().is_one_byte = is_only8_bit(chars, length as u32);
    }

    #[inline]
    pub unsafe fn check_cons(&self, mut cons_string: Tagged<ConsString>) -> bool {
        loop {
            // Check left side if flat.
            let left = cons_string.first();
            let left_as_cons = String::visit_flat(self.p(), left, 0);
            if !self.is_one_byte {
                return false;
            }
            // Check right side if flat.
            let right = cons_string.second();
            let right_as_cons = String::visit_flat(self.p(), right, 0);
            if !self.is_one_byte {
                return false;
            }
            // Standard recurse/iterate trick.
            if !left_as_cons.base.is_null() && !right_as_cons.base.is_null() {
                if left.length() < right.length() {
                    self.check_cons(left_as_cons);
                    cons_string = right_as_cons;
                } else {
                    self.check_cons(right_as_cons);
                    cons_string = left_as_cons;
                }
                // Check fast return.
                if !self.is_one_byte {
                    return false;
                }
                continue;
            }
            // Descend left in place.
            if !left_as_cons.base.is_null() {
                cons_string = left_as_cons;
                continue;
            }
            // Descend right in place.
            if !right_as_cons.base.is_null() {
                cons_string = right_as_cons;
                continue;
            }
            // Terminate.
            break;
        }
        self.is_one_byte
    }
}

impl v8_primitive::String {
    /// Returns whether this string contain only one byte data,
    /// i.e. ISO-8859-1 code points.
    /// Will read the entire string in some cases.
    pub unsafe fn contains_only_one_byte(&self) -> bool {
        let str_ = Utils::open_direct_handle_string(self.p());
        if str_.is_one_byte_representation() {
            return true;
        }
        let helper = ContainsOnlyOneByteHelper::new();
        helper.check(str_.deref())
    }

    /// Returns the number of bytes needed for the Utf8 encoding of this string.
    pub unsafe fn utf8_length(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> usize {
        let str_ = Utils::open_direct_handle_string(self.p());
        String::utf8_length(v8_isolate.cast(), str_)
    }
}

#[inline]
pub unsafe fn write_helper_v2_u8(
    i_isolate: Ptr<Isolate>,
    string: Ptr<v8_primitive::String>,
    buffer: Ptr<u8>,
    offset: u32,
    length: u32,
    flags: i32,
) {
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    // DCHECK_LE(length, string->Length());
    // DCHECK_LE(offset, string->Length() - length);
    let str_ = Utils::open_direct_handle_string(string);
    String::write_to_flat(str_.deref(), buffer, offset, length);
    if (flags & WriteFlags::NULL_TERMINATE as i32) != 0 {
        *buffer.offset(length as isize).m() = 0;
    }
}

#[inline]
pub unsafe fn write_helper_v2_u16(
    i_isolate: Ptr<Isolate>,
    string: Ptr<v8_primitive::String>,
    buffer: Ptr<u16>,
    offset: u32,
    length: u32,
    flags: i32,
) {
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    // DCHECK_LE(length, string->Length());
    // DCHECK_LE(offset, string->Length() - length);
    let str_ = Utils::open_direct_handle_string(string);
    String::write_to_flat(str_.deref(), buffer, offset, length);
    if (flags & WriteFlags::NULL_TERMINATE as i32) != 0 {
        *buffer.offset(length as isize).m() = 0;
    }
}

impl v8_primitive::String {
    /// Write the contents of the string to an external buffer.
    ///
    /// Copies length characters into the output buffer starting at offset. The
    /// output buffer must have sufficient space for all characters and the null
    /// terminator if null termination is requested through the flags.
    ///
    /// \param offset The position within the string at which copying begins.
    /// \param length The number of characters to copy from the string.
    /// \param buffer The buffer into which the string will be copied.
    /// \param flags Various flags that influence the behavior of this operation.
    pub unsafe fn write(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        offset: u32,
        length: u32,
        buffer: Ptr<u16>,
        flags: i32,
    ) {
        write_helper_v2_u16(v8_isolate.cast(), self.p(), buffer, offset, length, flags);
    }

    pub unsafe fn write_one_byte(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        offset: u32,
        length: u32,
        buffer: Ptr<u8>,
        flags: i32,
    ) {
        write_helper_v2_u8(v8_isolate.cast(), self.p(), buffer, offset, length, flags);
    }

    /// Encode the contents of the string as Utf8 into an external buffer.
    ///
    /// Encodes the characters of this string as Utf8 and writes them into the
    /// output buffer until either all characters were encoded or the buffer is
    /// full. Will not write partial UTF-8 sequences, preferring to stop before
    /// the end of the buffer. If null termination is requested, the output buffer
    /// will always be null terminated even if not all characters fit. In that
    /// case, the capacity must be at least one. The required size of the output
    /// buffer can be determined using utf8_length().
    ///
    /// \param buffer The buffer into which the string will be written.
    /// \param capacity The number of bytes available in the output buffer.
    /// \param flags Various flags that influence the behavior of this operation.
    /// \param processed_characters_return The number of processed characters from
    /// the buffer.
    /// \return The number of bytes copied to the buffer including the null
    /// terminator (if written).
    pub unsafe fn write_utf8(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        buffer: Ptr<i8>,
        capacity: usize,
        flags: i32,
        processed_characters_return: Ptr<usize>,
    ) -> usize {
        let str_ = Utils::open_direct_handle_string(self.p());
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let i_flags = <Flags<Utf8EncodingFlag, i32>>::new();
        if (flags & WriteFlags::NULL_TERMINATE as i32) != 0 {
            i_flags.bitor_assign(Utf8EncodingFlag::NullTerminate);
        }
        if (flags & WriteFlags::REPLACE_INVALID_UTF8 as i32) != 0 {
            i_flags.bitor_assign(Utf8EncodingFlag::ReplaceInvalid);
        }
        String::write_utf8(i_isolate, str_, buffer, capacity, i_flags, processed_characters_return)
    }
}

pub unsafe fn has_external_string_resource(string: Tagged<String>) -> bool {
    StringShape::new(string).is_external() || string.has_external_forwarding_index(ACQUIRE_LOAD)
}

pub unsafe fn get_external_resource_from_forwarding_table(
    string: Tagged<String>,
    raw_hash: u32,
    is_one_byte: Ptr<bool>,
) -> Ptr<ExternalStringResourceBase> {
    rt::dcheck!(Name::is_external_forwarding_index(raw_hash));
    let index = BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash) as i32;
    // Note that with a shared heap the main and worker isolates all share the
    // same forwarding table.
    let resource = Isolate::Current().string_forwarding_table().get_external_resource(index, is_one_byte);
    rt::dcheck!(!resource.is_null());
    resource
}

impl v8_primitive::String {
    /// Returns true if the string is external.
    pub unsafe fn is_external(&self) -> bool {
        has_external_string_resource(Utils::open_direct_handle_string(self.p()).deref())
    }

    /// Returns true if the string is both external and two-byte.
    pub unsafe fn is_external_two_byte(&self) -> bool {
        let str_ = Utils::open_direct_handle_string(self.p());
        if StringShape::new(str_.deref()).is_external_two_byte() {
            return true;
        }
        let raw_hash_field = str_.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Name::is_external_forwarding_index(raw_hash_field) {
            let mut is_one_byte = false;
            get_external_resource_from_forwarding_table(str_.deref(), raw_hash_field, is_one_byte.p());
            return !is_one_byte;
        }
        false
    }

    /// Returns true if the string is both external and one-byte.
    pub unsafe fn is_external_one_byte(&self) -> bool {
        let str_ = Utils::open_direct_handle_string(self.p());
        if StringShape::new(str_.deref()).is_external_one_byte() {
            return true;
        }
        let raw_hash_field = str_.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Name::is_external_forwarding_index(raw_hash_field) {
            let mut is_one_byte = false;
            get_external_resource_from_forwarding_table(str_.deref(), raw_hash_field, is_one_byte.p());
            return is_one_byte;
        }
        false
    }

    /// Returns the internalized string. See `NewStringType::Internalized` for
    /// details on internalized strings.
    pub unsafe fn internalize_string(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let isolate = v8_isolate.cast::<Isolate>();
        let str_ = Utils::open_direct_handle_string(self.p());
        Utils::to_local_string(isolate.factory().internalize_string_direct_handle_string(str_))
    }

    /// Returns true if the string is already in the string table of the isolate.
    pub unsafe fn is_in_string_table(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> bool {
        let isolate = v8_isolate.cast::<Isolate>();
        let str_ = Utils::open_direct_handle_string(self.p());
        isolate.string_table().has_string(isolate, str_)
    }

    pub unsafe fn verify_external_string_resource_base(
        &self,
        value: Ptr<ExternalStringResourceBase>,
        encoding: StringEncoding,
    ) {
        let str_ = Utils::open_direct_handle_string(self.p()).deref();
        let mut expected_encoding = StringEncoding::TWO_BYTE_ENCODING;
        if is_thin_string_heap_object(str_.base) {
            str_.assign::<InternalizedString, _>(cast::<ThinString, String, _, Tagged<ThinString>>(str_).actual());
        }
        let expected: Ptr<ExternalStringResourceBase>;
        if StringShape::new(str_).is_external_one_byte() {
            let resource = cast::<ExternalOneByteString, String, _, Tagged<ExternalOneByteString>>(str_)
                .resource()
                .cast::<rt::c_void>();
            expected = resource.cast();
            expected_encoding = StringEncoding::ONE_BYTE_ENCODING;
        } else if StringShape::new(str_).is_external_two_byte() {
            let resource = cast::<ExternalTwoByteString, String, _, Tagged<ExternalTwoByteString>>(str_)
                .resource()
                .cast::<rt::c_void>();
            expected = resource.cast();
            expected_encoding = StringEncoding::TWO_BYTE_ENCODING;
        } else {
            let raw_hash_field = str_.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
            if Name::is_external_forwarding_index(raw_hash_field) {
                let mut is_one_byte = false;
                expected = get_external_resource_from_forwarding_table(str_, raw_hash_field, is_one_byte.p());
                expected_encoding =
                    if is_one_byte { StringEncoding::ONE_BYTE_ENCODING } else { StringEncoding::TWO_BYTE_ENCODING };
            } else {
                expected = Ptr::null();
                expected_encoding = if str_.is_one_byte_representation() {
                    StringEncoding::ONE_BYTE_ENCODING
                } else {
                    StringEncoding::TWO_BYTE_ENCODING
                };
            }
        }
        check_eq!(expected, value, c"expected == value");
        check_eq!(expected_encoding, encoding, c"expectedEncoding == encoding");
    }
}

impl ExternalStringResource {
    #[cfg(not(feature = "libv8.so"))]
    /// Update {cached_data} with the data from the underlying buffer. This can
    /// be called only for cacheable resources.
    pub unsafe fn update_data_cache(&self) {
        rt::dcheck!(self.p().cast::<ExternalStringResourceBase>().dyn_is_cacheable());
        self.m().cached_data = self.data();
    }

    // DCHECK(is_cacheable() && cached_data != nullptr);
    pub unsafe fn check_cached_data_invariants(&self) {}
}

impl ExternalOneByteStringResource {
    #[cfg(not(feature = "libv8.so"))]
    /// Update {cached_data} with the data from the underlying buffer. This can
    /// be called only for cacheable resources.
    pub unsafe fn update_data_cache(&self) {
        rt::dcheck!(self.p().cast::<ExternalStringResourceBase>().dyn_is_cacheable());
        self.m().cached_data = self.data();
    }

    // DCHECK(is_cacheable() && cached_data != nullptr);
    pub unsafe fn check_cached_data_invariants(&self) {}
}

impl v8_primitive::String {
    pub unsafe fn get_external_string_resource_base_slow(
        &self,
        encoding_out: Ptr<StringEncoding>,
    ) -> Ptr<ExternalStringResourceBase> {
        let mut resource: Ptr<ExternalStringResourceBase> = Ptr::null();
        let str_ = Utils::open_direct_handle_string(self.p()).deref();
        if is_thin_string_heap_object(str_.base) {
            str_.assign::<InternalizedString, _>(cast::<ThinString, String, _, Tagged<ThinString>>(str_).actual());
        }
        let string = str_.base.base.ptr();
        let type_ = Internals::get_instance_type(string) & Internals::STRING_REPRESENTATION_AND_ENCODING_MASK;
        *encoding_out.m() = StringEncoding::from_raw((type_ & Internals::STRING_ENCODING_MASK) as u32);
        if StringShape::new(str_).is_external_one_byte() || StringShape::new(str_).is_external_two_byte() {
            resource = cast::<ExternalString, String, _, Tagged<ExternalString>>(str_).resource(Isolate::Current());
        } else {
            let raw_hash_field = str_.raw_hash_field();
            if Name::is_external_forwarding_index(raw_hash_field) {
                let mut is_one_byte = false;
                resource = get_external_resource_from_forwarding_table(str_, raw_hash_field, is_one_byte.p());
                *encoding_out.m() =
                    if is_one_byte { StringEncoding::ONE_BYTE_ENCODING } else { StringEncoding::TWO_BYTE_ENCODING };
            }
        }
        resource
    }

    pub unsafe fn get_external_string_resource_slow(&self) -> Ptr<ExternalStringResource> {
        let mut encoding = StringEncoding::TWO_BYTE_ENCODING;
        let resource = self.get_external_string_resource_base_slow(encoding.p());
        if matches!(encoding, StringEncoding::TWO_BYTE_ENCODING) { resource.cast() } else { Ptr::null() }
    }

    pub unsafe fn get_external_one_byte_string_resource_slow(&self) -> Ptr<ExternalOneByteStringResource> {
        let mut encoding = StringEncoding::TWO_BYTE_ENCODING;
        let resource = self.get_external_string_resource_base_slow(encoding.p());
        if matches!(encoding, StringEncoding::ONE_BYTE_ENCODING) { resource.cast() } else { Ptr::null() }
    }
}

impl v8_primitive::Symbol {
    /// Returns the description string of the symbol, or undefined if none.
    pub unsafe fn description(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Value> {
        let sym = Utils::open_direct_handle_symbol(self.p());
        let isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local_object(DirectHandle::<Object, Handle<Object>>::from_direct_handle_string(direct_handle_tagged(
            sym.description(),
            isolate,
        )))
    }
}

impl Private {
    /// Returns the print name string of the private symbol, or undefined if none.
    pub unsafe fn name(&self) -> Local<Value> {
        let sym = self.p().cast::<v8_primitive::Symbol>();
        // v8::Private symbols are created by API and are therefore writable, so we
        // can always recover an Isolate.
        let i_isolate = Isolate::Current();
        sym.description(i_isolate.cast())
    }
}

impl v8_primitive::Number {
    pub unsafe fn value(&self) -> f64 { Object::number_value(Utils::open_direct_handle_number(self.p()).deref()) }
}

impl Boolean {
    pub unsafe fn value(&self) -> bool {
        is_true_object(Utils::open_direct_handle_primitive(self.p().cast()).deref_object())
    }
}

impl Integer {
    pub unsafe fn value(&self) -> isize {
        let obj = Utils::open_direct_handle_number(self.p().cast()).deref();
        if is_smi_object(obj.base) {
            Smi::to_int(obj.base) as isize
        } else {
            rt::f64_to_isize(Object::number_value(obj))
        }
    }
}

impl Int32 {
    pub unsafe fn value(&self) -> i32 {
        let obj = Utils::open_direct_handle_number(self.p().cast()).deref();
        if is_smi_object(obj.base) { Smi::to_int(obj.base) } else { rt::f64_to_i32(Object::number_value(obj)) }
    }
}

impl Uint32 {
    pub unsafe fn value(&self) -> u32 {
        let obj = Utils::open_direct_handle_number(self.p().cast()).deref();
        if is_smi_object(obj.base) { Smi::to_int(obj.base) as u32 } else { rt::f64_to_u32(Object::number_value(obj)) }
    }
}

impl v8_object::Object {
    /// Gets the number of internal fields for this Object.
    pub unsafe fn internal_field_count(&self) -> i32 {
        let self_ = Utils::open_direct_handle_object(self.p()).deref();
        if !is_js_object_heap_object(self_.base) {
            return 0;
        }
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(self_).get_embedder_field_count()
    }
}

#[inline(always)]
pub unsafe fn internal_field_ok(obj: DirectHandle<JSReceiver>, index: i32, location: Ptr<i8>) -> bool {
    Utils::api_check(
        is_js_object_heap_object(obj.deref().base)
            && index < cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj.deref()).get_embedder_field_count(),
        location,
        c"Internal field out of bounds".p(),
    )
}

impl v8_object::Object {
    pub unsafe fn slow_get_internal_field(&self, index: i32) -> Local<Data> {
        let obj = Utils::open_direct_handle_object(self.p());
        let location = c"v8::Object::GetInternalField()".p();
        if !internal_field_ok(obj, index, location) {
            return Local::new();
        }
        let isolate = Isolate::Current();
        to_api_handle(direct_handle_tagged(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj.deref()).get_embedder_field(index),
            isolate,
        ))
    }

    /// Sets the data in an internal field.
    pub unsafe fn set_internal_field(&self, index: i32, value: Local<Data>) {
        let obj = Utils::open_direct_handle_object(self.p());
        let location = c"v8::Object::SetInternalField()".p();
        if !internal_field_ok(obj, index, location) {
            return;
        }
        let val = Utils::open_direct_handle_data(value.deref());
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(obj).set_embedder_field(index, val.deref_object());
    }

    pub unsafe fn slow_get_aligned_pointer_from_internal_field_isolate(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        index: i32,
        tag: u16,
    ) -> Ptr<rt::c_void> {
        let obj = Utils::open_direct_handle_object(self.p());
        let location = c"v8::Object::GetAlignedPointerFromInternalField()".p();
        if !internal_field_ok(obj, index, location) {
            return Ptr::null();
        }
        let mut result = Ptr::<rt::c_void>::null();
        Utils::api_check(
            EmbedderDataSlot::with_object(cast::<JSObject, JSReceiver, _, _>(obj.deref()), index)
                .to_aligned_pointer_external_pointer_tag_range(
                    IsolateForPointerCompression::new(isolate.cast()),
                    result.p(),
                    CppHeapPointerTagRange::new(to_external_pointer_tag(tag)),
                ),
            location,
            c"Unaligned pointer".p(),
        );
        result
    }

    pub unsafe fn slow_get_aligned_pointer_from_internal_field(&self, index: i32, tag: u16) -> Ptr<rt::c_void> {
        let obj = Utils::open_direct_handle_object(self.p());
        let location = c"v8::Object::GetAlignedPointerFromInternalField()".p();
        if !internal_field_ok(obj, index, location) {
            return Ptr::null();
        }
        let mut result = Ptr::<rt::c_void>::null();
        Utils::api_check(
            EmbedderDataSlot::with_object(cast::<JSObject, JSReceiver, _, _>(obj.deref()), index)
                .to_aligned_pointer_external_pointer_tag_range(
                    IsolateForPointerCompression::new(Isolate::Current()),
                    result.p(),
                    CppHeapPointerTagRange::new(to_external_pointer_tag(tag)),
                ),
            location,
            c"Unaligned pointer".p(),
        );
        result
    }

    pub unsafe fn slow_get_pointer_from_internal_field(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> Ptr<rt::c_void> {
        let obj = Utils::open_direct_handle_object(self.p());
        let location = c"v8::Object::GetPointerFromInternalField()".p();
        if !internal_field_ok(obj, index, location) {
            return Ptr::null();
        }
        let mut result = Ptr::<rt::c_void>::null();
        Utils::api_check(
            EmbedderDataSlot::with_object(cast::<JSObject, JSReceiver, _, _>(obj.deref()), index).to_aligned_pointer(
                IsolateForPointerCompression::new(isolate.cast()),
                result.p(),
                CppHeapPointerTagRange::new(tag),
            ),
            location,
            c"Unaligned pointer".p(),
        );
        result
    }

    /// Sets a 2-byte-aligned native pointer in an internal field. To retrieve such
    /// a field, get_aligned_pointer_from_internal_field must be used, everything else
    /// leads to undefined behavior.
    pub unsafe fn set_aligned_pointer_in_internal_field(&self, index: i32, value: Ptr<rt::c_void>, tag: u16) {
        let obj = Utils::open_direct_handle_object(self.p());
        let location = c"v8::Object::SetAlignedPointerInInternalField()".p();
        if !internal_field_ok(obj, index, location) {
            return;
        }
        Utils::api_check(
            EmbedderDataSlot::store_aligned_pointer_direct_handle(
                Isolate::Current(),
                cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(obj),
                index,
                value,
                to_external_pointer_tag(tag),
            ),
            location,
            c"Unaligned pointer".p(),
        );
        rt::dcheck!(value == self.get_aligned_pointer_from_internal_field(index, tag));
    }

    pub unsafe fn set_pointer_in_internal_field_internal(
        &self,
        index: i32,
        value: Ptr<rt::c_void>,
        tag: CppHeapPointerTag,
    ) {
        let obj = Utils::open_direct_handle_object(self.p());
        let location = c"v8::Object::SetPointerInInternalField()".p();
        if !internal_field_ok(obj, index, location) {
            return;
        }
        let i_isolate = Isolate::Current();
        let ok = Ptr::to(&mut EmbedderDataSlot::with_object(cast::<JSObject, JSReceiver, _, _>(obj.deref()), index))
            .store_aligned_pointer(
                i_isolate,
                cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj.deref()).base,
                value,
                tag,
            );
        Utils::api_check(ok, location, c"Unaligned pointer".p());
        rt::dcheck!(value == self.slow_get_pointer_from_internal_field(i_isolate.cast(), index, tag));
    }

    // DCHECK_LE(tag_range.first, tag_range.last);
    pub unsafe fn unwrap_usize(
        isolate: Ptr<v8_isolate::Isolate>,
        wrapper_obj: usize,
        tag_range: CppHeapPointerTagRange,
    ) -> Ptr<rt::c_void> {
        CppHeapObjectWrapper::from_js_object(cast::<JSObject, Object, _, _>(TaggedObject::with_usize(wrapper_obj)))
            .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate.cast()), tag_range)
    }

    pub unsafe fn wrap_usize(
        isolate: Ptr<v8_isolate::Isolate>,
        wrapper_obj: usize,
        tag: CppHeapPointerTag,
        wrappable: Ptr<rt::c_void>,
    ) {
        // DCHECK(kObjectWrappableTagRange.Contains(tag));
        Ptr::to(&mut CppHeapObjectWrapper::from_js_object(cast::<JSObject, Object, _, _>(TaggedObject::with_usize(
            wrapper_obj,
        ))))
        .set_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate.cast()), wrappable, tag);
    }
}

/// Checks that given prototype is a valid hidden prototype of JSGlobalProxy.
/// It must be either JSGlobalObject or remote object.
pub unsafe fn check_prototype_is_global_object_or_remote_object(prototype: TaggedUnion<JSPrototype>) {
    check!(is_js_special_object(prototype.base), c"i::IsJSSpecialObject(prototype)");
    let prototype_obj = cast::<JSSpecialObject, JSPrototype, _, Tagged<JSSpecialObject>>(prototype);
    check!(
        is_js_global_object_heap_object(prototype_obj.base)
            || is_null_object(prototype_obj.map().map().native_context_or_null()),
        c"i::IsJSGlobalObject(prototype_obj) || i::IsNull(prototype_obj->map()->map()->native_context_or_null())"
    );
}

impl v8_object::Object {
    /// Version of Wrap() function for v8::Context::Global() objects.
    /// Unlike the functions above it wraps both JSGlobalProxy and its hidden
    /// prototype (JSGlobalObject or remote object).
    pub unsafe fn wrap_global(
        isolate: Ptr<v8_isolate::Isolate>,
        wrapper: Ptr<Local<Self>>,
        wrappable: Ptr<ObjectWrappable>,
        tag: CppHeapPointerTag,
    ) {
        let global_proxy = cast::<JSObject, Object, _, Tagged<JSObject>>(TaggedObject::with_usize(
            ValueHelper::value_as_address((*wrapper).deref()),
        ));
        check!(is_js_global_proxy_heap_object(global_proxy.base), c"i::IsJSGlobalProxy(global_proxy)");
        let prototype = global_proxy.map().prototype();
        check_prototype_is_global_object_or_remote_object(prototype);
        Ptr::to(&mut CppHeapObjectWrapper::from_js_object(global_proxy)).set_cpp_heap_wrappable(
            IsolateForPointerCompression::new(isolate.cast()),
            wrappable.cast(),
            tag,
        );
        Ptr::to(&mut CppHeapObjectWrapper::from_js_object(cast::<JSObject, JSPrototype, _, _>(prototype)))
            .set_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate.cast()), wrappable.cast(), tag);
    }

    /// Checks that wrappables set on JSGlobalProxy and its hidden prototype are
    /// the same.
    pub unsafe fn check_global_wrappable(
        isolate: Ptr<v8_isolate::Isolate>,
        wrapper: Ptr<Local<Self>>,
        tag_range: CppHeapPointerTagRange,
    ) -> bool {
        let global_proxy = cast::<JSObject, Object, _, Tagged<JSObject>>(TaggedObject::with_usize(
            ValueHelper::value_as_address((*wrapper).deref()),
        ));
        Utils::api_check(
            is_js_global_proxy_heap_object(global_proxy.base),
            c"v8::Object::CheckGlobalWrappable".p(),
            c"Bad object provided, expecting JSGlobalProxy".p(),
        );
        let prototype = global_proxy.map().prototype();
        check_prototype_is_global_object_or_remote_object(prototype);
        let global_proxy_wrappable = CppHeapObjectWrapper::from_js_object(global_proxy)
            .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate.cast()), tag_range);
        let hidden_prototype_wrappable =
            CppHeapObjectWrapper::from_js_object(cast::<JSObject, JSPrototype, _, _>(prototype))
                .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate.cast()), tag_range);
        Utils::api_check(
            global_proxy_wrappable == hidden_prototype_wrappable,
            c"v8::Object::CheckGlobalWrappable".p(),
            c"Global object's wrappable is not equal hidden prototype's wrappable".p(),
        );
        true
    }
}

impl v8_initialization::V8 {
    // --- E n v i r o n m e n t ---

    /// Sets the v8::Platform to use. This should be invoked before V8 is
    /// initialized.
    pub unsafe fn initialize_platform(platform: Ptr<Platform>) { V8::initialize_platform(platform); }

    /// Clears all references to the v8::Platform. This should be invoked after
    /// V8 was disposed.
    pub unsafe fn dispose_platform() { V8::dispose_platform(); }

    #[cfg(not(feature = "libv8.so"))]
    /// Checks that the embedder build configuration is compatible with
    /// the V8 binary and if so initializes V8.
    pub unsafe fn initialize_with_build_config(build_config: i32) -> bool {
        let embedder_pointer_compression = (build_config & Self::POINTER_COMPRESSION as i32) != 0;
        if embedder_pointer_compression != true {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side pointer compression is %s while on V8 side it's %s.".p(), rt::va!(if embedder_pointer_compression { c"ENABLED".p() } else { c"DISABLED".p() }, c"ENABLED".p()));
        }
        let embedder_smi_value_size: i32 = if (build_config & Self::_31_BIT_SMIS as i32) != 0 { 31 } else { 32 };
        if embedder_smi_value_size != SMI_VALUE_SIZE {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side Smi value size is %d while on V8 side it's %d.".p(), rt::va!(embedder_smi_value_size, SMI_VALUE_SIZE));
        }
        let embedder_sandbox = (build_config & Self::SANDBOX as i32) != 0;
        if embedder_sandbox != true {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side sandbox is %s while on V8 side it's %s.".p(), rt::va!(if embedder_sandbox { c"ENABLED".p() } else { c"DISABLED".p() }, c"ENABLED".p()));
        }
        let embedder_target_os_is_android = (build_config & Self::TARGET_OS_IS_ANDROID as i32) != 0;
        let v8_target_os_is_android = false;
        if embedder_target_os_is_android != v8_target_os_is_android {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side target OS is %s while on V8 side it's %s.".p(), rt::va!(if embedder_target_os_is_android { c"Android".p() } else { c"not Android".p() }, if v8_target_os_is_android { c"Android".p() } else { c"not Android".p() }));
        }
        let embedder_enable_checks = (build_config & Self::ENABLE_CHECKS as i32) != 0;
        let v8_enable_checks = false;
        if embedder_enable_checks != v8_enable_checks {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side V8_ENABLE_CHECKS is %s while on V8 side it's %s.".p(), rt::va!(if embedder_enable_checks { c"ENABLED".p() } else { c"DISABLED".p() }, if v8_enable_checks { c"ENABLED".p() } else { c"DISABLED".p() }));
        }
        // TODO(ishell, 455600234): check that
        // V8_TARGET_ARCH_ARM64/PPC64/MIPS64/LOONG64 on embedder side matches the ones
        // on V8 side.

        V8::initialize();
        if !is_initialized() {
            // cppgc::initialize_process() has to becalled after V8::Initialize().
            // V8::Initialize() triggers OS::Platform initialization code that is needed
            // by the default page allocator on Fuchsia to allocate memory correctly.
            initialize_process(V8::get_current_platform().dyn_get_page_allocator(), 0);
        }
        true
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn try_handle_web_assembly_trap_posix(
    sig_code: i32,
    info: Ptr<siginfo_t>,
    context: Ptr<rt::c_void>,
) -> bool {
    try_handle_signal(sig_code, info, context)
}

impl v8_initialization::V8 {
    /// Returns the virtual address space reservation size (in bytes) needed
    /// for one WebAssembly memory instance of the given capacity.
    ///
    /// \param type Whether this is a memory32 or memory64 instance.
    /// \param byte_capacity The maximum size, in bytes, of the WebAssembly
    ///  memory. Values exceeding the engine's maximum allocatable memory
    ///  size for the given type (determined by max_mem32_pages or
    ///  max_mem64_pages) are clamped.
    ///
    /// When trap-based bounds checking is enabled by
    /// enable_web_assembly_trap_handler(), the amount of virtual address space
    /// that V8 needs to reserve for each WebAssembly memory instance can
    /// be much bigger than the requested size. If the process does
    /// not have enough virtual memory available, WebAssembly memory allocation
    /// would fail. During the initialization of V8, embedders can use this method
    /// to estimate whether the process has enough virtual memory for their
    /// usage of WebAssembly, and decide whether to enable the trap handler
    /// via enable_web_assembly_trap_handler(), or to skip it and reduce the amount of
    /// virtual memory required to keep the application running.
    pub unsafe fn get_wasm_memory_reservation_size_in_bytes(type_: WasmMemoryType, mut byte_capacity: usize) -> usize {
        let is_memory64 = matches!(type_, WasmMemoryType::Memory64);
        let max_byte_capacity: usize = if is_memory64 { max_mem64_bytes() } else { max_mem32_bytes() };
        if byte_capacity > max_byte_capacity {
            byte_capacity = max_byte_capacity;
        }
        if !is_memory64 || V8_FLAGS.wasm_memory64_trap_handling.to_value() {
            return backing_store::BackingStore::get_wasm_reservation_size(
                HasGuardRegions::new(true),
                byte_capacity,
                if is_memory64 { WasmMemoryFlag::WasmMemory64 } else { WasmMemoryFlag::WasmMemory32 },
            );
        }
        byte_capacity
    }

    /// Activate trap-based bounds checking for WebAssembly.
    ///
    /// \param use_v8_signal_handler Whether V8 should install its own signal
    /// handler or rely on the embedder's.
    pub unsafe fn enable_web_assembly_trap_handler(use_v8_signal_handler: bool) -> bool {
        enable_trap_handler(use_v8_signal_handler)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allows the host application to provide a callback that will be called when
    /// v8 has encountered a fatal failure to allocate memory and is about to
    /// terminate.
    pub unsafe fn set_fatal_memory_error_callback(oom_error_callback: Option<unsafe fn(*const i8, *const OOMDetails)>) {
        *G_OOM_ERROR_CALLBACK.p().m() = oom_error_callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allows the host application to provide a callback which can be used
    /// as a source of entropy for random number generators.
    pub unsafe fn set_entropy_source(entropy_source: Option<unsafe fn(*mut u8, usize) -> bool>) {
        RandomNumberGenerator::set_entropy_source(entropy_source);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allows the host application to provide a callback that allows v8 to
    /// cooperate with a profiler that rewrites return addresses on stack.
    pub unsafe fn set_return_address_location_resolver(return_address_resolver: Option<unsafe fn(usize) -> usize>) {
        frames::StackFrame::set_return_address_location_resolver(return_address_resolver);
    }

    /// Releases any resources used by v8 and stops any utility threads
    /// that may be running.  Note that disposing v8 is permanent, it
    /// cannot be reinitialized.
    ///
    /// It should generally not be necessary to dispose v8 before exiting
    /// a process, this should happen automatically.  It is only necessary
    /// to use if the process needs the resources taken up by v8.
    pub unsafe fn dispose() -> bool {
        V8::dispose();
        true
    }
}

impl SharedMemoryStatistics {
    pub unsafe fn construct(&self) {
        self.m().read_only_space_size = 0;
        self.m().read_only_space_used_size = 0;
        self.m().read_only_space_physical_size = 0;
    }
}

impl HeapStatistics {
    pub unsafe fn construct(&self) {
        self.m().total_heap_size = 0;
        self.m().total_heap_size_executable = 0;
        self.m().total_physical_size = 0;
        self.m().total_available_size = 0;
        self.m().used_heap_size = 0;
        self.m().heap_size_limit = 0;
        self.m().malloced_memory = 0;
        self.m().external_memory = 0;
        self.m().peak_malloced_memory = 0;
        self.m().does_zap_garbage = false;
        self.m().number_of_native_contexts = 0;
        self.m().number_of_detached_contexts = 0;
        self.m().total_allocated_bytes = 0;
    }
}

impl HeapSpaceStatistics {
    pub unsafe fn construct(&self) {
        self.m().space_name = Ptr::null();
        self.m().space_size = 0;
        self.m().space_used_size = 0;
        self.m().space_available_size = 0;
        self.m().physical_space_size = 0;
    }
}

impl HeapObjectStatistics {
    pub unsafe fn construct(&self) {
        self.m().object_type = Ptr::null();
        self.m().object_sub_type = Ptr::null();
        self.m().object_count = 0;
        self.m().object_size = 0;
    }
}

impl HeapCodeStatistics {
    pub unsafe fn construct(&self) {
        self.m().code_and_metadata_size = 0;
        self.m().bytecode_and_metadata_size = 0;
        self.m().external_script_source_size = 0;
        self.m().cpu_profiler_metadata_size = 0;
    }
}

impl v8_initialization::V8 {
    /// Initialize the ICU library bundled with V8. The embedder should only
    /// invoke this method when using the bundled ICU. Returns true on success.
    ///
    /// If V8 was compiled with the ICU data in an external file, the location
    /// of the data file has to be provided.
    pub unsafe fn initialize_icu(icu_data_file: Ptr<i8>) -> bool { initialize_icu(icu_data_file) }

    /// Initialize the ICU library bundled with V8. The embedder should only
    /// invoke this method when using the bundled ICU. If V8 was compiled with
    /// the ICU data in an external file and when the default location of that
    /// file should be used, a path to the executable must be provided.
    /// Returns true on success.
    ///
    /// The default is a file called icudtl.dat side-by-side with the executable.
    ///
    /// Optionally, the location of the data file can be provided to override the
    /// default.
    pub unsafe fn initialize_icu_default_location(exec_path: Ptr<i8>, icu_data_file: Ptr<i8>) -> bool {
        initialize_icu_default_location(exec_path, icu_data_file)
    }

    /// Initialize the external startup data. The embedder only needs to
    /// invoke this method when external startup data was enabled in a build.
    ///
    /// If V8 was compiled with the startup data in an external file, then
    /// V8 needs to be given those external files during startup. There are
    /// three ways to do this:
    /// - initialize_external_startup_data(const char*)
    ///  This will look in the given directory for the file "snapshot_blob.bin".
    /// - initialize_external_startup_data_from_file(const char*)
    ///  As above, but will directly use the given file name.
    /// - Call set_snapshot_data_blob.
    ///  This will read the blobs from the given data structure and will
    ///  not perform any file IO.
    pub unsafe fn initialize_external_startup_data(directory_path: Ptr<i8>) {
        initialize_external_startup_data(directory_path);
    }

    pub unsafe fn initialize_external_startup_data_from_file(snapshot_blob: Ptr<i8>) {
        initialize_external_startup_data_from_file(snapshot_blob);
    }

    /// Get the version string.
    pub unsafe fn get_version() -> Ptr<i8> { Version::get_version() }

    /// Provides access to the virtual address subspace backing the sandbox.
    ///
    /// This can be used to allocate pages inside the sandbox, for example to
    /// obtain virtual memory for ArrayBuffer backing stores, which must be
    /// located inside the sandbox.
    ///
    /// It should be assumed that an attacker can corrupt data inside the sandbox,
    /// and so in particular the contents of pages allocagted in this virtual
    /// address space, arbitrarily and concurrently. Due to this, it is
    /// recommended to to only place pure data buffers in them.
    pub unsafe fn get_sandbox_address_space() -> Ptr<VirtualAddressSpace> {
        Utils::api_check(
            Sandbox::current().is_initialized(),
            c"v8::V8::GetSandboxAddressSpace".p(),
            c"The sandbox must be initialized first".p(),
        );
        Sandbox::current().address_space()
    }

    /// Returns the size of the sandbox in bytes.
    ///
    /// This represents the size of the address space that V8 can directly address
    /// and in which it allocates its objects.
    pub unsafe fn get_sandbox_size_in_bytes() -> usize {
        Utils::api_check(
            Sandbox::current().is_initialized(),
            c"v8::V8::GetSandboxSizeInBytes".p(),
            c"The sandbox must be initialized first.".p(),
        );
        Sandbox::current().size()
    }

    /// Returns the size of the address space reservation backing the sandbox.
    ///
    /// This may be larger than the sandbox (i.e. |get_sandbox_size_in_bytes()|) due
    /// to surrounding guard regions, or may be smaller than the sandbox in case a
    /// fallback sandbox is being used, which will use a smaller virtual address
    /// space reservation. In the latter case this will also be different from
    /// |get_sandbox_address_space()->size()| as that will cover a larger part of the
    /// address space than what has actually been reserved.
    pub unsafe fn get_sandbox_reservation_size_in_bytes() -> usize {
        Utils::api_check(
            Sandbox::current().is_initialized(),
            c"v8::V8::GetSandboxReservationSizeInBytes".p(),
            c"The sandbox must be initialized first".p(),
        );
        Sandbox::current().reservation_size()
    }

    /// Sets an allocator that is used for allocating memory inside the sandbox.
    ///
    /// This is useful to provide a fast memory allocator based on sandbox
    /// reservation memory. The idea is that an embedder can use
    /// `get_sandbox_address_space()` to get ahold of the sandbox address space and
    /// then implement an allocator on top.
    ///
    /// This must be invoked after V8 is initialized but before the first Isolate
    /// is created.
    pub unsafe fn set_in_sandbox_allocator(mut allocator: shared_ptr<Allocator>) {
        let _allocator = rt::guard(allocator.p());
        Sandbox::current().set_in_sandbox_allocator(shared_ptr::new_move(allocator.p()));
    }

    /// Returns the current state of the sandbox.
    pub unsafe fn get_sandbox_mode() -> SandboxMode {
        let sandbox = Sandbox::current();
        Utils::api_check(
            sandbox.is_initialized(),
            c"v8::V8::GetSandboxMode".p(),
            c"The sandbox must be initialized first".p(),
        );
        let partial = sandbox.is_partially_reserved();
        let smi_inaccessible = sandbox.has_zero_segment();
        if !partial && smi_inaccessible {
            return SandboxMode::Secure;
        }
        if partial && smi_inaccessible {
            return SandboxMode::InsecurePartialReservationSmiInaccessible;
        }
        if !partial && !smi_inaccessible {
            return SandboxMode::InsecureFullReservationSmiAccessible;
        }
        if partial && !smi_inaccessible {
            return SandboxMode::InsecurePartialReservationSmiAccessible;
        }
        SandboxMode::Insecure
    }

    /// Returns true if the sandbox is configured securely.
    ///
    /// If V8 cannot create a regular sandbox during initialization, for example
    /// because not enough virtual address space can be reserved, it will instead
    /// create a fallback sandbox that still allows it to function normally but
    /// does not have the same security properties as a regular sandbox. This API
    /// can be used to determine if such a fallback sandbox is being used, in
    /// which case it will return false.
    pub unsafe fn is_sandbox_configured_securely() -> bool {
        Utils::api_check(
            Sandbox::current().is_initialized(),
            c"v8::V8::IsSandoxConfiguredSecurely".p(),
            c"The sandbox must be initialized first".p(),
        );
        // The sandbox is (only) configured insecurely if it is a partially reserved
        // sandbox, since in that case unrelated memory mappings may end up inside
        // the sandbox address space where they could be corrupted by an attacker.
        !Sandbox::current().is_partially_reserved()
    }

    /// Get statistics about the shared memory usage.
    pub unsafe fn get_shared_memory_statistics(statistics: Ptr<SharedMemoryStatistics>) {
        ReadOnlyHeap::populate_read_only_space_statistics(statistics);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeBootstrapperNativeContext {
    pub _empty: u8,
}

impl InvokeBootstrapperNativeContext {
    #[inline]
    pub unsafe fn invoke(
        &self,
        i_isolate: Ptr<Isolate>,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
        extensions: Ptr<ExtensionConfiguration>,
        context_snapshot_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
        microtask_queue: Ptr<MicrotaskQueue>,
    ) -> DirectHandle<NativeContext> {
        i_isolate.bootstrapper().create_environment(
            maybe_global_proxy,
            global_proxy_template,
            extensions,
            context_snapshot_index,
            embedder_fields_deserializer,
            microtask_queue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeBootstrapperJSGlobalProxy {
    pub _empty: u8,
}

impl InvokeBootstrapperJSGlobalProxy {
    #[inline]
    pub unsafe fn invoke(
        &self,
        i_isolate: Ptr<Isolate>,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
        extensions: Ptr<ExtensionConfiguration>,
        context_snapshot_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
        microtask_queue: Ptr<MicrotaskQueue>,
    ) -> DirectHandle<JSGlobalProxy> {
        i_isolate.bootstrapper().new_remote_context(maybe_global_proxy, global_proxy_template)
    }
}

pub unsafe fn create_environment_js_global_proxy(
    i_isolate: Ptr<Isolate>,
    extensions: Ptr<ExtensionConfiguration>,
    maybe_global_template: MaybeLocal<ObjectTemplate>,
    maybe_global_proxy: MaybeLocal<Value>,
    context_snapshot_index: usize,
    embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    microtask_queue: Ptr<MicrotaskQueue>,
) -> DirectHandle<JSGlobalProxy> {
    let result: DirectHandle<JSGlobalProxy>;
    {
        // Do some part of the EnterV8Scope, but without a context yet.
        // DCHECK_IMPLIES(i::v8_flags.strict_termination_checks, !i_isolate->is_execution_terminating());
        let _vm_state = rt::scoped(VMState::<{ StateTag::OTHER as u16 }>::new(i_isolate));
        let mut proxy_template = Local::<ObjectTemplate>::new();
        let mut proxy_constructor = <DirectHandle<FunctionTemplateInfo>>::new();
        let mut global_constructor = <DirectHandle<FunctionTemplateInfo>>::new();
        if !maybe_global_template.is_empty() {
            let global_template = maybe_global_template.to_local_checked();
            // Make sure that the global_template has a constructor.
            global_constructor = ensure_constructor(i_isolate, global_template.deref());
            // Create a fresh template for the global proxy object.
            proxy_template = ObjectTemplate::make(i_isolate.cast(), Local::new());
            proxy_constructor = ensure_constructor(i_isolate, proxy_template.deref());
            // Set the global template to be the prototype template of
            // global proxy template.
            FunctionTemplateInfo::set_prototype_template(
                i_isolate,
                proxy_constructor,
                DirectHandleUndefinedUnionObjectTemplateInfo::from_direct_handle_object_template_info(
                    Utils::open_direct_handle_object_template(global_template.deref()),
                ),
            );
            proxy_template.set_internal_field_count(global_template.internal_field_count());
            // Migrate security handlers from global_template to
            // proxy_template.  Temporarily removing access check
            // information from the global template.
            if !is_undefined(global_constructor.get_access_check_info().base) {
                FunctionTemplateInfo::set_access_check_info(
                    i_isolate,
                    proxy_constructor,
                    direct_handle_tagged(global_constructor.get_access_check_info(), i_isolate),
                );
                proxy_constructor.set_needs_access_check(global_constructor.needs_access_check());
                global_constructor.set_needs_access_check(false);
                FunctionTemplateInfo::set_access_check_info(
                    i_isolate,
                    global_constructor,
                    DirectHandleUndefinedUnionAccessCheckInfo::from_handle_undefined(
                        i_isolate.factory().undefined_value(),
                    ),
                );
            }
            // We don't need to silence named/indexed interceptors since we skip
            // them when we transfer properties from the snapshotted global object
            // to the new global object. See Genesis::transfer_named_properties(..).
        }
        let mut maybe_proxy = MaybeDirectHandle::<JSGlobalProxy>::new();
        if !maybe_global_proxy.is_empty() {
            maybe_proxy =
                MaybeDirectHandle::from_direct_handle(cast::<JSGlobalProxy, Object, _, DirectHandle<JSGlobalProxy>>(
                    Utils::open_direct_handle_data(maybe_global_proxy.to_local_checked().deref().cast()),
                ));
        }
        // Create the environment.
        let invoke = rt::room!(InvokeBootstrapperJSGlobalProxy);
        result = invoke.invoke(
            i_isolate,
            maybe_proxy,
            proxy_template,
            extensions,
            context_snapshot_index,
            embedder_fields_deserializer,
            microtask_queue,
        );
        // Restore the access check info and interceptors on the global template.
        if !maybe_global_template.is_empty() {
            // DCHECK(!global_constructor.is_null());
            // DCHECK(!proxy_constructor.is_null());
            FunctionTemplateInfo::set_access_check_info(
                i_isolate,
                global_constructor,
                direct_handle_tagged(proxy_constructor.get_access_check_info(), i_isolate),
            );
            global_constructor.set_needs_access_check(proxy_constructor.needs_access_check());
        }
    }
    // Leave V8.

    result
}

pub unsafe fn create_environment_native_context(
    i_isolate: Ptr<Isolate>,
    extensions: Ptr<ExtensionConfiguration>,
    maybe_global_template: MaybeLocal<ObjectTemplate>,
    maybe_global_proxy: MaybeLocal<Value>,
    context_snapshot_index: usize,
    embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    microtask_queue: Ptr<MicrotaskQueue>,
) -> DirectHandle<NativeContext> {
    let result: DirectHandle<NativeContext>;
    {
        // Do some part of the EnterV8Scope, but without a context yet.
        // DCHECK_IMPLIES(i::v8_flags.strict_termination_checks, !i_isolate->is_execution_terminating());
        let _vm_state = rt::scoped(VMState::<{ StateTag::OTHER as u16 }>::new(i_isolate));
        let mut proxy_template = Local::<ObjectTemplate>::new();
        let mut proxy_constructor = <DirectHandle<FunctionTemplateInfo>>::new();
        let mut global_constructor = <DirectHandle<FunctionTemplateInfo>>::new();
        if !maybe_global_template.is_empty() {
            let global_template = maybe_global_template.to_local_checked();
            // Make sure that the global_template has a constructor.
            global_constructor = ensure_constructor(i_isolate, global_template.deref());
            // Create a fresh template for the global proxy object.
            proxy_template = ObjectTemplate::make(i_isolate.cast(), Local::new());
            proxy_constructor = ensure_constructor(i_isolate, proxy_template.deref());
            // Set the global template to be the prototype template of
            // global proxy template.
            FunctionTemplateInfo::set_prototype_template(
                i_isolate,
                proxy_constructor,
                DirectHandleUndefinedUnionObjectTemplateInfo::from_direct_handle_object_template_info(
                    Utils::open_direct_handle_object_template(global_template.deref()),
                ),
            );
            proxy_template.set_internal_field_count(global_template.internal_field_count());
            // Migrate security handlers from global_template to
            // proxy_template.  Temporarily removing access check
            // information from the global template.
            if !is_undefined(global_constructor.get_access_check_info().base) {
                FunctionTemplateInfo::set_access_check_info(
                    i_isolate,
                    proxy_constructor,
                    direct_handle_tagged(global_constructor.get_access_check_info(), i_isolate),
                );
                proxy_constructor.set_needs_access_check(global_constructor.needs_access_check());
                global_constructor.set_needs_access_check(false);
                FunctionTemplateInfo::set_access_check_info(
                    i_isolate,
                    global_constructor,
                    DirectHandleUndefinedUnionAccessCheckInfo::from_handle_undefined(
                        i_isolate.factory().undefined_value(),
                    ),
                );
            }
            // We don't need to silence named/indexed interceptors since we skip
            // them when we transfer properties from the snapshotted global object
            // to the new global object. See Genesis::transfer_named_properties(..).
        }
        let mut maybe_proxy = MaybeDirectHandle::<JSGlobalProxy>::new();
        if !maybe_global_proxy.is_empty() {
            maybe_proxy =
                MaybeDirectHandle::from_direct_handle(cast::<JSGlobalProxy, Object, _, DirectHandle<JSGlobalProxy>>(
                    Utils::open_direct_handle_data(maybe_global_proxy.to_local_checked().deref().cast()),
                ));
        }
        // Create the environment.
        let invoke = rt::room!(InvokeBootstrapperNativeContext);
        result = invoke.invoke(
            i_isolate,
            maybe_proxy,
            proxy_template,
            extensions,
            context_snapshot_index,
            embedder_fields_deserializer,
            microtask_queue,
        );
        // Restore the access check info and interceptors on the global template.
        if !maybe_global_template.is_empty() {
            // DCHECK(!global_constructor.is_null());
            // DCHECK(!proxy_constructor.is_null());
            FunctionTemplateInfo::set_access_check_info(
                i_isolate,
                global_constructor,
                direct_handle_tagged(proxy_constructor.get_access_check_info(), i_isolate),
            );
            global_constructor.set_needs_access_check(proxy_constructor.needs_access_check());
        }
    }
    // Leave V8.

    result
}

pub unsafe fn new_context(
    external_isolate: Ptr<v8_isolate::Isolate>,
    mut extensions: Ptr<ExtensionConfiguration>,
    global_template: MaybeLocal<ObjectTemplate>,
    global_object: MaybeLocal<Value>,
    context_snapshot_index: usize,
    embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    microtask_queue: Ptr<MicrotaskQueue>,
) -> Local<Context> {
    let i_isolate = external_isolate.cast::<Isolate>();
    // TODO(jkummerow): This is for crbug.com/713699. Remove it if it doesn't
    // fail.
    // Sanity-check that the isolate is initialized and usable.
    check!(
        is_code_heap_object(i_isolate.builtins().code(builtin::Illegal).base),
        c"IsCode(i_isolate->builtins()->code(i::Builtin::kIllegal))"
    );
    rt::scoped!(HandleScope, scope = HandleScope::new(i_isolate));
    let mut no_extensions = ExtensionConfiguration::new();
    if extensions.is_null() {
        extensions = no_extensions.p();
    }
    let env = create_environment_native_context(
        i_isolate,
        extensions,
        global_template,
        global_object,
        context_snapshot_index,
        embedder_fields_deserializer,
        microtask_queue,
    );
    if env.is_null() {
        return Local::new();
    }
    Utils::to_local_native_context(scope.close_and_escape_direct_handle::<_, _, Tagged<NativeContext>>(env))
}

impl Context {
    /// Creates a new context and returns a handle to the newly allocated
    /// context.
    ///
    /// \param isolate The isolate in which to create the context.
    ///
    /// \param extensions An optional extension configuration containing
    /// the extensions to be installed in the newly created context.
    ///
    /// \param global_template An optional object template from which the
    /// global object for the newly created context will be created.
    ///
    /// \param global_object An optional global object to be reused for
    /// the newly created context. This global object must have been
    /// created by a previous call to Context::New with the same global
    /// template. The state of the global object will be completely reset
    /// and only object identify will remain.
    ///
    /// \param internal_fields_deserializer An optional callback used
    /// to deserialize fields set by
    /// v8::Object::set_aligned_pointer_in_internal_field() in wrapper objects
    /// from the default context snapshot. It should match the
    /// SerializeInternalFieldsCallback() used by
    /// v8::SnapshotCreator::set_default_context() when the default context
    /// snapshot is created. It does not need to be configured if the default
    /// context snapshot contains no wrapper objects with pointer internal
    /// fields, or if no custom startup snapshot is configured
    /// in the v8::CreateParams used to create the isolate.
    ///
    /// \param microtask_queue An optional microtask queue used to manage
    /// the microtasks created in this context. If not set the per-isolate
    /// default microtask queue would be used.
    ///
    /// \param context_data_deserializer An optional callback used
    /// to deserialize embedder data set by
    /// v8::Context::set_aligned_pointer_in_embedder_data() in the default
    /// context from the default context snapshot. It does not need to be
    /// configured if the default context snapshot contains no pointer embedder
    /// data, or if no custom startup snapshot is configured in the
    /// v8::CreateParams used to create the isolate.
    ///
    /// \param api_wrapper_deserializer An optional callback used to deserialize
    /// API wrapper objects that was initially set with v8::Object::Wrap() and then
    /// serialized using SerializeAPIWrapperCallback.
    pub unsafe fn make(
        external_isolate: Ptr<v8_isolate::Isolate>,
        extensions: Ptr<ExtensionConfiguration>,
        global_template: MaybeLocal<ObjectTemplate>,
        global_object: MaybeLocal<Value>,
        internal_fields_deserializer: DeserializeInternalFieldsCallback,
        microtask_queue: Ptr<MicrotaskQueue>,
        context_callback_deserializer: DeserializeContextDataCallback,
        api_wrapper_deserializer: DeserializeAPIWrapperCallback,
    ) -> Local<Self> {
        new_context(
            external_isolate,
            extensions,
            global_template,
            global_object,
            0,
            DeserializeEmbedderFieldsCallback::new(
                internal_fields_deserializer,
                context_callback_deserializer,
                api_wrapper_deserializer,
            ),
            microtask_queue,
        )
    }

    /// Create a new context from a (non-default) context snapshot. There
    /// is no way to provide a global object template since we do not create
    /// a new global object from template, but we can reuse a global object.
    ///
    /// \param isolate See v8::Context::New().
    ///
    /// \param context_snapshot_index The index of the context snapshot to
    /// deserialize from. Use v8::Context::New() for the default snapshot.
    ///
    /// \param internal_fields_deserializer An optional callback used
    /// to deserialize fields set by
    /// v8::Object::set_aligned_pointer_in_internal_field() in wrapper objects
    /// from the default context snapshot. It does not need to be
    /// configured if there are no wrapper objects with no internal
    /// pointer fields in the default context snapshot or if no startup
    /// snapshot is configured when the isolate is created.
    ///
    /// \param extensions See v8::Context::New().
    ///
    /// \param global_object See v8::Context::New().
    ///
    /// \param internal_fields_deserializer Similar to
    /// internal_fields_deserializer in v8::Context::New() but applies to
    /// the context specified by the context_snapshot_index.
    ///
    /// \param microtask_queue  See v8::Context::New().
    ///
    /// \param context_data_deserializer  Similar to
    /// context_data_deserializer in v8::Context::New() but applies to
    /// the context specified by the context_snapshot_index.
    ///
    /// \param api_wrapper_deserializer Similar to api_wrapper_deserializer in
    /// v8::Context::New() but applies to the context specified by the
    /// context_snapshot_index.
    pub unsafe fn from_snapshot(
        external_isolate: Ptr<v8_isolate::Isolate>,
        context_snapshot_index: usize,
        internal_fields_deserializer: DeserializeInternalFieldsCallback,
        extensions: Ptr<ExtensionConfiguration>,
        global_object: MaybeLocal<Value>,
        microtask_queue: Ptr<MicrotaskQueue>,
        context_callback_deserializer: DeserializeContextDataCallback,
        api_wrapper_deserializer: DeserializeAPIWrapperCallback,
    ) -> MaybeLocal<Self> {
        let index_including_default_context = context_snapshot_index.wrapping_add(1);
        if !Snapshot::has_context_snapshot(external_isolate.cast(), index_including_default_context) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(new_context(
            external_isolate,
            extensions,
            MaybeLocal::new(),
            global_object,
            index_including_default_context,
            DeserializeEmbedderFieldsCallback::new(
                internal_fields_deserializer,
                context_callback_deserializer,
                api_wrapper_deserializer,
            ),
            microtask_queue,
        ))
    }

    /// Returns an global object that isn't backed by an actual context.
    ///
    /// The global template needs to have access checks with handlers installed.
    /// If an existing global object is passed in, the global object is detached
    /// from its context.
    ///
    /// Note that this is different from a detached context where all accesses to
    /// the global proxy will fail. Instead, the access check handlers are invoked.
    ///
    /// It is also not possible to detach an object returned by this method.
    /// Instead, the access check handlers need to return nothing to achieve the
    /// same effect.
    ///
    /// It is possible, however, to create a new context from the global object
    /// returned by this method.
    pub unsafe fn new_remote_context(
        external_isolate: Ptr<v8_isolate::Isolate>,
        global_template: Local<ObjectTemplate>,
        global_object: MaybeLocal<Value>,
    ) -> MaybeLocal<v8_object::Object> {
        let i_isolate = external_isolate.cast::<Isolate>();
        rt::scoped!(HandleScope, scope = HandleScope::new(i_isolate));
        let global_constructor = ensure_constructor(i_isolate, global_template.deref());
        Utils::api_check(
            global_constructor.needs_access_check(),
            c"v8::Context::NewRemoteContext".p(),
            c"Global template needs to have access checks enabled".p(),
        );
        let access_check_info = <DirectHandle<AccessCheckInfo>>::with_object(
            cast::<AccessCheckInfo, Union<Undefined, AccessCheckInfo>, _, Tagged<AccessCheckInfo>>(
                global_constructor.get_access_check_info(),
            ),
            i_isolate,
        );
        Utils::api_check(
            access_check_info.named_interceptor().base.base.ne(TaggedObject::new().base),
            c"v8::Context::NewRemoteContext".p(),
            c"Global template needs to have access check handlers".p(),
        );
        let global_proxy =
            <DirectHandle<JSObject>>::from_direct_handle_js_global_proxy(create_environment_js_global_proxy(
                i_isolate,
                Ptr::null(),
                MaybeLocal::from_local(global_template),
                global_object,
                0,
                DeserializeEmbedderFieldsCallback::new(
                    DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                    DeserializeContextDataCallback::new(None, Ptr::null()),
                    DeserializeAPIWrapperCallback::new(None, Ptr::null()),
                ),
                Ptr::null(),
            ));
        if global_proxy.is_null() {
            if i_isolate.has_exception() {
                i_isolate.clear_exception();
            }
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_js_object(
            scope.close_and_escape_direct_handle::<_, _, Tagged<JSObject>>(global_proxy),
        ))
    }

    /// Sets the security token for the context.  To access an object in
    /// another context, the security tokens must match.
    pub unsafe fn set_security_token(&self, token: Local<Value>) {
        let env = Utils::open_direct_handle_context(self.p());
        let token_handle = Utils::open_direct_handle_data(token.deref().cast());
        env.set_security_token(token_handle.deref_object());
    }

    /// Restores the security token to the default value.
    pub unsafe fn use_default_security_token(&self) {
        let env = Utils::open_direct_handle_context(self.p());
        env.set_security_token(TaggedObject::from_tagged_impl(env.global_object().base.base));
    }

    /// Returns the security token of this context.
    pub unsafe fn get_security_token(&self) -> Local<Value> {
        let env = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        let security_token = env.security_token();
        Utils::to_local_object(direct_handle_tagged(security_token, i_isolate))
    }
}

pub unsafe fn may_contain_objects_to_freeze(obj_type: InstanceType) -> bool {
    if instance_type::is_string(obj_type) {
        return false;
    }
    // SharedFunctionInfo is cross-context so it shouldn't be frozen.
    if is_shared_function_info(obj_type) {
        return false;
    }
    // All TemplateInfo objects are cross-context so they shouldn't be frozen.
    if instance_type::is_template_info(obj_type) {
        return false;
    }
    true
}

// DCHECK(i::InstanceTypeChecker::is_js_receiver(obj_type));
pub unsafe fn requires_embedder_support_to_freeze(obj_type: InstanceType) -> bool {
    is_js_api_object(obj_type)
        || instance_type::is_js_external_object(obj_type)
        || is_jsapi_object_with_embedder_slots(obj_type)
        || instance_type::is_cpp_heap_external_object(obj_type)
}

pub unsafe fn is_js_receiver_safe_to_freeze(obj_type: InstanceType) -> bool {
    rt::dcheck!(instance_type::is_js_receiver(obj_type));
    match obj_type {
        // Function types
        // Prototype Types
        //
        instance_types::JS_OBJECT_TYPE
        | instance_types::JS_GLOBAL_OBJECT_TYPE
        | instance_types::JS_GLOBAL_PROXY_TYPE
        | instance_types::JS_PRIMITIVE_WRAPPER_TYPE
        | instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE
        | instance_types::JS_FUNCTION_TYPE
        | instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::JS_ARRAY_CONSTRUCTOR_TYPE
        | instance_types::JS_PROMISE_CONSTRUCTOR_TYPE
        | instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE
        | instance_types::JS_CLASS_CONSTRUCTOR_TYPE
        | instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
        | instance_types::JS_ITERATOR_PROTOTYPE_TYPE
        | instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE
        | instance_types::JS_OBJECT_PROTOTYPE_TYPE
        | instance_types::JS_PROMISE_PROTOTYPE_TYPE
        | instance_types::JS_REG_EXP_PROTOTYPE_TYPE
        | instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE
        | instance_types::JS_SET_PROTOTYPE_TYPE
        | instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE
        | instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE
        | instance_types::JS_ARRAY_TYPE => true,
        instance_types::WASM_ARRAY_TYPE
        | instance_types::WASM_CUSTOM_MAP_TYPE
        | instance_types::WASM_STRUCT_TYPE
        | instance_types::WASM_TAG_OBJECT_TYPE
        | instance_types::JS_PROXY_TYPE => true,
        // These types are known not to freeze.
        instance_types::JS_MAP_KEY_ITERATOR_TYPE
        | instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE
        | instance_types::JS_MAP_VALUE_ITERATOR_TYPE
        | instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE
        | instance_types::JS_SET_VALUE_ITERATOR_TYPE
        | instance_types::JS_GENERATOR_OBJECT_TYPE
        | instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE
        | instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE
        | instance_types::JS_ARRAY_ITERATOR_TYPE => false,
        _ => {
            // TODO(behamilton): Handle any types that fall through here.
            false
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorDeepFreezer {
    pub base: ObjectVisitor,
    pub isolate: Ptr<Isolate>,
    pub delegate: Ptr<DeepFreezeDelegate>,
    pub done_list: UnorderedSetObject,
    pub objects_to_freeze: DirectHandleVector<JSReceiver>,
    pub lazy_accessor_pairs_to_freeze: DirectHandleVector<struct_::AccessorPair>,
    pub error: optional_3<ObjectVisitorDeepFreezerErrorInfo>,
}

rt::derives!(ObjectVisitorDeepFreezer, base: ObjectVisitor);

impl ObjectVisitorDeepFreezer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OBJECT_VISITOR_DEEP_FREEZER_VTABLE));
        self.lazy_accessor_pairs_to_freeze.destroy();
        self.objects_to_freeze.destroy();
        self.done_list.destroy();
        ObjectVisitor::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorDeepFreezerErrorInfo {
    pub msg_id: MessageTemplate,
    pub name: DirectHandle<String>,
}

impl ObjectVisitorDeepFreezer {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, delegate: Ptr<DeepFreezeDelegate>) {
        *self.p().cast::<ObjectVisitor>().m() = ObjectVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(OBJECT_VISITOR_DEEP_FREEZER_VTABLE));
        self.m().isolate = isolate;
        self.m().delegate = delegate;
        self.m().done_list = UnorderedSetObject::new();
        self.m().objects_to_freeze = <DirectHandleVector<JSReceiver>>::new(isolate);
        self.m().lazy_accessor_pairs_to_freeze = <DirectHandleVector<struct_::AccessorPair>>::new(isolate);
        self.m().error = optional_3::<ObjectVisitorDeepFreezerErrorInfo>::new();
    }

    #[inline]
    pub unsafe fn deep_freeze(&self, context: DirectHandle<contexts::Context>) -> bool {
        let mut success = self.visit_object(cast::<HeapObject, contexts::Context, _, _>(context.deref()));
        if success {
            success = self.instantiate_and_visit_lazy_accessor_pairs();
        }
        // DCHECK_EQ(success, !error.has_value());
        if !success {
            let isolate = self.isolate;
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_string_direct_handle(
                            self.error.arrow_mut_2().msg_id,
                            self.error.arrow_mut_2().name,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return false;
        }
        let begin = self.objects_to_freeze.begin();
        let end = self.objects_to_freeze.end();
        while !begin.eq(end.p()) {
            let obj = begin.deref();
            if JSReceiver::set_integrity_level(self.isolate, *obj, FROZEN, ShouldThrow::ThrowOnError).is_empty() {
                rt::dcheck!(self.isolate.has_exception());
                return false;
            }
            begin.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visit_pointers_impl_compressed_object_slot(start, end);
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        self.visit_pointers_impl_compressed_maybe_object_slot(start, end);
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) { self.visit_pointer(host, host.map_slot()); }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {}

    #[inline]
    pub unsafe fn visit_custom_weak_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
    }

    #[inline]
    pub unsafe fn visit_pointers_impl_compressed_maybe_object_slot(
        &self,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut current = start;
        while current.lt(end.base) {
            let object = current.load_with_cage_base(PtrComprCageBase::from_isolate(self.isolate));
            let mut heap_object = TaggedHeapObject::new();
            if object.get_heap_object_if_strong_weak(heap_object.p()) {
                if !self.visit_object(heap_object) {
                    return;
                }
            }
            current.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_impl_compressed_object_slot(
        &self,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut current = start;
        while current.lt(end.base) {
            let object = current.load_with_cage_base(PtrComprCageBase::from_isolate(self.isolate));
            let mut heap_object = TaggedHeapObject::new();
            if object.get_heap_object_if_strong_strong(heap_object.p()) {
                if !self.visit_object(heap_object) {
                    return;
                }
            }
            current.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn freeze_embedder_object_and_visit_children(&self, obj: DirectHandle<JSObject>) -> bool {
        rt::dcheck!(!self.delegate.is_null());
        rt::scoped!(
            LocalVector<v8_object::Object>,
            children = LocalVector::<v8_object::Object>::new(self.isolate.cast())
        );
        if !self.delegate.freeze_embedder_object_and_get_children(Utils::to_local_js_object(obj), children.p()) {
            return false;
        }
        let begin = children.begin();
        let end = children.end();
        while !begin.eq(end.p()) {
            let child = *begin.deref();
            if !self.visit_object(Utils::open_direct_handle::<_, JSReceiver, Handle_2<JSReceiver>>(child).deref().base)
            {
                return false;
            }
            begin.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn visit_object(&self, obj: TaggedHeapObject) -> bool {
        rt::dcheck!(!obj.is_null());
        if self.error.base.has_value_2() {
            return false;
        }
        let no_gc = DisallowGarbageCollection::new();
        if is_inaccessible(obj) {
            return true;
        }
        let obj_type = obj.map().instance_type();
        // Skip common types that can't contain items to freeze.
        if !may_contain_objects_to_freeze(obj_type) {
            return true;
        }
        if !self.done_list.insert(Ptr::to(&mut TaggedObject::from_tagged_impl(obj.base))).second {
            // If we couldn't insert (because it is already in the set) then we're
            // done.
            return true;
        }
        if is_accessor_pair(obj_type) {
            // For AccessorPairs we need to ensure that the functions they point to
            // have been instantiated into actual JavaScript objects that can be
            // frozen. If they haven't then we need to save them to instantiate
            // (and recurse) before freezing.
            let accessor_pair = cast::<struct_::AccessorPair, HeapObject, _, Tagged<struct_::AccessorPair>>(obj);
            if is_function_template_info(accessor_pair.getter()) || is_function_template_info(accessor_pair.setter()) {
                let lazy_accessor_pair =
                    <DirectHandle<struct_::AccessorPair>>::with_object(accessor_pair, self.isolate);
                self.lazy_accessor_pairs_to_freeze.push_back(lazy_accessor_pair);
            }
        } else if instance_type::is_context(obj_type) {
            // For contexts we need to ensure that all accessible locals are const.
            // If not they could be replaced to bypass freezing.
            let scope_info = cast::<contexts::Context, HeapObject, _, Tagged<contexts::Context>>(obj).scope_info();
            let range = ScopeInfo::iterate_local_names_tagged(scope_info, no_gc);
            let begin = range.begin();
            let end = range.end();
            while ne(begin, end) {
                let it = begin.deref();
                if !is_immutable_lexical_variable_mode(scope_info.context_local_mode(it.index())) {
                    // DCHECK(!error.has_value());
                    self.error.assign_value_2::<ObjectVisitorDeepFreezerErrorInfo>(ObjectVisitorDeepFreezerErrorInfo {
                        msg_id: MessageTemplate::CannotDeepFreezeValue,
                        name: direct_handle_tagged(it.name(), self.isolate),
                    });
                    return false;
                }
                begin.inc();
            }
        } else if instance_type::is_js_receiver(obj_type) {
            let receiver = <DirectHandle<JSReceiver>>::with_object(
                cast::<JSReceiver, HeapObject, _, Tagged<JSReceiver>>(obj),
                self.isolate,
            );
            if requires_embedder_support_to_freeze(obj_type) {
                let js_obj = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(receiver);
                // External objects don't have slots but still need to be processed by
                // the embedder.
                if instance_type::is_js_external_object(obj_type) || js_obj.get_embedder_field_count() > 0 {
                    if self.delegate.is_null() {
                        // DCHECK(!error.has_value());
                        self.error.assign_value_2::<ObjectVisitorDeepFreezerErrorInfo>(
                            ObjectVisitorDeepFreezerErrorInfo {
                                msg_id: MessageTemplate::CannotDeepFreezeObject,
                                name: direct_handle_tagged(receiver.class_name(), self.isolate),
                            },
                        );
                        return false;
                    }
                    // Handle embedder specific types and any v8 children it wants to
                    // freeze.
                    if !self.freeze_embedder_object_and_visit_children(js_obj) {
                        return false;
                    }
                    // DCHECK_EQ(js_obj->get_embedder_field_count(), 0);
                }
            } else if !is_js_receiver_safe_to_freeze(obj_type) {
                // DCHECK(!error.has_value());
                self.error.assign_value_2::<ObjectVisitorDeepFreezerErrorInfo>(ObjectVisitorDeepFreezerErrorInfo {
                    msg_id: MessageTemplate::CannotDeepFreezeObject,
                    name: direct_handle_tagged(receiver.class_name(), self.isolate),
                });
                return false;
            }
            // Save this to freeze after we are done. Freezing triggers garbage
            // collection which doesn't work well with this visitor pattern, so we
            // delay it until after.
            self.objects_to_freeze.push_back(receiver);
            // DCHECK(!i::InstanceTypeChecker::IsAccessorPair(obj_type));
            // DCHECK(!i::InstanceTypeChecker::IsContext(obj_type));
            // DCHECK(!i::InstanceTypeChecker::is_js_receiver(obj_type));
        }
        // DCHECK(!error.has_value());
        visit_object(self.isolate, obj, self.p().cast());
        // Iterate sets error on failure. We should propagate errors.
        !self.error.base.has_value_2()
    }

    #[inline]
    pub unsafe fn instantiate_and_visit_lazy_accessor_pairs(&self) -> bool {
        let native_context = <DirectHandle<NativeContext>>::from_handle(self.isolate.native_context());
        rt::scoped!(
            DirectHandleVector<struct_::AccessorPair>,
            lazy_accessor_pairs_to_freeze = <DirectHandleVector<struct_::AccessorPair>>::new(self.isolate)
        );
        swap_mut_accessor_pair(lazy_accessor_pairs_to_freeze.p(), self.lazy_accessor_pairs_to_freeze.p());
        let begin = lazy_accessor_pairs_to_freeze.begin();
        let end = lazy_accessor_pairs_to_freeze.end();
        while !begin.eq(end.p()) {
            let accessor_pair = begin.deref();
            struct_::AccessorPair::get_component(
                self.isolate,
                native_context,
                *accessor_pair,
                AccessorComponent::ACCESSOR_GETTER,
            );
            struct_::AccessorPair::get_component(
                self.isolate,
                native_context,
                *accessor_pair,
                AccessorComponent::ACCESSOR_SETTER,
            );
            self.visit_object((*accessor_pair).deref().base);
            begin.inc();
        }
        // Ensure no new lazy accessor pairs were discovered.
        check_eq_3!(self.lazy_accessor_pairs_to_freeze.size(), 0, c"lazy_accessor_pairs_to_freeze_.size() == 0");
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorDeepFreezerVtable {
    pub destroy: unsafe fn(*mut ObjectVisitorDeepFreezer),
    pub delete: unsafe fn(*mut ObjectVisitorDeepFreezer),
    pub visit_pointers: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut ObjectVisitorDeepFreezer, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut ObjectVisitorDeepFreezer, usize),
}

impl rt::Destroy for ObjectVisitorDeepFreezer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectVisitorDeepFreezer) { ObjectVisitorDeepFreezer::destroy(&*this) }
}

pub static OBJECT_VISITOR_DEEP_FREEZER_VTABLE: rt::Const<(rt::VTable<ObjectVisitorDeepFreezerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectVisitorDeepFreezerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers_compressed_maybe_object_slot(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                (*p0).visit_custom_weak_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        },
    },));

impl Context {
    /// Attempts to recursively freeze all objects reachable from this context.
    /// Some objects (generators, iterators, non-const closures) can not be frozen
    /// and will cause this method to throw an error. An optional delegate can be
    /// provided to help freeze embedder-specific objects.
    ///
    /// Freezing occurs in two steps:
    /// 1. "Marking" where we iterate through all objects reachable by this
    ///   context, accumulating a list of objects that need to be frozen and
    ///   looking for objects that can't be frozen. This step is separated because
    ///   it is more efficient when we can assume there is no garbage collection.
    /// 2. "Freezing" where we go through the list of objects and freezing them.
    ///   This effectively requires copying them so it may trigger garbage
    ///   collection.
    pub unsafe fn deep_freeze(&self, delegate: Ptr<DeepFreezeDelegate>) -> MaybeVoid {
        let env = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        // TODO(behamilton): Incorporate compatibility improvements similar to NodeJS:
        // https://github.com/nodejs/node/blob/main/lib/internal/freeze_intrinsics.js
        // These need to be done before freezing.

        let context = Utils::to_local_native_context(env);
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Context_DeepFreeze
            )
        );
        rt::object!(vfreezer = ObjectVisitorDeepFreezer::construct(i_isolate, delegate));
        if !vfreezer.deep_freeze(DirectHandle::from_direct_handle_native_context(env)) {
            return MaybeVoid::new();
        }
        just_void()
    }

    /// Returns the microtask queue associated with a current context.
    pub unsafe fn get_microtask_queue(&self) -> Ptr<MicrotaskQueue> {
        let env = Utils::open_direct_handle_context(self.p());
        Utils::api_check(
            is_native_context_heap_object(env.deref().base),
            c"v8::Context::GetMicrotaskQueue".p(),
            c"Must be called on a native context".p(),
        );
        env.microtask_queue().cast()
    }

    /// Sets the microtask queue associated with the current context.
    pub unsafe fn set_microtask_queue(&self, queue: Ptr<MicrotaskQueue>) {
        let context = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        Utils::api_check(
            is_native_context_heap_object(context.deref().base),
            c"v8::Context::SetMicrotaskQueue".p(),
            c"Must be called on a native context".p(),
        );
        let impl_ = i_isolate.handle_scope_implementer();
        Utils::api_check(
            !context.microtask_queue().is_running_microtasks(),
            c"v8::Context::SetMicrotaskQueue".p(),
            c"Must not be running microtasks".p(),
        );
        Utils::api_check(
            context.microtask_queue().get_microtasks_scope_depth() == 0,
            c"v8::Context::SetMicrotaskQueue".p(),
            c"Must not have microtask scope pushed".p(),
        );
        Utils::api_check(
            impl_.entered_context_count() == 0,
            c"v8::Context::SetMicrotaskQueue()".p(),
            c"Cannot set Microtask Queue with an entered context".p(),
        );
        let mq = queue.cast::<microtask_queue::MicrotaskQueue>();
        context.set_microtask_queue(IsolateForPointerCompression::new(i_isolate), mq);
        // Invalidate the enqueue_microtask cache if it references this context.
        if i_isolate.current_microtask_native_context().eq(context.deref().base.base) {
            i_isolate.set_current_microtask_native_context(TaggedObject::from_tagged_impl(Smi::zero().base));
        }
    }

    /// Returns the global proxy object.
    ///
    /// Global proxy object is a thin wrapper whose prototype points to actual
    /// context's global object with the properties like Object, etc. This is done
    /// that way for security reasons (for more details see
    /// https://wiki.mozilla.org/Gecko:SplitWindow).
    ///
    /// Please note that changes to global proxy object prototype most probably
    /// would break VM---v8 expects only global object as a prototype of global
    /// proxy object.
    pub unsafe fn global(&self) -> Local<v8_object::Object> {
        let context = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        let global =
            <DirectHandle<JSObject>>::with_object(<Tagged<JSObject>>::from_tagged(context.global_proxy()), i_isolate);
        Utils::to_local_js_object(global)
    }

    /// Detaches the global object from its context before
    /// the global object can be reused to create a new context.
    pub unsafe fn detach_global(&self) {
        let context = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        i_isolate.detach_global(context);
    }

    /// Gets the binding object used by V8 extras. Extra natives get a reference
    /// to this object and can use it to "export" functionality by adding
    /// properties. Extra natives can also "import" functionality by accessing
    /// properties added by the embedder using the V8 API.
    pub unsafe fn get_extras_binding_object(&self) -> Local<v8_object::Object> {
        let context = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        Utils::to_local_js_object(direct_handle_tagged(context.extras_binding_object(), i_isolate))
    }

    /// Control whether code generation from strings is allowed. Calling
    /// this method with false will disable 'eval' and the 'Function'
    /// constructor for code running in this context. If 'eval' or the
    /// 'Function' constructor are used an exception will be thrown.
    ///
    /// If code generation from strings is not allowed the
    /// V8::ModifyCodeGenerationFromStringsCallback callback will be invoked if
    /// set before blocking the call to 'eval' or the 'Function'
    /// constructor. If that callback returns true, the call will be
    /// allowed, otherwise an exception will be thrown. If no callback is
    /// set an exception will be thrown.
    pub unsafe fn allow_code_generation_from_strings(&self, allow: bool) {
        let context = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        context.set_allow_code_gen_from_strings(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(i_isolate).boolean_value(allow).base.base.base,
        ));
    }

    /// Returns true if code generation from strings is allowed for the context.
    /// For more details see allow_code_generation_from_strings(bool) documentation.
    pub unsafe fn is_code_generation_from_strings_allowed(&self) -> bool {
        let context = Utils::open_direct_handle_context(self.p());
        !is_false_object(context.allow_code_gen_from_strings())
    }

    /// Sets the error description for the exception that is thrown when
    /// code generation from strings is not allowed and 'eval' or the 'Function'
    /// constructor are called.
    pub unsafe fn set_error_message_for_code_generation_from_strings(&self, error: Local<v8_primitive::String>) {
        let context = Utils::open_direct_handle_context(self.p());
        let error_handle = Utils::open_direct_handle_string(error.deref());
        context.set_error_message_for_code_gen_from_strings(TaggedObject::from_tagged_impl(
            error_handle.deref().base.base,
        ));
    }

    /// Sets the error description for the exception that is thrown when
    /// wasm code generation is not allowed.
    pub unsafe fn set_error_message_for_wasm_code_generation(&self, error: Local<v8_primitive::String>) {
        let context = Utils::open_direct_handle_context(self.p());
        let error_handle = Utils::open_direct_handle_string(error.deref());
        context.set_error_message_for_wasm_code_gen(TaggedObject::from_tagged_impl(error_handle.deref().base.base));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_abort_script_execution(&self, callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize)>) {
        let context = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        if callback.is_none() {
            context.set_script_execution_callback(TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base,
            ));
        } else {
            let foreign = from_c_data::<{ API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG }, *mut v8_isolate::Isolate>(
                i_isolate, callback,
            );
            context.set_script_execution_callback(foreign.deref().base);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_temporal_host_system_utc_epoch_nanoseconds_callback(
        &self,
        callback: Option<unsafe fn(usize) -> isize>,
    ) {
        let context = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        if callback.is_none() {
            context.set_temporal_get_epoch_nanoseconds_callback(TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base,
            ));
        } else {
            let foreign = from_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(i_isolate, callback);
            context.set_temporal_get_epoch_nanoseconds_callback(foreign.deref().base);
        }
    }

    /// Set or clear hooks to be invoked for promise lifecycle operations.
    /// To clear a hook, set it to an empty v8::Function. Each function will
    /// receive the observed promise as the first argument. If a chaining
    /// operation is used on a promise, the init will additionally receive
    /// the parent promise as the second argument.
    pub unsafe fn set_promise_hooks(
        &self,
        init_hook: Local<Function>,
        before_hook: Local<Function>,
        after_hook: Local<Function>,
        resolve_hook: Local<Function>,
    ) {
        Utils::api_check(
            false,
            c"v8::Context::SetPromiseHook".p(),
            c"V8 was compiled without JavaScript Promise hooks".p(),
        );
    }

    pub unsafe fn has_template_literal_object(&self, object: Local<Value>) -> bool {
        let i_object = Utils::open_direct_handle_data(object.deref().cast()).deref_object();
        if !is_js_array(i_object) {
            return false;
        }
        Utils::open_direct_handle_context(self.p()).native_context().has_template_literal_object(cast::<
            JSArray,
            Object,
            _,
            _,
        >(i_object))
    }
}

impl Recorder {
    /// Return the context with the given id or an empty handle if the context
    /// was already garbage collected.
    pub unsafe fn get_context(v8_isolate: Ptr<v8_isolate::Isolate>, id: RecorderContextId) -> MaybeLocal<Context> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        i_isolate.get_context_from_recorder_context_id(id)
    }

    /// Return the unique id corresponding to the given context.
    pub unsafe fn get_context_id(context: Local<Context>) -> RecorderContextId {
        let i_context = Utils::open_direct_handle_context(context.deref());
        let i_isolate = Isolate::Current();
        i_isolate.get_or_register_recorder_context_id(direct_handle_tagged(i_context.native_context(), i_isolate))
    }
}

impl LongTaskStats {
    /// Returns durations of V8 work that happened since the last Reset().
    pub unsafe fn get(v8_isolate: Ptr<v8_isolate::Isolate>) -> Self {
        let i_isolate = v8_isolate.cast::<Isolate>();
        *i_isolate.get_current_long_task_stats()
    }
}

pub unsafe fn get_serialized_data_from_fixed_array(
    i_isolate: Ptr<Isolate>,
    list: Tagged<FixedArray>,
    index: usize,
) -> Ptr<usize> {
    let list_len = *Ptr::to(&mut list.ulength()).value_move();
    if index < list_len as usize {
        let uint_index = index as u32;
        let object = list.get(uint_index);
        if !is_the_hole_object(object) {
            list.set_the_hole(i_isolate, uint_index);
            // Shrink the list so that the last element is not the hole (unless it's
            // the first element, because we don't want to end up with a non-canonical
            // empty FixedArray).
            let mut last = list_len;
            while last > 0 && list.is_the_hole(i_isolate, last - 1) {
                last -= 1;
            }
            if last > 0 {
                list.right_trim(i_isolate, last);
            }
            return Handle::<Object>::with_object_object(object, i_isolate).repr();
        }
    }
    *VALUE_HELPER_EMPTY.p()
}

impl Context {
    pub unsafe fn get_data_from_snapshot_once(&self, index: usize) -> Ptr<usize> {
        let context = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        let list = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(context.serialized_objects());
        get_serialized_data_from_fixed_array(i_isolate, list, index)
    }
}

impl ObjectTemplate {
    /// Creates a new instance of this template.
    ///
    /// \param context The context in which the instance is created.
    pub unsafe fn new_instance(&self, context: Local<Context>) -> MaybeLocal<v8_object::Object> {
        rt::object!(
            api_scope =
                PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_ObjectTemplate_NewInstance)
        );
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_object_template(self.p());
        api_scope.escape_maybe_value::<MaybeHandle<JSObject>, v8_object::Object, Handle_2<JSObject>>(
            ApiNatives::instantiate_object(i_isolate, self_, DirectHandle::new()),
        )
    }

    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(
            is_object_template_info(obj.deref_object()),
            c"v8::ObjectTemplate::Cast".p(),
            c"Value is not an ObjectTemplate".p(),
        );
    }
}

impl DictionaryTemplate {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(
            is_dictionary_template_info(obj.deref_object()),
            c"v8::DictionaryTemplate::Cast".p(),
            c"Value is not an DictionaryTemplate".p(),
        );
    }
}

impl FunctionTemplate {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(
            is_function_template_info(obj.deref_object()),
            c"v8::FunctionTemplate::Cast".p(),
            c"Value is not a FunctionTemplate".p(),
        );
    }
}

impl Signature {
    pub unsafe fn check_cast(that: Ptr<Data>) {
        let obj = Utils::open_direct_handle_data(that);
        Utils::api_check(
            is_function_template_info(obj.deref_object()),
            c"v8::Signature::Cast".p(),
            c"Value is not a Signature".p(),
        );
    }
}

impl FunctionTemplate {
    /// Returns the unique function instance in the current execution context.
    pub unsafe fn get_function(&self, context: Local<Context>) -> MaybeLocal<Function> {
        rt::object!(
            api_scope =
                PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_FunctionTemplate_GetFunction)
        );
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_function_template(self.p());
        api_scope.escape_maybe_value::<MaybeHandle<JSFunction>, Function, Handle_2<JSFunction>>(
            ApiNatives::instantiate_function_native_context(
                i_isolate,
                DirectHandle::from_handle(i_isolate.native_context()),
                self_,
                MaybeDirectHandle::new(),
            ),
        )
    }

    /// Similar to Context::new_remote_context, this creates an instance that
    /// isn't backed by an actual object.
    ///
    /// The instance_template of this FunctionTemplate must have access checks with
    /// handlers installed.
    pub unsafe fn new_remote_instance(&self) -> MaybeLocal<v8_object::Object> {
        let i_isolate = Isolate::Current();
        rt::scoped!(HandleScope, scope = HandleScope::new(i_isolate));
        let constructor = ensure_constructor(i_isolate, self.instance_template().deref());
        Utils::api_check(
            constructor.needs_access_check(),
            c"v8::FunctionTemplate::NewRemoteInstance".p(),
            c"InstanceTemplate needs to have access checks enabled".p(),
        );
        let access_check_info = <DirectHandle<AccessCheckInfo>>::with_object(
            cast::<AccessCheckInfo, Union<Undefined, AccessCheckInfo>, _, Tagged<AccessCheckInfo>>(
                constructor.get_access_check_info(),
            ),
            i_isolate,
        );
        Utils::api_check(
            access_check_info.named_interceptor().base.base.ne(TaggedObject::new().base),
            c"v8::FunctionTemplate::NewRemoteInstance".p(),
            c"InstanceTemplate needs to have access check handlers".p(),
        );
        let mut object = <DirectHandle<JSObject>>::new();
        if !ApiNatives::instantiate_remote_object(Utils::open_direct_handle_object_template(
            self.instance_template().deref(),
        ))
        .to_handle_direct_handle(object.p())
        {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_js_object(
            scope.close_and_escape_direct_handle::<_, _, Tagged<JSObject>>(object),
        ))
    }

    /// Returns true if the given object is an instance of this function
    /// template.
    pub unsafe fn has_instance(&self, value: Local<Value>) -> bool {
        let self_ = Utils::open_direct_handle_function_template(self.p());
        let obj = Utils::open_direct_handle_data(value.deref().cast());
        if is_js_object(obj.deref_object()) && self_.is_template_for(cast::<JSObject, Object, _, _>(obj.deref_object()))
        {
            return true;
        }
        if is_js_global_proxy(obj.deref_object()) {
            let jsobj = cast::<JSGlobalProxy, Object, _, Tagged<JSGlobalProxy>>(obj.deref_object());
            if jsobj.is_detached() {
                return false;
            }
            // If it's a global proxy, then test with the global object. Note that the
            // inner global object may not necessarily be a JSGlobalObject.
            let iter = PrototypeIterator::new(Isolate::Current(), jsobj.map(), WhereToEnd::END_AT_NULL);
            // Non-detached global proxy should always have a prototype.
            rt::dcheck!(!iter.is_at_end());
            return self_.is_template_for(iter.get_current::<JSObject, Tagged<JSObject>>());
        }
        false
    }

    /// Returns true if the given value is an API object that was constructed by an
    /// instance of this function template (without checking for inheriting
    /// function templates).
    ///
    /// This is an experimental feature and may still change significantly.
    pub unsafe fn is_leaf_template_for_api_object(&self, value: Local<Value>) -> bool {
        let self_ = Utils::open_direct_handle_function_template(self.p());
        let object = Utils::open_direct_handle_data(value.deref().cast()).deref_object();
        self_.is_leaf_template_for_api_object(object)
    }
}

impl ObjectTemplate {
    /// Seal the object and mark it for promotion to read only space during
    /// context snapshot creation.
    ///
    /// This is an experimental feature and may still change significantly.
    pub unsafe fn seal_and_prepare_for_promotion_to_read_only(&self) {
        let self_ = Utils::open_direct_handle_object_template(self.p());
        let i_isolate = Isolate::Current();
        ObjectTemplateInfo::seal_and_prepare_for_promotion_to_read_only(i_isolate, self_);
    }
}

impl FunctionTemplate {
    /// Seal the object and mark it for promotion to read only space during
    /// context snapshot creation.
    ///
    /// This is an experimental feature and may still change significantly.
    pub unsafe fn seal_and_prepare_for_promotion_to_read_only(&self) {
        let self_ = Utils::open_direct_handle_function_template(self.p());
        let i_isolate = Isolate::Current();
        FunctionTemplateInfo::seal_and_prepare_for_promotion_to_read_only(i_isolate, self_);
    }
}

impl External {
    /// Creates a new External object.
    ///
    /// \param isolate The isolate for the external object.
    /// \param value The C++ pointer value.
    /// \param tag The type tag of the external pointer. If type tags are not used
    /// in the embedder, the default value `EXTERNAL_POINTER_TYPE_TAG_DEFAULT` can be
    /// used.
    /// \return The new External object.
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, value: Ptr<rt::c_void>, api_tag: u16) -> Local<Self> {
        // Nullptr is not allowed here because serialization/deserialization of
        // nullptr external api references is not possible as nullptr is used as an
        // external_references table terminator, see v8::SnapshotCreator()
        // constructors.
        rt::dcheck!(!value.is_null());
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let tag_value = FIRST_EXTERNAL_TYPE_TAG.wrapping_add(api_tag);
        Utils::api_check(
            tag_value as i32 <= LAST_EXTERNAL_TYPE_TAG as i32,
            c"v8::External::New".p(),
            c"The provided tag is outside the allowed range".p(),
        );
        let external = <DirectHandle<JSObject>>::from_handle(i_isolate.factory().new_external(
            value,
            tag_value,
            AllocationType::Young,
        ));
        Utils::external_to_local(external)
    }

    /// Returns the value of the external pointer.
    ///
    /// \param tag The type tag of the external pointer. If type tags are not used
    /// in the embedder, the default value `EXTERNAL_POINTER_TYPE_TAG_DEFAULT` can be
    /// used.
    /// \return The value of the external pointer.
    pub unsafe fn value(&self, api_tag: u16) -> Ptr<rt::c_void> {
        let isolate = get_current_isolate_for_sandbox();
        let tag_value = FIRST_EXTERNAL_TYPE_TAG.wrapping_add(api_tag);
        Utils::api_check(
            tag_value as i32 <= LAST_EXTERNAL_TYPE_TAG as i32,
            c"v8::External::Value".p(),
            c"The provided tag is outside the allowed range".p(),
        );
        cast::<JSExternalObject, Object, _, Tagged<JSExternalObject>>(
            Utils::open_direct_handle_external(self.p()).deref_object(),
        )
        .value(isolate, CppHeapPointerTagRange::new(tag_value))
    }
}

impl CppHeapExternal {
    pub unsafe fn new_impl(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        value: Ptr<rt::c_void>,
        tag: CppHeapPointerTag,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let external = <DirectHandle<CppHeapExternalObject>>::from_handle(
            i_isolate.factory().new_cpp_heap_external(AllocationType::Young),
        );
        Ptr::to(&mut CppHeapObjectWrapper::new(external.deref())).set_cpp_heap_wrappable(
            IsolateForPointerCompression::new(i_isolate),
            value,
            tag,
        );
        Utils::cpp_heap_external_to_local(external)
    }

    pub unsafe fn value_impl(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        tag_range: CppHeapPointerTagRange,
    ) -> Ptr<rt::c_void> {
        rt::dcheck!(tag_range.first <= tag_range.last);
        let self_ = Utils::open_direct_handle_cpp_heap_external(self.p());
        CppHeapObjectWrapper::new(self_.deref())
            .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate.cast()), tag_range)
    }
}

// anonymous namespace for string creation helper functions

#[inline]
pub unsafe fn string_length(string: Ptr<i8>) -> usize { rt::strlen(string) }

#[inline]
pub unsafe fn string_length_2(string: Ptr<u8>) -> usize { string_length(string.cast()) }

#[inline]
pub unsafe fn string_length_u16(string: Ptr<u16>) -> usize { CharTraitsU16::length(string) }

#[inline]
pub unsafe fn new_string(factory: Ptr<Factory>, type_: NewStringType, string: string_view) -> MaybeHandle<String> {
    if matches!(type_, NewStringType::Internalized) {
        return MaybeHandle::from_handle(factory.internalize_utf8_string(string));
    }
    factory.new_string_from_utf8(string, AllocationType::Young)
}

#[inline]
pub unsafe fn new_string_u8(factory: Ptr<Factory>, type_: NewStringType, string: Vector<u8>) -> MaybeHandle<String> {
    if matches!(type_, NewStringType::Internalized) {
        return MaybeHandle::from_handle(FactoryBase::<Factory>::internalize_string_u8(&*factory, string));
    }
    factory.new_string_from_one_byte(string, AllocationType::Young)
}

#[inline]
pub unsafe fn new_string_u16(factory: Ptr<Factory>, type_: NewStringType, string: Vector<u16>) -> MaybeHandle<String> {
    if matches!(type_, NewStringType::Internalized) {
        return MaybeHandle::from_handle(FactoryBase::<Factory>::internalize_string_u16(&*factory, string));
    }
    factory.new_string_from_two_byte(string, AllocationType::Young)
}

const _: () = assert!(v8_primitive::String::MAX_LENGTH as u32 == String::MAX_LENGTH);

impl v8_primitive::String {
    pub unsafe fn new_from_utf8_literal_str(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        literal: Ptr<i8>,
        type_: NewStringType,
        length: i32,
    ) -> Local<Self> {
        rt::dcheck!(length as i128 <= String::MAX_LENGTH as i128);
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let handle_result = <DirectHandle<String>>::from_handle(
            new_string(i_isolate.factory(), type_, string_view::with_value(literal, length as usize))
                .to_handle_checked(),
        );
        Utils::to_local_string(handle_result)
    }

    /// Allocates a new string from UTF-8 data. Only returns an empty value when
    /// length > MAX_LENGTH.
    pub unsafe fn new_from_utf8(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        data: Ptr<i8>,
        type_: NewStringType,
        length: i32,
    ) -> MaybeLocal<Self> {
        let unsigned_length: usize = if length < 0 { string_length(data) } else { length as usize };
        let result: MaybeLocal<Self> = if unsigned_length == 0 {
            MaybeLocal::from_local(Self::empty(v8_isolate))
        } else if unsigned_length > String::MAX_LENGTH as usize {
            MaybeLocal::<Self>::new()
        } else {
            let i_isolate = v8_isolate.cast::<Isolate>();
            let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
            let handle_result = <DirectHandle<String>>::from_handle(
                new_string(i_isolate.factory(), type_, string_view::with_value(data, unsigned_length))
                    .to_handle_checked(),
            );
            MaybeLocal::from_local(Utils::to_local_string(handle_result))
        };
        result
    }

    /// Allocates a new string from Latin-1 data.  Only returns an empty value
    /// when length > MAX_LENGTH.
    pub unsafe fn new_from_one_byte(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        data: Ptr<u8>,
        type_: NewStringType,
        length: i32,
    ) -> MaybeLocal<Self> {
        let unsigned_length: usize = if length < 0 { string_length_2(data) } else { length as usize };
        let result: MaybeLocal<Self> = if unsigned_length == 0 {
            MaybeLocal::from_local(Self::empty(v8_isolate))
        } else if unsigned_length > String::MAX_LENGTH as usize {
            MaybeLocal::<Self>::new()
        } else {
            let i_isolate = v8_isolate.cast::<Isolate>();
            let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
            let handle_result = <DirectHandle<String>>::from_handle(
                new_string_u8(i_isolate.factory(), type_, Vector::with_data(data, unsigned_length)).to_handle_checked(),
            );
            MaybeLocal::from_local(Utils::to_local_string(handle_result))
        };
        result
    }

    /// Allocates a new string from UTF-16 data. Only returns an empty value when
    /// length > MAX_LENGTH.
    pub unsafe fn new_from_two_byte(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        data: Ptr<u16>,
        type_: NewStringType,
        length: i32,
    ) -> MaybeLocal<Self> {
        let unsigned_length: usize = if length < 0 { string_length_u16(data) } else { length as usize };
        let result: MaybeLocal<Self> = if unsigned_length == 0 {
            MaybeLocal::from_local(Self::empty(v8_isolate))
        } else if unsigned_length > String::MAX_LENGTH as usize {
            MaybeLocal::<Self>::new()
        } else {
            let i_isolate = v8_isolate.cast::<Isolate>();
            let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
            let handle_result = <DirectHandle<String>>::from_handle(
                new_string_u16(i_isolate.factory(), type_, Vector::with_data(data, unsigned_length))
                    .to_handle_checked(),
            );
            MaybeLocal::from_local(Utils::to_local_string(handle_result))
        };
        result
    }

    /// Creates a new string by concatenating the left and the right strings
    /// passed in as parameters.
    pub unsafe fn concat(v8_isolate: Ptr<v8_isolate::Isolate>, left: Local<Self>, right: Local<Self>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let left_string = Utils::open_handle_ptr(left.deref());
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let right_string = Utils::open_handle_ptr(right.deref());
        // If we are steering towards a range error, do not wait for the error to be
        // thrown, and return the null handle instead.
        if left_string.length().wrapping_add(right_string.length()) > String::MAX_LENGTH {
            return Local::new();
        }
        let result = <DirectHandle<String>>::from_handle(
            i_isolate
                .factory()
                .new_cons_string_left_handle(left_string, right_string, AllocationType::Young)
                .to_handle_checked(),
        );
        Utils::to_local_string(result)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Creates a new external string using the data defined in the given
    /// resource. When the external string is no longer live on V8's heap the
    /// resource will be disposed by calling its Dispose method. The caller of
    /// this function should not otherwise delete or modify the resource. Neither
    /// should the underlying buffer be deallocated or modified except through the
    /// destructor of the external string resource.
    pub unsafe fn new_external_two_byte(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        resource: Ptr<ExternalStringResource>,
    ) -> MaybeLocal<Self> {
        check!(!resource.is_null() && !resource.data().is_null(), c"resource && resource->data()");
        // TODO(dcarney): throw a context free exception.
        if resource.length() > String::MAX_LENGTH as usize {
            return MaybeLocal::new();
        }
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if resource.length() > 0 {
            let string = <DirectHandle<String>>::from_handle(
                i_isolate.factory().new_external_string_from_two_byte(resource).to_handle_checked(),
            );
            MaybeLocal::from_local(Utils::to_local_string(string))
        } else {
            // The resource isn't going to be used, free it immediately.
            resource.unaccount(v8_isolate);
            resource.dyn_dispose();
            MaybeLocal::from_local(Utils::to_local::<InternalizedString, _, Self>(i_isolate.factory().empty_string()))
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Creates a new external string using the one-byte data defined in the given
    /// resource. When the external string is no longer live on V8's heap the
    /// resource will be disposed by calling its Dispose method. The caller of
    /// this function should not otherwise delete or modify the resource. Neither
    /// should the underlying buffer be deallocated or modified except through the
    /// destructor of the external string resource.
    pub unsafe fn new_external_one_byte(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        resource: Ptr<ExternalOneByteStringResource>,
    ) -> MaybeLocal<Self> {
        check_not_null!(resource, c"(resource) != nullptr");
        // TODO(dcarney): throw a context free exception.
        if resource.length() > String::MAX_LENGTH as usize {
            return MaybeLocal::new();
        }
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if resource.length() == 0 {
            // The resource isn't going to be used, free it immediately.
            resource.unaccount(v8_isolate);
            resource.dyn_dispose();
            return MaybeLocal::from_local(Utils::to_local::<InternalizedString, _, Self>(
                i_isolate.factory().empty_string(),
            ));
        }
        check_not_null!(resource.data(), c"(resource->data()) != nullptr");
        let string = <DirectHandle<String>>::from_handle(
            i_isolate.factory().new_external_string_from_one_byte(resource).to_handle_checked(),
        );
        MaybeLocal::from_local(Utils::to_local_string(string))
    }

    /// Associate an external string resource with this string by transforming it
    /// in place so that existing references to this string in the JavaScript heap
    /// will use the external string resource. The external string resource's
    /// character contents need to be equivalent to this string.
    /// Returns true if the string has been changed to be an external string.
    /// The string is not modified if the operation fails. See new_external for
    /// information on the lifetime of the resource.
    pub unsafe fn make_external(&self, resource: Ptr<ExternalStringResource>) -> bool {
        let isolate = v8_isolate::Isolate::get_current();
        self.make_external_isolate(isolate, resource)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Associate an external string resource with this string by transforming it
    /// in place so that existing references to this string in the JavaScript heap
    /// will use the external string resource. The external string resource's
    /// character contents need to be equivalent to this string.
    /// Returns true if the string has been changed to be an external string.
    /// The string is not modified if the operation fails. See new_external for
    /// information on the lifetime of the resource.
    pub unsafe fn make_external_isolate(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        resource: Ptr<ExternalStringResource>,
    ) -> bool {
        let i_isolate = isolate.cast::<Isolate>();
        let mut obj = Utils::open_direct_handle_string(self.p());
        if is_thin_string_heap_object(obj.deref().base) {
            obj = <DirectHandle<String>>::from_direct_handle_internalized_string(direct_handle_tagged(
                cast::<ThinString, String, _, Tagged<ThinString>>(obj.deref()).actual(),
                i_isolate,
            ));
        }
        if !obj.supports_externalization(StringEncoding::TWO_BYTE_ENCODING) {
            return false;
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        check!(!resource.is_null() && !resource.data().is_null(), c"resource && resource->data()");
        let result = String::make_external(i_isolate, obj, resource);
        // DCHECK_IMPLIES(result, has_external_string_resource(*obj));
        result
    }

    /// Associate an external string resource with this string by transforming it
    /// in place so that existing references to this string in the JavaScript heap
    /// will use the external string resource. The external string resource's
    /// character contents need to be equivalent to this string.
    /// Returns true if the string has been changed to be an external string.
    /// The string is not modified if the operation fails. See new_external for
    /// information on the lifetime of the resource.
    pub unsafe fn make_external_external_one_byte_string_resource(
        &self,
        resource: Ptr<ExternalOneByteStringResource>,
    ) -> bool {
        let isolate = v8_isolate::Isolate::get_current();
        self.make_external_isolate_external_one_byte_string_resource(isolate, resource)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Associate an external string resource with this string by transforming it
    /// in place so that existing references to this string in the JavaScript heap
    /// will use the external string resource. The external string resource's
    /// character contents need to be equivalent to this string.
    /// Returns true if the string has been changed to be an external string.
    /// The string is not modified if the operation fails. See new_external for
    /// information on the lifetime of the resource.
    pub unsafe fn make_external_isolate_external_one_byte_string_resource(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        resource: Ptr<ExternalOneByteStringResource>,
    ) -> bool {
        let i_isolate = isolate.cast::<Isolate>();
        let mut obj = Utils::open_direct_handle_string(self.p());
        if is_thin_string_heap_object(obj.deref().base) {
            obj = <DirectHandle<String>>::from_direct_handle_internalized_string(direct_handle_tagged(
                cast::<ThinString, String, _, Tagged<ThinString>>(obj.deref()).actual(),
                i_isolate,
            ));
        }
        if !obj.supports_externalization(StringEncoding::ONE_BYTE_ENCODING) {
            return false;
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        check!(!resource.is_null() && !resource.data().is_null(), c"resource && resource->data()");
        let result = String::make_external_external_one_byte_string_resource(i_isolate, obj, resource);
        // DCHECK_IMPLIES(result, has_external_string_resource(*obj));
        result
    }

    /// Returns true if this string can be made external, given the encoding for
    /// the external string resource.
    pub unsafe fn can_make_external(&self, encoding: StringEncoding) -> bool {
        let obj = Utils::open_direct_handle_string(self.p()).deref();
        obj.supports_externalization(encoding)
    }

    /// Returns true if the strings values are equal. Same as JS ==/===.
    pub unsafe fn string_equals(&self, that: Local<Self>) -> bool {
        let self_ = Utils::open_direct_handle_string(self.p());
        let other = Utils::open_direct_handle_string(that.deref());
        self_.arrow().arrow().arrow().equals(other.deref())
    }
}

impl v8_object::Object {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let obj = <DirectHandle<JSObject>>::from_handle(i_isolate.factory().new_js_object(
            DirectHandle::from_handle(i_isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        Utils::to_local_js_object(obj)
    }
}

pub unsafe fn to_handle(h: MaybeDirectHandle<NameDictionary>) -> DirectHandle<NameDictionary> { h.to_handle_checked() }

pub unsafe fn add_properties_and_elements_to_object(
    i_isolate: Ptr<Isolate>,
    properties: Ptr<DirectHandle<NameDictionary>>,
    elements: Ptr<DirectHandle<FixedArrayBase>>,
    names: Ptr<Local<v8_primitive::Name>>,
    values: Ptr<Local<Value>>,
    length: usize,
) {
    for i in 0..length {
        let mut name = Utils::open_direct_handle_name((*names.add(i)).deref());
        let value = Utils::open_direct_handle_data((*values.add(i)).deref().cast());
        // See if the {name} is a valid array index, in which case we need to
        // add the {name}/{value} pair to the {elements}, otherwise they end
        // up in the {properties} backing store.
        let mut index: u32 = 0;
        if name.as_array_index(index.p()) {
            // If this is the first element, allocate a proper
            // dictionary elements backing store for {elements}.
            if !is_number_dictionary_heap_object((*elements).deref().base) {
                *elements.m() = DirectHandle::from_handle_number_dictionary(HashTable::<
                    NumberDictionary,
                    NumberDictionaryShape,
                >::make(
                    i_isolate,
                    length as u32,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                ));
            }
            *elements.m() = DirectHandle::from_direct_handle_number_dictionary(NumberDictionary::set_direct_handle(
                i_isolate,
                cast::<NumberDictionary, FixedArrayBase, _, _>(*elements),
                index,
                value,
                DirectHandle::null(),
                PropertyDetails::empty(PropertyCellType::NO_CELL),
            ));
        } else {
            // Internalize the {name} first.
            name = i_isolate.factory().internalize_name_name_2(name);
            let entry = properties.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(i_isolate, name);
            if entry.is_not_found() {
                // Add the {name}/{value} pair as a new entry.
                *properties.m() = to_handle(BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    BaseShape<DirectHandle<Name>>,
                    BaseDictionaryShape<DirectHandle<Name>>,
                    NameDictionaryShape,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionary::ENTRY_DETAILS_INDEX },
                    { MAX_CAPACITY },
                >(
                    i_isolate,
                    *properties,
                    name,
                    value,
                    PropertyDetails::empty(PropertyCellType::NO_CELL),
                    Ptr::null(),
                ));
                // TODO(pthier): Add flags to swiss dictionaries.
                if name.is_interesting(i_isolate) {
                    properties.set_may_have_interesting_properties(true);
                }
            } else {
                // Overwrite the {entry} with the {value}.
                properties.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(entry, value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
        }
    }
}

impl v8_object::Object {
    /// Creates a JavaScript object with the given properties, and
    /// a the given prototype_or_null (which can be any JavaScript
    /// value, and if it's null, the newly created object won't have
    /// a prototype at all). This is similar to Object.create().
    /// All properties will be created as enumerable, configurable
    /// and writable properties.
    pub unsafe fn make_with_prototype_or_null(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        prototype_or_null: Local<Value>,
        names: Ptr<Local<v8_primitive::Name>>,
        values: Ptr<Local<Value>>,
        length: usize,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let mut proto = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
        if !Utils::api_check(
            try_cast_direct_handle::<
                _,
                _,
                _,
                _,
                TaggedObject,
                CastTraitsImplUnion<JSPrototype>,
                (),
                CastTraitsImpl<JSReceiver>,
                CastTraitsJSReceiver,
                CastTraitsImpl<Null>,
                CastTraitsNull,
            >(Utils::open_direct_handle_data(prototype_or_null.deref().cast()), proto.p()),
            c"v8::Object::New".p(),
            c"prototype must be null or object".p(),
        ) {
            return Local::new();
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let mut elements =
            <DirectHandle<FixedArrayBase>>::from_handle_fixed_array(i_isolate.factory().empty_fixed_array());
        // We assume that this API is mostly used to create objects with named
        // properties, and so we default to creating a properties backing store
        // large enough to hold all of them, while we start with no elements
        // (see http://bit.ly/v8-fast-object-create-cpp for the motivation).
        let mut properties = <DirectHandle<NameDictionary>>::from_handle(NameDictionary::make::<_, 0>(
            i_isolate,
            length as i32,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        add_properties_and_elements_to_object(i_isolate, properties.p(), elements.p(), names, values, length);
        let obj = i_isolate.factory().new_slow_js_object_with_properties_and_elements(
            proto,
            DirectHandle::from_direct_handle_name_dictionary(properties),
            elements,
        );
        Utils::to_local_js_object(obj)
    }
}

impl NumberObject {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, value: f64) -> Local<Value> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let number =
            DirectHandle::<Object, Handle<Object>>::from_handle_number(i_isolate.factory().new_number_young(value));
        let obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
            Object::to_object_object_direct_handle(i_isolate, number, Ptr::null()).to_handle_checked(),
        );
        Utils::to_local_object(obj)
    }

    pub unsafe fn value_of(&self) -> f64 {
        let obj = Utils::open_direct_handle_object(self.p().cast());
        let js_primitive_wrapper = cast::<JSPrimitiveWrapper, JSReceiver, _, DirectHandle<JSPrimitiveWrapper>>(obj);
        Object::number_value(cast::<Number, JSAny, _, _>(js_primitive_wrapper.value()))
    }
}

impl BigIntObject {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, value: isize) -> Local<Value> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let bigint = DirectHandle::<Object, Handle<Object>>::from_handle_bigint(BigInt::from_int64_isolate(
            i_isolate,
            value,
            AllocationType::Young,
        ));
        let obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
            Object::to_object_object_direct_handle(i_isolate, bigint, Ptr::null()).to_handle_checked(),
        );
        Utils::to_local_object(obj)
    }

    pub unsafe fn value_of(&self) -> Local<v8_primitive::BigInt> {
        let obj = Utils::open_direct_handle_object(self.p().cast());
        let js_primitive_wrapper = cast::<JSPrimitiveWrapper, JSReceiver, _, DirectHandle<JSPrimitiveWrapper>>(obj);
        let i_isolate = Isolate::Current();
        Utils::to_local_bigint(direct_handle_tagged(
            cast::<BigInt, JSAny, _, Tagged<BigInt>>(js_primitive_wrapper.value()),
            i_isolate,
        ))
    }
}

impl BooleanObject {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, value: bool) -> Local<Value> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let boolean =
            DirectHandle::<Object, Handle<Object>>::from_handle_boolean(i_isolate.factory().to_boolean(value));
        let obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
            Object::to_object_object_direct_handle(i_isolate, boolean, Ptr::null()).to_handle_checked(),
        );
        Utils::to_local_object(obj)
    }

    pub unsafe fn value_of(&self) -> bool {
        let obj = TaggedObject::from_tagged_impl(Utils::open_direct_handle_object(self.p().cast()).deref().base.base);
        let js_primitive_wrapper = cast::<JSPrimitiveWrapper, Object, _, Tagged<JSPrimitiveWrapper>>(obj);
        is_true_object(js_primitive_wrapper.value().base)
    }
}

impl StringObject {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, value: Local<v8_primitive::String>) -> Local<Value> {
        let string = Utils::open_direct_handle_string(value.deref());
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
            Object::to_object_string(i_isolate, string, Ptr::null()).to_handle_checked(),
        );
        Utils::to_local_object(obj)
    }

    pub unsafe fn value_of(&self) -> Local<v8_primitive::String> {
        let obj = Utils::open_direct_handle_object(self.p().cast());
        let js_primitive_wrapper = cast::<JSPrimitiveWrapper, JSReceiver, _, DirectHandle<JSPrimitiveWrapper>>(obj);
        let i_isolate = Isolate::Current();
        Utils::to_local_string(direct_handle_tagged(
            cast::<String, JSAny, _, Tagged<String>>(js_primitive_wrapper.value()),
            i_isolate,
        ))
    }
}

impl SymbolObject {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, value: Local<v8_primitive::Symbol>) -> Local<Value> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
            Object::to_object_symbol(i_isolate, Utils::open_direct_handle_symbol(value.deref()), Ptr::null())
                .to_handle_checked(),
        );
        Utils::to_local_object(obj)
    }

    pub unsafe fn value_of(&self) -> Local<v8_primitive::Symbol> {
        let obj = Utils::open_direct_handle_object(self.p().cast());
        let js_primitive_wrapper = cast::<JSPrimitiveWrapper, JSReceiver, _, DirectHandle<JSPrimitiveWrapper>>(obj);
        let i_isolate = Isolate::Current();
        Utils::to_local_symbol(direct_handle_tagged(
            cast::<Symbol, JSAny, _, Tagged<Symbol>>(js_primitive_wrapper.value()),
            i_isolate,
        ))
    }
}

impl Date {
    pub unsafe fn make(context: Local<Context>, mut time: f64) -> MaybeLocal<Value> {
        if isnan_f64(time) {
            // Introduce only canonical NaN value into the VM, to avoid signaling NaNs.
            time = f64::NAN;
        }
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Date_New));
        let i_isolate = api_scope.i_isolate();
        MaybeLocal::from_maybe_local(api_scope.escape_maybe::<v8_object::Object>(
            Utils::to_maybe_local_maybe_direct_handle::<_, v8_object::Object, Handle_2<JSDate>>(JSDate::make(
                i_isolate,
                DirectHandle::from_handle(i_isolate.date_function()),
                DirectHandle::from_handle_js_function(i_isolate.date_function()),
                time,
            )),
        ))
    }

    pub unsafe fn parse(context: Local<Context>, value: Local<v8_primitive::String>) -> MaybeLocal<Value> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Date_Parse));
        let i_isolate = api_scope.i_isolate();
        let string = Utils::open_direct_handle_string(value.deref());
        let time = parse_date_time_string(i_isolate, string);
        MaybeLocal::from_maybe_local(api_scope.escape_maybe::<v8_object::Object>(
            Utils::to_maybe_local_maybe_direct_handle::<_, v8_object::Object, Handle_2<JSDate>>(JSDate::make(
                i_isolate,
                DirectHandle::from_handle(i_isolate.date_function()),
                DirectHandle::from_handle_js_function(i_isolate.date_function()),
                time,
            )),
        ))
    }

    /// A specialization of Value::number_value that is more efficient
    /// because we know the structure of this object.
    pub unsafe fn value_of(&self) -> f64 {
        let obj = Utils::open_direct_handle_object(self.p().cast());
        let jsdate = cast::<JSDate, JSReceiver, _, DirectHandle<JSDate>>(obj);
        jsdate.value()
    }

    /// Generates ISO string representation.
    pub unsafe fn to_iso_string(&self) -> Local<v8_primitive::String> {
        let obj = Utils::open_direct_handle_object(self.p().cast());
        let jsdate = cast::<JSDate, JSReceiver, _, DirectHandle<JSDate>>(obj);
        let i_isolate = Isolate::Current();
        rt::object!(SmallVector<i8, 128>, buffer = to_date_string(jsdate.value(), i_isolate.date_cache(), ToDateStringMode::ISODateAndTime));
        let str_ = <DirectHandle<String>>::from_handle(
            i_isolate
                .factory()
                .new_string_from_utf8(string_view::with_value(buffer.data_mut(), buffer.size()), AllocationType::Young)
                .to_handle_checked(),
        );
        Utils::to_local_string(str_)
    }

    /// Generates UTC string representation.
    pub unsafe fn to_utc_string(&self) -> Local<v8_primitive::String> {
        let obj = Utils::open_direct_handle_object(self.p().cast());
        let jsdate = cast::<JSDate, JSReceiver, _, DirectHandle<JSDate>>(obj);
        let i_isolate = Isolate::Current();
        rt::object!(SmallVector<i8, 128>, buffer = to_date_string(jsdate.value(), i_isolate.date_cache(), ToDateStringMode::UTCDateAndTime));
        let str_ = <DirectHandle<String>>::from_handle(
            i_isolate
                .factory()
                .new_string_from_utf8(string_view::with_value(buffer.data_mut(), buffer.size()), AllocationType::Young)
                .to_handle_checked(),
        );
        Utils::to_local_string(str_)
    }
}

const _: () = assert!(IsolateTimeZoneDetection::Skip as i32 == TimezoneCacheTimeZoneDetection::Skip as i32);

const _: () = assert!(IsolateTimeZoneDetection::Redetect as i32 == TimezoneCacheTimeZoneDetection::Redetect as i32);

impl RegExp {
    /// Creates a regular expression from the given pattern string and
    /// the flags bit field. May throw a JavaScript exception as
    /// described in ECMA-262, 15.10.4.1.
    ///
    /// For example,
    ///  RegExp::New(v8::String::New("foo"),
    ///              static_cast<RegExp::Flags>(kGlobal | kMultiline))
    /// is equivalent to evaluating "/foo/gm".
    pub unsafe fn make(
        context: Local<Context>,
        pattern: Local<v8_primitive::String>,
        flags: RegExpFlags,
    ) -> MaybeLocal<Self> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_RegExp_New));
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe_value::<MaybeDirectHandle<JSRegExp>, Self, Handle_2<JSRegExp>>(JSRegExp::make(
            i_isolate,
            Utils::open_direct_handle_string(pattern.deref()),
            Flags::with_mask(flags),
            JSRegExp::NO_BACKTRACK_LIMIT,
        ))
    }

    /// Like New, but additionally specifies a backtrack limit. If the number of
    /// backtracks done in one Exec call hits the limit, a match failure is
    /// immediately returned.
    pub unsafe fn new_with_backtrack_limit(
        context: Local<Context>,
        pattern: Local<v8_primitive::String>,
        flags: RegExpFlags,
        backtrack_limit: u32,
    ) -> MaybeLocal<Self> {
        Utils::api_check(
            Smi::is_valid_u32(backtrack_limit),
            c"v8::RegExp::NewWithBacktrackLimit".p(),
            c"backtrack_limit is too large or too small".p(),
        );
        Utils::api_check(
            backtrack_limit != JSRegExp::NO_BACKTRACK_LIMIT,
            c"v8::RegExp::NewWithBacktrackLimit".p(),
            c"Must set backtrack_limit".p(),
        );
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_RegExp_New));
        let i_isolate = api_scope.i_isolate();
        api_scope.escape_maybe_value::<MaybeDirectHandle<JSRegExp>, Self, Handle_2<JSRegExp>>(JSRegExp::make(
            i_isolate,
            Utils::open_direct_handle_string(pattern.deref()),
            Flags::with_mask(flags),
            backtrack_limit,
        ))
    }

    /// Returns the value of the source property: a string representing
    /// the regular expression.
    pub unsafe fn get_source(&self) -> Local<v8_primitive::String> {
        let obj = Utils::open_direct_handle_regexp(self.p());
        let i_isolate = Isolate::Current();
        Utils::to_local_string(direct_handle_tagged(obj.source(IsolateForSandbox::from_isolate(i_isolate)), i_isolate))
    }
}

const _: () = assert!(RegExp::NONE as i32 == JSRegExpFlag::None as i32);

const _: () = assert!(RegExp::GLOBAL as i32 == JSRegExpFlag::Global as i32);

const _: () = assert!(RegExp::IGNORE_CASE as i32 == JSRegExpFlag::IgnoreCase as i32);

const _: () = assert!(RegExp::MULTILINE as i32 == JSRegExpFlag::Multiline as i32);

const _: () = assert!(RegExp::STICKY as i32 == JSRegExpFlag::Sticky as i32);

const _: () = assert!(RegExp::UNICODE as i32 == JSRegExpFlag::Unicode as i32);

const _: () = assert!(RegExp::HAS_INDICES as i32 == JSRegExpFlag::HasIndices as i32);

const _: () = assert!(RegExp::LINEAR as i32 == JSRegExpFlag::Linear as i32);

const _: () = assert!(RegExp::UNICODE_SETS as i32 == JSRegExpFlag::UnicodeSets as i32);

impl RegExp {
    /// Returns the flags bit field.
    pub unsafe fn get_flags(&self) -> RegExpFlags {
        let obj = Utils::open_direct_handle_regexp(self.p());
        obj.flags().to_mask_type()
    }

    /// Executes the current RegExp instance on the given subject string.
    /// Equivalent to RegExp.prototype.exec as described in
    ///
    ///  https://tc39.es/ecma262/#sec-regexp.prototype.exec
    ///
    /// On success, an Array containing the matched strings is returned. On
    /// failure, returns Null.
    ///
    /// Note: modifies global context state, accessible e.g. through RegExp.input.
    pub unsafe fn exec_(
        &self,
        context: Local<Context>,
        subject: Local<v8_primitive::String>,
    ) -> MaybeLocal<v8_object::Object> {
        let mut result = Local::<Value>::new();
        if !self.exec_v2(context, subject).to_local(result.p()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(result.unsafe_as::<v8_object::Object>())
    }

    pub unsafe fn exec_v2(&self, context: Local<Context>, subject: Local<v8_primitive::String>) -> MaybeLocal<Value> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_RegExp_Exec));
        let i_isolate = api_scope.i_isolate();
        let regexp = Utils::open_handle_regexp(self.p());
        let subject_string = Utils::open_direct_handle_string(subject.deref());
        // TODO(jgruber): regexp::Utils::regexp_exec was not written with efficiency in
        // mind. It fetches the 'exec' property and then calls it through JSEntry.
        // Unfortunately, this is currently the only full implementation of
        // RegExp.prototype.exec available in C++.
        let mut result = DirectHandle::<JSAny, Handle<JSAny>>::new();
        if !regexp_utils::Utils::regexp_exec(
            i_isolate,
            <DirectHandle<JSReceiver>>::from_handle_js_regexp(regexp),
            subject_string,
            DirectHandle::from_handle_undefined(i_isolate.factory().undefined_value()),
        )
        .to_handle_direct_handle_ptr(result.p())
        {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(
            api_scope.escape::<Value>(to_api_handle::<Value>(DirectHandle::from_direct_handle_js_any(result))),
        )
    }
}

impl Array {
    /// Creates a JavaScript array with the given length. If the length
    /// is negative the returned array will have length 0.
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, length: i32) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let real_length: i32 = if length > 0 { length } else { 0 };
        let obj = <DirectHandle<JSArray>>::from_handle(i_isolate.factory().new_js_array(
            real_length,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        let length_obj =
            DirectHandle::<Number, Handle<Number>>::from_handle(i_isolate.factory().new_number_from_int(real_length));
        obj.set_length_number(length_obj.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Utils::to_local_js_array(obj)
    }

    /// Creates a JavaScript array out of a Local<Value> array in C++
    /// with a known length.
    pub unsafe fn make_value(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        elements: Ptr<Local<Value>>,
        length: usize,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let factory = i_isolate.factory();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::dcheck!(length <= MAX_UINT32 as usize);
        let len = length as u32;
        let result = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..len {
            let element = Utils::open_direct_handle_data((*elements.offset(i as isize)).deref().cast());
            result.set_value(i, element.deref_object(), DEFAULT_MODE);
        }
        Utils::to_local::<JSArray, _, Self>(factory.new_js_array_with_elements_u32(
            DirectHandle::from_direct_handle_fixed_array(result),
            ElementsKind::PACKED_ELEMENTS,
            len,
            AllocationType::Young,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Creates a JavaScript array from a provided callback.
    ///
    /// \param context The v8::Context to create the array in.
    /// \param length The length of the array to be created.
    /// \param next_value_callback The callback that is invoked to retrieve
    ///    elements for the array. The embedder can signal that the array
    ///    initialization should be aborted by throwing an exception and returning
    ///    an empty MaybeLocal.
    /// \returns The v8::Array if all elements were constructed successfully and an
    ///    empty MaybeLocal otherwise.
    pub unsafe fn make_context(
        context: Local<Context>,
        length: usize,
        next_value_callback: Ptr<function_3<MaybeLocal<Value>>>,
    ) -> MaybeLocal<Self> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Array_New));
        let i_isolate = api_scope.i_isolate();
        let factory = i_isolate.factory();
        rt::dcheck!(length <= MAX_UINT32 as usize);
        let len = length as u32;
        let backing = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut value = Local::<Value>::new();
        for i in 0..len {
            let maybe_value = next_value_callback.call();
            // The embedder may signal to abort creation on exception via an empty
            // local.
            if !maybe_value.to_local(value.p()) {
                check!(i_isolate.has_exception(), c"i_isolate->has_exception()");
                return MaybeLocal::new();
            }
            backing.set_value(i, Utils::open_direct_handle_data(value.deref().cast()).deref_object(), DEFAULT_MODE);
        }
        MaybeLocal::from_local(api_scope.escape::<Self>(Utils::to_local::<JSArray, _, Self>(
            factory.new_js_array_with_elements_u32(
                DirectHandle::from_direct_handle_fixed_array(backing),
                ElementsKind::PACKED_ELEMENTS,
                len,
                AllocationType::Young,
            ),
        )))
    }
}

pub unsafe fn get_length(array: Tagged<JSArray>) -> u32 {
    let length = array.length();
    if is_smi_object(length.base) {
        return Smi::to_int(length.base) as u32;
    }
    rt::f64_to_u32(Object::number_value(length))
}

impl Array {
    pub unsafe fn length(&self) -> u32 { get_length(Utils::open_direct_handle_array(self.p()).deref()) }
}

pub unsafe fn can_use_fast_iteration(isolate: Ptr<Isolate>, array: DirectHandle<JSArray>) -> bool {
    if is_custom_elements_receiver_map(array.map()) {
        return false;
    }
    if array.get_elements_accessor().has_accessors(Tagged::from_tagged(array.deref())) {
        return false;
    }
    if !JSObject::prototype_has_no_elements(isolate, Tagged::from_tagged(array.deref())) {
        return false;
    }
    true
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastIterateResult {
    Exception,
    Break,
    SlowPath,
    Finished,
}

impl FastIterateResult {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Exception as i32 || number > Self::Finished as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn fast_iterate_array(
    array: DirectHandle<JSArray>,
    isolate: Ptr<Isolate>,
    callback: Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32>,
    callback_data: Ptr<rt::c_void>,
) -> FastIterateResult {
    // Instead of relying on callers to check condition, this function returns
    // {SlowPath} for situations it can't handle.
    if !can_use_fast_iteration(isolate, array) {
        return FastIterateResult::SlowPath;
    }
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    let length = get_length(array.deref());
    if length == 0 {
        return FastIterateResult::Finished;
    }
    match array.get_elements_kind() {
        ElementsKind::PACKED_SMI_ELEMENTS
        | ElementsKind::PACKED_ELEMENTS
        | ElementsKind::PACKED_FROZEN_ELEMENTS
        | ElementsKind::PACKED_SEALED_ELEMENTS
        | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS => {
            let elements = <DirectHandle<FixedArray>>::with_object(
                cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements()),
                isolate,
            );
            let mut i: u32 = 0;
            let mut should_exit = !(i < length);
            let mut for_with_handle_limit = i.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while i < length
                        && (i < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let element =
                            DirectHandle::<Object, Handle<Object>>::with_object_object(elements.get(i), isolate);
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            i,
                            rt::same_bytes(Utils::to_local_object(element)),
                            callback_data.raw(),
                        ));
                        if !matches!(result, CallbackResult::Continue) {
                            return FastIterateResult::from_raw(result as i32);
                        }
                        rt::dcheck!(can_use_fast_iteration(isolate, array));
                        i += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
            FastIterateResult::Finished
        }
        ElementsKind::HOLEY_SMI_ELEMENTS
        | ElementsKind::HOLEY_FROZEN_ELEMENTS
        | ElementsKind::HOLEY_SEALED_ELEMENTS
        | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::HOLEY_ELEMENTS => {
            let elements = <DirectHandle<FixedArray>>::with_object(
                cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements()),
                isolate,
            );
            let mut i: u32 = 0;
            let mut should_exit = !(i < length);
            let mut for_with_handle_limit = i.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while i < length
                        && (i < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let element =
                            DirectHandle::<Object, Handle<Object>>::with_object_object(elements.get(i), isolate);
                        let value: DirectHandle<Object, Handle<Object>> = if is_the_hole_object(element.deref_object())
                        {
                            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(
                                isolate.factory().undefined_value(),
                            )
                        } else {
                            element
                        };
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            i,
                            rt::same_bytes(Utils::to_local_object(value)),
                            callback_data.raw(),
                        ));
                        if !matches!(result, CallbackResult::Continue) {
                            return FastIterateResult::from_raw(result as i32);
                        }
                        rt::dcheck!(can_use_fast_iteration(isolate, array));
                        i += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
            FastIterateResult::Finished
        }
        ElementsKind::HOLEY_DOUBLE_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS => {
            rt::dcheck!(length != 0); // Cast to FixedDoubleArray would be invalid.
            let elements = <DirectHandle<FixedDoubleArray>>::with_object(
                cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(array.elements()),
                isolate,
            );
            let mut i: u32 = 0;
            let mut should_exit = !(i < length);
            let mut for_with_handle_limit = i.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while i < length
                        && (i < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let value: DirectHandle<Object, Handle<Object>> = if elements.is_the_hole(i) {
                            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(
                                isolate.factory().undefined_value(),
                            )
                        } else if elements.is_undefined(i) {
                            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(
                                isolate.factory().undefined_value(),
                            )
                        } else {
                            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                                isolate.factory().new_number_young(elements.get_scalar(i)),
                            )
                        };
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            i,
                            rt::same_bytes(Utils::to_local_object(value)),
                            callback_data.raw(),
                        ));
                        if !matches!(result, CallbackResult::Continue) {
                            return FastIterateResult::from_raw(result as i32);
                        }
                        rt::dcheck!(can_use_fast_iteration(isolate, array));
                        i += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
            FastIterateResult::Finished
        }
        ElementsKind::DICTIONARY_ELEMENTS => {
            rt::scoped!(vector<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>, sorted = vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::new());
            let dict = <DirectHandle<NumberDictionary>>::with_object(array.element_dictionary(), isolate);
            let roots = ReadOnlyRoots::from_isolate(isolate);
            sorted.reserve(dict.number_of_elements() as usize);
            let range = dict.iterate_entries();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
                    let mut i = begin.deref();
                    let key = dict.key_at::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }>(i);
                    if !HashTable::<NumberDictionary, NumberDictionaryShape>::is_key(roots, key) {
                        break 'next;
                    }
                    let index: u32 = rt::f64_to_u32(Object::number_value(cast::<Number, Object, _, _>(key)));
                    sorted.push_back_move(FastIterateArrayEntry { index, entry: i });
                }
                begin.inc();
            }
            sort_with_comp_2::<
                _,
                FastIterateArrayEntry,
                Ptr<FastIterateArrayEntry>,
                __unwrap_iter_impl<__wrap_iter<Ptr<FastIterateArrayEntry>>>,
            >(
                sorted.begin_mut(),
                sorted.end_mut(),
                |a: FastIterateArrayEntry, b: FastIterateArrayEntry| a.index < b.index,
            );
            let mut i: usize = 0;
            let mut should_exit = !(i < sorted.size());
            let mut for_with_handle_limit = i.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while i < sorted.size()
                        && (i < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let entry = sorted.index_mut(i);
                        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                            dict.value_at(entry.entry),
                            isolate,
                        );
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            entry.index,
                            rt::same_bytes(Utils::to_local_object(value)),
                            callback_data.raw(),
                        ));
                        if !matches!(result, CallbackResult::Continue) {
                            return FastIterateResult::from_raw(result as i32);
                        }
                        i += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
            FastIterateResult::Finished
        }
        ElementsKind::NO_ELEMENTS => FastIterateResult::Finished,
        ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
            // Probably not worth implementing. Take the slow path.
            FastIterateResult::SlowPath
        }
        ElementsKind::WASM_ARRAY_ELEMENTS
        | ElementsKind::FAST_STRING_WRAPPER_ELEMENTS
        | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
        | ElementsKind::UINT8_ELEMENTS
        | ElementsKind::INT8_ELEMENTS
        | ElementsKind::UINT16_ELEMENTS
        | ElementsKind::INT16_ELEMENTS
        | ElementsKind::UINT32_ELEMENTS
        | ElementsKind::INT32_ELEMENTS
        | ElementsKind::BIGUINT64_ELEMENTS
        | ElementsKind::BIGINT64_ELEMENTS
        | ElementsKind::UINT8_CLAMPED_ELEMENTS
        | ElementsKind::FLOAT32_ELEMENTS
        | ElementsKind::FLOAT64_ELEMENTS
        | ElementsKind::FLOAT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_ELEMENTS
        | ElementsKind::RAB_GSAB_INT8_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT16_ELEMENTS
        | ElementsKind::RAB_GSAB_INT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT32_ELEMENTS
        | ElementsKind::RAB_GSAB_INT32_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
            // These are never used by v8::Array instances.
            unreachable!()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastIterateArrayEntry {
    pub index: u32,
    pub entry: InternalIndex,
}

#[cfg(not(feature = "libv8.so"))]
impl Array {
    /// Calls {callback} for every element of this array, passing {callback_data}
    /// as its {data} parameter.
    /// This function will typically be faster than calling {Get()} repeatedly.
    /// As a consequence of being optimized for low overhead, the provided
    /// callback must adhere to the following restrictions:
    /// - It must not modify the array being iterated.
    /// - It must not call back into V8 to execute JavaScript.
    ///
    /// Returns {Nothing} on exception; use a {TryCatch} to catch and handle this
    /// exception.
    /// When the {callback} returns {Exception}, iteration is terminated
    /// immediately, returning {Nothing}. By returning {Break}, the callback
    /// can request non-exceptional early termination of the iteration.
    pub unsafe fn iterate(
        &self,
        context: Local<Context>,
        callback: Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32>,
        callback_data: Ptr<rt::c_void>,
    ) -> MaybeVoid {
        let array = Utils::open_direct_handle_array(self.p());
        let isolate = Isolate::Current();
        let fast_result = fast_iterate_array(array, isolate, callback, callback_data);
        if matches!(fast_result, FastIterateResult::Exception) {
            return MaybeVoid::new();
        }
        // Early breaks and completed iteration both return successfully.
        if !matches!(fast_result, FastIterateResult::SlowPath) {
            return just_void();
        }
        // Slow path: retrieving elements could have side effects.
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(isolate, context, RuntimeCallCounterId::API_Array_Iterate)
        );
        let mut i: u32 = 0;
        while i < get_length(array.deref()) {
            let mut element = DirectHandle::<Object, Handle<Object>>::new();
            if !JSReceiver::get_element(isolate, DirectHandle::from_direct_handle_js_array(array), i)
                .to_handle_direct_handle_direct_handle_ptr(element.p())
            {
                return MaybeVoid::new();
            }
            let result = CallbackResult::from_raw(rt::known(callback)(
                i,
                rt::same_bytes(Utils::to_local_object(element)),
                callback_data.raw(),
            ));
            if matches!(result, CallbackResult::Exception) {
                return MaybeVoid::new();
            }
            if matches!(result, CallbackResult::Break) {
                return just_void();
            }
            i += 1;
        }
        just_void()
    }
}

impl TypecheckWitness {
    pub unsafe fn construct(&self, isolate: Ptr<v8_isolate::Isolate>) {
        self.m().cached_map = Local::<Data>::from_local_number(v8_primitive::Number::make_i32(isolate, 1));
    }

    /// Remembers a new baseline for future {Matches} queries.
    pub unsafe fn update(&self, baseline: Local<Value>) {
        let obj = Utils::open_direct_handle_data(baseline.deref().cast()).deref_object();
        let map = TaggedObject::from_tagged_impl(Smi::zero().base);
        if !is_smi_object(obj) {
            map.assign(cast::<HeapObject, Object, _, TaggedHeapObject>(obj).map().base.base);
        }
        // Design overview: in the {TypecheckWitness} constructor, we create
        // a single handle for the witness value. Whenever {Update} is called, we
        // make this handle point at the fresh baseline/witness; the intention is
        // to allow having short-lived HandleScopes (e.g. in {fast_iterate_array}
        // above) while a {TypecheckWitness} is alive: it therefore cannot hold
        // on to one of the short-lived handles.
        // Calling {open_indirect_handle} on the {cached_map} only serves to
        // "reinterpret_cast" it to an {i::IndirectHandle} on which we can call
        // {patch_value}.
        let cache = Utils::open_indirect_handle(self.cached_map.deref());
        cache.patch_value(map);
    }
}

impl Map {
    /// Creates a new empty Map.
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let obj = i_isolate.factory().new_js_map();
        Utils::to_local_js_map(obj)
    }

    pub unsafe fn size(&self) -> usize {
        let obj = Utils::open_direct_handle_map(self.p());
        cast::<OrderedHashMap, Object, _, Tagged<OrderedHashMap>>(obj.table()).number_of_elements() as usize
    }

    pub unsafe fn clear(&self) {
        let self_ = Utils::open_direct_handle_map(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        JSMap::clear(i_isolate, self_);
    }

    pub unsafe fn get(&self, context: Local<Context>, key: Local<Value>) -> MaybeLocal<Value> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Map_Get));
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_map(self.p());
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] = [Utils::open_direct_handle_data(key.deref().cast())];
        api_scope.escape_maybe_value::<MaybeHandle<Object>, Value, Handle<Object>>(Execution::call_builtin(
            i_isolate,
            DirectHandle::from_handle(i_isolate.map_get()),
            DirectHandle::from_direct_handle_js_map(self_),
            vector_of_2(args.p()).to_vector(),
        ))
    }

    pub unsafe fn set(&self, context: Local<Context>, key: Local<Value>, value: Local<Value>) -> MaybeLocal<Self> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Map_Set));
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_map(self.p());
        let mut args: [DirectHandle<Object, Handle<Object>>; 2] =
            [Utils::open_direct_handle_data(key.deref().cast()), Utils::open_direct_handle_data(value.deref().cast())];
        api_scope.escape_maybe_value::<MaybeHandle<JSMap>, Self, Handle_2<JSMap>>(cast::<
            JSMap,
            Object,
            _,
            MaybeHandle<JSMap>,
        >(Execution::call_builtin(
            i_isolate,
            DirectHandle::from_handle(i_isolate.map_set()),
            DirectHandle::from_direct_handle_js_map(self_),
            vector_of_2(args.p()).to_vector(),
        )))
    }

    pub unsafe fn has(&self, context: Local<Context>, key: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Map_Has)
        );
        let self_ = Utils::open_direct_handle_map(self.p());
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] = [Utils::open_direct_handle_data(key.deref().cast())];
        if !Execution::call_builtin(
            i_isolate,
            DirectHandle::from_handle(i_isolate.map_has()),
            DirectHandle::from_direct_handle_js_map(self_),
            vector_of_2(args.p()).to_vector(),
        )
        .to_handle_direct_handle_direct_handle_ptr(result.p())
        {
            return Maybe::<bool>::new_bool();
        }
        just(is_true_object(result.deref_object()))
    }

    pub unsafe fn delete(&self, context: Local<Context>, key: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Map_Delete)
        );
        let self_ = Utils::open_direct_handle_map(self.p());
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] = [Utils::open_direct_handle_data(key.deref().cast())];
        if !Execution::call_builtin(
            i_isolate,
            DirectHandle::from_handle(i_isolate.map_delete()),
            DirectHandle::from_direct_handle_js_map(self_),
            vector_of_2(args.p()).to_vector(),
        )
        .to_handle_direct_handle_direct_handle_ptr(result.p())
        {
            return Maybe::<bool>::new_bool();
        }
        just(is_true_object(result.deref_object()))
    }
}

pub type MapAsArrayKind = i32;
pub mod map_as_array_kind {
    pub const ENTRIES: i32 = super::instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32;
    pub const KEYS: i32 = super::instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32;
    pub const VALUES: i32 = super::instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32;
}

pub type SetAsArrayKind = i32;
pub mod set_as_array_kind {
    pub const ENTRIES: i32 = super::instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32;
    pub const VALUES: i32 = super::instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32;
}

pub unsafe fn map_as_array(
    i_isolate: Ptr<Isolate>,
    table_obj: TaggedObject,
    offset: i32,
    kind: MapAsArrayKind,
) -> DirectHandle<JSArray> {
    let factory = i_isolate.factory();
    let table = <DirectHandle<OrderedHashMap>>::with_object(
        cast::<OrderedHashMap, Object, _, Tagged<OrderedHashMap>>(table_obj),
        i_isolate,
    );
    let collect_keys = kind == map_as_array_kind::ENTRIES || kind == map_as_array_kind::KEYS;
    let collect_values = kind == map_as_array_kind::ENTRIES || kind == map_as_array_kind::VALUES;
    let capacity = table.used_capacity();
    let max_length = capacity.wrapping_sub(offset).wrapping_mul(if collect_keys && collect_values { 2 } else { 1 });
    let result = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        max_length as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut result_index: u32 = 0;
    let hash_table_hole =
        <Tagged<Hole>>::from_tagged_hash_table_hole(ReadOnlyRoots::from_isolate(i_isolate).hash_table_hole_value());
    for i in offset..capacity {
        let entry = InternalIndex::new(i as usize);
        let key = table.key_at(entry);
        if key.eq(hash_table_hole.base.base) {
            continue;
        }
        if collect_keys {
            result.set_value(result_index, key, DEFAULT_MODE);
            result_index = result_index.wrapping_add(1);
        }
        if collect_values {
            result.set_value(result_index, table.value_at(entry), DEFAULT_MODE);
            result_index = result_index.wrapping_add(1);
        }
    }
    rt::dcheck!(max_length as i128 >= result_index as i128);
    if result_index == 0 {
        return DirectHandle::from_handle(factory.new_js_array(
            0,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
    }
    result.right_trim(i_isolate, result_index);
    DirectHandle::from_handle(factory.new_js_array_with_elements_u32(
        DirectHandle::from_direct_handle_fixed_array(result),
        ElementsKind::PACKED_ELEMENTS,
        result_index,
        AllocationType::Young,
    ))
}

impl Map {
    /// Looks up `key` without calling into JavaScript. Needs no context and does
    /// not allocate on the V8 heap, so it can be used where JavaScript must not
    /// run (for example a sampling heap profiler SampleContextExtractor). Returns
    /// the value, or undefined if `key` is absent, and sets `*found` to whether
    /// `key` is present. `found` must not be null.
    pub unsafe fn get_value(&self, key: Local<Value>, found: Ptr<bool>) -> Local<Value> {
        rt::dcheck!(!found.is_null());
        let self_ = Utils::open_direct_handle_map(self.p());
        let i_isolate = Isolate::Current();
        let table = cast::<OrderedHashMap, Object, _, Tagged<OrderedHashMap>>(self_.table());
        let entry = table.find_entry::<{ OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET }>(i_isolate, Utils::open_direct_handle_data(key.deref().cast()).deref_object());
        *found.m() = entry.is_found();
        if !*found {
            return Utils::to_local_undefined(i_isolate.factory().undefined_value());
        }
        Utils::to_local_object(direct_handle_tagged(table.value_at(entry), i_isolate))
    }

    /// Returns an array of length Size() * 2, where index N is the Nth key and
    /// index N + 1 is the Nth value.
    pub unsafe fn as_array(&self) -> Local<Array> {
        let obj = Utils::open_direct_handle_map(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        Utils::to_local_js_array(map_as_array(i_isolate, obj.table(), 0, map_as_array_kind::ENTRIES))
    }
}

impl Set {
    /// Creates a new empty Set.
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let obj = i_isolate.factory().new_js_set();
        Utils::to_local_js_set(obj)
    }

    pub unsafe fn size(&self) -> usize {
        let obj = Utils::open_direct_handle_set(self.p());
        cast::<OrderedHashSet, Object, _, Tagged<OrderedHashSet>>(obj.table()).number_of_elements() as usize
    }

    pub unsafe fn clear(&self) {
        let self_ = Utils::open_direct_handle_set(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        JSSet::clear(i_isolate, self_);
    }

    pub unsafe fn add(&self, context: Local<Context>, key: Local<Value>) -> MaybeLocal<Self> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Set_Add));
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_set(self.p());
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] = [Utils::open_direct_handle_data(key.deref().cast())];
        api_scope.escape_maybe_value::<MaybeHandle<JSSet>, Self, Handle_2<JSSet>>(cast::<
            JSSet,
            Object,
            _,
            MaybeHandle<JSSet>,
        >(Execution::call_builtin(
            i_isolate,
            DirectHandle::from_handle(i_isolate.set_add()),
            DirectHandle::from_direct_handle_js_set(self_),
            vector_of_2(args.p()).to_vector(),
        )))
    }

    pub unsafe fn has(&self, context: Local<Context>, key: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Set_Has)
        );
        let self_ = Utils::open_direct_handle_set(self.p());
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] = [Utils::open_direct_handle_data(key.deref().cast())];
        if !Execution::call_builtin(
            i_isolate,
            DirectHandle::from_handle(i_isolate.set_has()),
            DirectHandle::from_direct_handle_js_set(self_),
            vector_of_2(args.p()).to_vector(),
        )
        .to_handle_direct_handle_direct_handle_ptr(result.p())
        {
            return Maybe::<bool>::new_bool();
        }
        just(is_true_object(result.deref_object()))
    }

    pub unsafe fn delete(&self, context: Local<Context>, key: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(i_isolate, context, RuntimeCallCounterId::API_Set_Delete)
        );
        let self_ = Utils::open_direct_handle_set(self.p());
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] = [Utils::open_direct_handle_data(key.deref().cast())];
        if !Execution::call_builtin(
            i_isolate,
            DirectHandle::from_handle(i_isolate.set_delete()),
            DirectHandle::from_direct_handle_js_set(self_),
            vector_of_2(args.p()).to_vector(),
        )
        .to_handle_direct_handle_direct_handle_ptr(result.p())
        {
            return Maybe::<bool>::new_bool();
        }
        just(is_true_object(result.deref_object()))
    }
}

pub unsafe fn set_as_array(
    i_isolate: Ptr<Isolate>,
    table_obj: TaggedObject,
    offset: i32,
    kind: SetAsArrayKind,
) -> DirectHandle<JSArray> {
    let factory = i_isolate.factory();
    let table = <DirectHandle<OrderedHashSet>>::with_object(
        cast::<OrderedHashSet, Object, _, Tagged<OrderedHashSet>>(table_obj),
        i_isolate,
    );
    // Elements skipped by |offset| may already be deleted.
    let capacity = table.used_capacity();
    let collect_key_values = kind == set_as_array_kind::ENTRIES;
    let max_length = capacity.wrapping_sub(offset).wrapping_mul(if collect_key_values { 2 } else { 1 });
    if max_length == 0 {
        return DirectHandle::from_handle(factory.new_js_array(
            0,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
    }
    let result = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        max_length as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut result_index: u32 = 0;
    let hash_table_hole =
        <Tagged<Hole>>::from_tagged_hash_table_hole(ReadOnlyRoots::from_isolate(i_isolate).hash_table_hole_value());
    for i in offset..capacity {
        let entry = InternalIndex::new(i as usize);
        let key = table.key_at(entry);
        if key.eq(hash_table_hole.base.base) {
            continue;
        }
        result.set_value(result_index, key, DEFAULT_MODE);
        result_index = result_index.wrapping_add(1);
        if collect_key_values {
            result.set_value(result_index, key, DEFAULT_MODE);
            result_index = result_index.wrapping_add(1);
        }
    }
    rt::dcheck!(max_length as i128 >= result_index as i128);
    if result_index == 0 {
        return DirectHandle::from_handle(factory.new_js_array(
            0,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
    }
    result.right_trim(i_isolate, result_index);
    DirectHandle::from_handle(factory.new_js_array_with_elements_u32(
        DirectHandle::from_direct_handle_fixed_array(result),
        ElementsKind::PACKED_ELEMENTS,
        result_index,
        AllocationType::Young,
    ))
}

impl Set {
    /// Returns an array of the keys in this Set.
    pub unsafe fn as_array(&self) -> Local<Array> {
        let obj = Utils::open_direct_handle_set(self.p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        Utils::to_local_js_array(set_as_array(i_isolate, obj.table(), 0, set_as_array_kind::VALUES))
    }
}

impl PromiseResolver {
    /// Create a new resolver, along with an associated promise in pending state.
    pub unsafe fn make(context: Local<Context>) -> MaybeLocal<Self> {
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Promise_Resolver_New)
        );
        let i_isolate = api_scope.i_isolate();
        let result =
            Utils::to_local::<JSObject, _, v8_object::Object>(cast::<JSObject, JSPromise, _, Handle_2<JSObject>>(
                i_isolate.factory().new_js_promise(DirectHandle::new()),
            ))
            .as_promise_resolver();
        // Also check if promise hooks set an exception.
        // TODO(clemensb): Should `Factory::new_js_promise()` return a MaybeHandle
        // instead?
        if i_isolate.has_exception() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(api_scope.escape::<Self>(result))
    }

    /// Extract the associated promise.
    pub unsafe fn get_promise(&self) -> Local<Promise> {
        let promise = Utils::open_direct_handle_object(self.p().cast());
        Local::cast_object(Utils::to_local_js_receiver(promise))
    }

    /// Resolve/reject the associated promise with a given value.
    /// Ignored if the promise is no longer pending.
    pub unsafe fn resolve(&self, context: Local<Context>, value: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Promise_Resolver_Resolve
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p().cast());
        let promise = cast::<JSPromise, JSReceiver, _, DirectHandle<JSPromise>>(self_);
        // Protect against double settlement. This is a simpler version of
        // "promiseOrEmpty.[[Value]] is EMPTY" related steps from the spec:
        // https://tc39.es/ecma262/#sec-createresolvingfunctions
        // Native promises do not require the full `promiseOrEmpty` capturing
        // dance because Api is limited and does not allow providing custom
        // executor for native promises.
        // DCHECK_IMPLIES(promise->status() != Promise::Pending, promise->is_native_resolver_invoked());
        if promise.is_native_resolver_invoked() {
            return just(true);
        }
        promise.set_is_native_resolver_invoked(true);
        // TODO(434637746): Drop this CHECK when the bug is fixed.
        check!(!value.base.is_empty(), c"!value.IsEmpty()");
        if JSPromise::resolve(promise, Utils::open_direct_handle_data(value.deref().cast())).is_null() {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }

    pub unsafe fn reject(&self, context: Local<Context>, value: Local<Value>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Promise_Resolver_Reject
            )
        );
        let self_ = Utils::open_direct_handle_object(self.p().cast());
        let promise = cast::<JSPromise, JSReceiver, _, DirectHandle<JSPromise>>(self_);
        // Protect against double settlement. This is a simpler version of
        // "promiseOrEmpty.[[Value]] is EMPTY" related steps from the spec:
        // https://tc39.es/ecma262/#sec-createresolvingfunctions
        // Native promises do not require the full `promiseOrEmpty` capturing
        // dance because Api is limited and does not allow providing custom
        // executor for native promises.
        // DCHECK_IMPLIES(promise->status() != Promise::Pending, promise->is_native_resolver_invoked());
        if promise.is_native_resolver_invoked() {
            return just(true);
        }
        promise.set_is_native_resolver_invoked(true);
        if JSPromise::reject(promise, Utils::open_direct_handle_data(value.deref().cast()), true).is_null() {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }
}

impl Promise {
    /// Register a resolution/rejection handler with a promise. The handler is
    /// given the respective resolution/rejection value as an argument. If the
    /// promise is already resolved/rejected, the handler is invoked at the end of
    /// turn.
    ///
    /// This performs the perform_promise_then abstract operation with a fresh native
    /// promise as result, rather than the similar Promise.prototype.then
    /// operation. In particular, it does not do species lookup on the Promise
    /// constructor, and is therefore guaranteed to return a Promise.
    ///
    /// https://tc39.es/ecma262/#sec-performpromisethen
    ///
    /// This is consistent with Promise reactions in WebIDL:
    ///
    /// https://webidl.spec.whatwg.org/#dfn-perform-steps-once-promise-is-settled
    pub unsafe fn catch(&self, context: Local<Context>, handler: Local<Function>) -> MaybeLocal<Self> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Promise_Catch));
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_promise(self.p());
        let return_promise = i_isolate.factory().new_js_promise(DirectHandle::from_direct_handle_js_promise(self_));
        let mut args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(i_isolate.factory().undefined_value()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(Utils::open_direct_handle_function(
                handler.deref(),
            )),
            DirectHandle::<Object, Handle<Object>>::from_handle_js_promise(return_promise),
        ];
        // Do not call the built-in Promise.prototype.catch!
        // v8::Promise should not call out to a monkeypatched Promise.prototype.then
        // as the implementation of Promise.prototype.catch does.
        let result = Utils::to_maybe_local::<_, Value, Handle<Object>>(Execution::call_builtin(
            i_isolate,
            DirectHandle::from_handle(i_isolate.perform_promise_then()),
            DirectHandle::from_direct_handle_js_promise(self_),
            vector_of_2(args.p()).to_vector(),
        ));
        if result.is_empty() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(api_scope.escape::<Self>(Utils::to_local::<JSPromise, _, Self>(return_promise)))
    }

    pub unsafe fn then(&self, context: Local<Context>, handler: Local<Function>) -> MaybeLocal<Self> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Promise_Then));
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_promise(self.p());
        let return_promise = i_isolate.factory().new_js_promise(DirectHandle::from_direct_handle_js_promise(self_));
        let mut args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(Utils::open_direct_handle_function(
                handler.deref(),
            )),
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(i_isolate.factory().undefined_value()),
            DirectHandle::<Object, Handle<Object>>::from_handle_js_promise(return_promise),
        ];
        // Do not call the built-in Promise.prototype.then!
        // v8::Promise should not trigger species lookup on a monkeypatched Promise
        // as the implementation of Promise.prototype.then does.
        let result = Utils::to_maybe_local::<_, Value, Handle<Object>>(Execution::call_builtin(
            i_isolate,
            DirectHandle::from_handle(i_isolate.perform_promise_then()),
            DirectHandle::from_direct_handle_js_promise(self_),
            vector_of_2(args.p()).to_vector(),
        ));
        if result.is_empty() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(api_scope.escape::<Self>(Utils::to_local::<JSPromise, _, Self>(return_promise)))
    }

    pub unsafe fn then_with_on_rejected(
        &self,
        context: Local<Context>,
        on_fulfilled: Local<Function>,
        on_rejected: Local<Function>,
    ) -> MaybeLocal<Self> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Promise_Then));
        let i_isolate = api_scope.i_isolate();
        let self_ = Utils::open_direct_handle_promise(self.p());
        let return_promise = i_isolate.factory().new_js_promise(DirectHandle::from_direct_handle_js_promise(self_));
        let mut args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(Utils::open_direct_handle_function(
                on_fulfilled.deref(),
            )),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(Utils::open_direct_handle_function(
                on_rejected.deref(),
            )),
            DirectHandle::<Object, Handle<Object>>::from_handle_js_promise(return_promise),
        ];
        // Do not call the built-in Promise.prototype.then!
        // v8::Promise should not trigger species lookup on a monkeypatched Promise
        // as the implementation of Promise.prototype.then does.
        let result = Utils::to_maybe_local::<_, Value, Handle<Object>>(Execution::call_builtin(
            i_isolate,
            DirectHandle::from_handle(i_isolate.perform_promise_then()),
            DirectHandle::from_direct_handle_js_promise(self_),
            vector_of_2(args.p()).to_vector(),
        ));
        if result.is_empty() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(api_scope.escape::<Self>(Utils::to_local::<JSPromise, _, Self>(return_promise)))
    }

    /// Returns true if the promise has at least one derived promise, and
    /// therefore resolve/reject handlers (including default handler).
    pub unsafe fn has_handler(&self) -> bool {
        let promise = <Tagged<JSReceiver>>::from_tagged(Utils::open_direct_handle_promise(self.p()).deref());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !is_js_promise_heap_object(promise.base) {
            return false;
        }
        cast::<JSPromise, JSReceiver, _, Tagged<JSPromise>>(promise).has_handler()
    }

    /// Returns the content of the [[PromiseResult]] field. The Promise must not
    /// be pending.
    pub unsafe fn result(&self) -> Local<Value> {
        let promise = Utils::open_direct_handle_promise(self.p());
        let i_isolate = Isolate::Current();
        let js_promise = cast::<JSPromise, JSPromise, _, DirectHandle<JSPromise>>(promise);
        Utils::api_check(
            !matches!(js_promise.status(), PromiseState::Pending),
            c"v8_Promise_Result".p(),
            c"Promise is still pending".p(),
        );
        Utils::to_local_object(direct_handle_tagged(js_promise.result(), i_isolate))
    }

    /// Returns the value of the [[PromiseState]] field.
    pub unsafe fn state(&self) -> PromiseState {
        let promise = Utils::open_direct_handle_promise(self.p());
        let js_promise = cast::<JSPromise, JSPromise, _, DirectHandle<JSPromise>>(promise);
        js_promise.status()
    }

    /// Marks this promise as handled to avoid reporting unhandled rejections.
    pub unsafe fn mark_as_handled(&self) {
        let promise = Utils::open_direct_handle_promise(self.p());
        let i_isolate = Isolate::Current();
        if !promise.has_handler() && matches!(promise.status(), PromiseState::Rejected) {
            i_isolate.report_promise_reject(
                promise,
                DirectHandle::new(),
                PromiseRejectEvent::PromiseHandlerAddedAfterReject,
            );
        }
        promise.set_has_handler(true);
    }

    /// Marks this promise as silent to prevent pausing the debugger when the
    /// promise is rejected.
    pub unsafe fn mark_as_silent(&self) { Utils::open_direct_handle_promise(self.p()).set_is_silent(true); }
}

impl Proxy {
    pub unsafe fn get_target(&self) -> Local<Value> {
        let self_ = Utils::open_direct_handle_proxy(self.p());
        let i_isolate = Isolate::Current();
        Utils::to_local_object(DirectHandle::from_direct_handle_js_prototype(direct_handle_tagged(
            self_.target(),
            i_isolate,
        )))
    }

    pub unsafe fn get_handler(&self) -> Local<Value> {
        let self_ = Utils::open_direct_handle_proxy(self.p());
        let i_isolate = Isolate::Current();
        Utils::to_local_object(DirectHandle::from_direct_handle_js_prototype(direct_handle_tagged(
            self_.handler(),
            i_isolate,
        )))
    }

    pub unsafe fn is_revoked(&self) -> bool { Utils::open_direct_handle_proxy(self.p()).is_revoked() }

    pub unsafe fn revoke(&self) {
        let self_ = Utils::open_direct_handle_proxy(self.p());
        JSProxy::revoke(self_);
    }

    /// Creates a new Proxy for the target object.
    pub unsafe fn make(
        context: Local<Context>,
        local_target: Local<v8_object::Object>,
        local_handler: Local<v8_object::Object>,
    ) -> MaybeLocal<Self> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Proxy_New));
        let i_isolate = api_scope.i_isolate();
        let target = Utils::open_direct_handle_object(local_target.deref());
        let handler = Utils::open_direct_handle_object(local_handler.deref());
        // The API doesn't distinguish revocable proxies, so we must assume that all
        // objects created through it are revocable.
        let api_proxies_assumed_revocable = true;
        api_scope.escape_maybe_value::<MaybeDirectHandle<JSProxy>, Self, Handle_2<JSProxy>>(JSProxy::make(
            i_isolate,
            DirectHandle::from_direct_handle_js_receiver(target),
            DirectHandle::from_direct_handle_js_receiver(handler),
            api_proxies_assumed_revocable,
        ))
    }
}

impl CompiledWasmModule {
    pub unsafe fn construct(&self, mut native_module: shared_ptr<NativeModule>, source_url: Ptr<string>) {
        let _native_module = rt::guard(native_module.p());
        self.m().native_module = shared_ptr::new_move(native_module.p());
        self.m().source_url = string::new_move(source_url);
        rt::check!(!eq_value_ptrrtcvoid(self.native_module, Ptr::null()), v8_fatal, c"(native_module_) != nullptr");
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Serialize the compiled module. The serialized data does not include the
    /// wire bytes.
    pub unsafe fn serialize(&self, ret: Ptr<OwnedBuffer>) {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC9081.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8.wasm".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC9081.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"wasm.SerializeModule".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"wasm.SerializeModule".p(),
                h,
            );
        }
        rt::object!(wasm_serializer = WasmSerializer::construct(self.native_module.get()));
        let buffer_size = wasm_serializer.get_serialized_native_module_size();
        rt::object!(mut buffer = UniqueArray::<u8>::new_for_overwrite(buffer_size));
        if !wasm_serializer.serialize_native_module(Vector::from_span(buffer.as_span())) {
            *ret.m() = OwnedBuffer::new();
            return;
        }
        *ret.m() = {
            OwnedBuffer::with_buffer(
                UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::from_u8(Ptr::to(
                    &mut rt::scoped(buffer.release_data()).0,
                )),
                buffer_size,
            )
        };
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC9081: rt::Global<isize> = rt::Global::new(0);

impl CompiledWasmModule {
    /// Get the (wasm-encoded) wire bytes that were used to compile this module.
    pub unsafe fn get_wire_bytes_ref(&self) -> span<u8> {
        let bytes_vec = self.native_module.wire_bytes();
        span::with_first(bytes_vec.begin(), bytes_vec.size())
    }
}

impl v8_wasm::WasmMemoryObject {
    /// Returns underlying ArrayBuffer.
    pub unsafe fn buffer(&self) -> Local<ArrayBuffer> { self.get_buffer().unsafe_as::<ArrayBuffer>() }

    /// Returns underlying ArrayBuffer or SharedArrayBuffer.
    pub unsafe fn get_buffer(&self) -> Local<ArrayBufferBase> {
        let obj = Utils::open_direct_handle_wasm_memory_object(self.p());
        let i_isolate = Isolate::Current();
        Utils::to_local_js_array_buffer(WasmMemoryObject::get_array_buffer(i_isolate, obj))
    }
}

impl v8_wasm::WasmModuleObject {
    /// Get the compiled module for this module object. The compiled module can be
    /// shared by several module objects.
    pub unsafe fn get_compiled_module(&self, ret: Ptr<CompiledWasmModule>) {
        let obj = cast::<WasmModuleObject, JSReceiver, _, DirectHandle<WasmModuleObject>>(
            Utils::open_direct_handle_object(self.p().cast()),
        );
        let url = direct_handle_tagged::<String, _, Handle_2<String>>(
            cast::<String, Object, _, Tagged<String>>(obj.script().name()),
            Isolate::Current(),
        );
        let mut length: usize = 0;
        rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, cstring = url.to_c_string(length.p()));
        ret.construct(
            Ptr::to(&mut rt::scoped(obj.native_module()).0).as_shared_ptr_move(),
            Ptr::to(&mut rt::scoped(string::with_value_and_n(cstring.get(), length, rt::zeroed!(allocator<i8>))).0),
        );
    }

    /// Efficiently re-create a WasmModuleObject, without recompiling, from
    /// a CompiledWasmModule.
    pub unsafe fn from_compiled_module(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        compiled_module: Ptr<CompiledWasmModule>,
    ) -> MaybeLocal<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let module_object = get_wasm_engine().import_native_module(
            i_isolate,
            shared_ptr::new_copy(compiled_module.native_module),
            compiled_module.source_url().to_basic_string_view(),
        );
        MaybeLocal::from_local(Utils::to_local_wasm_module_object(module_object))
    }

    /// Compile a Wasm module from the provided uncompiled bytes.
    pub unsafe fn compile(v8_isolate: Ptr<v8_isolate::Isolate>, wire_bytes: span<u8>) -> MaybeLocal<Self> {
        Self::compile_with_options(
            v8_isolate,
            wire_bytes,
            Ptr::to(&mut WasmModuleObjectCompileOptions {
                builtins: CompileOptionsBuiltins::NONE as i32,
                imported_string_constants_module: Ptr::null(),
                source_url: string_view::new(),
            }),
        )
    }

    /// Compile a Wasm module from the provided uncompiled bytes, applying the
    /// given compile options.
    pub unsafe fn compile_with_options(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        wire_bytes: span<u8>,
        options: Ptr<WasmModuleObjectCompileOptions>,
    ) -> MaybeLocal<Self> {
        rt::object!(CompileTimeImports, compile_imports = compile_time_imports_from_options(options));
        rt::local!(bytes, UniqueArray<u8>);
        {
            rt::object!(UniqueArray<u8>, t = unique_copy_of::<span<u8>, u8, span<u8>>(wire_bytes));
            bytes.construct_2(t);
        }
        let _bytes = rt::guard(bytes);
        let i_isolate = v8_isolate.cast::<Isolate>();
        // We don't check for `is_wasm_codegen_allowed` here, because this function is
        // used for ESM integration, which in terms of security is equivalent to
        // <script> tags rather than to {eval}.
        let maybe_compiled: MaybeDirectHandle<WasmModuleObject> = {
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"WasmModuleObject::Compile()".p()));
            let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            get_wasm_engine().sync_compile(
                i_isolate,
                enabled_features,
                {
                    t.p().construct_move(compile_imports);
                    t.live()
                },
                thrower.p(),
                {
                    t_2.p().construct(bytes);
                    t_2.live()
                },
                options.source_url,
                MaybeDirectHandle::new(),
            )
        };
        check_eq!(
            maybe_compiled.is_null(),
            i_isolate.has_exception(),
            c"maybe_compiled.is_null() == i_isolate->has_exception()"
        );
        if maybe_compiled.is_null() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_wasm_module_object(maybe_compiled.to_handle_checked()))
    }
}

impl WasmMemoryMapDescriptor {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, fd: i32) -> Local<Self> {
        check_3!(V8_FLAGS.wasm_memory_control, c"i::v8_flags.wasm_memory_control");
        let wrapper = wasm_memory_map_descriptor::WasmMemoryMapDescriptor::new_from_file_descriptor(
            v8_isolate,
            fd,
            0,
            Local::new(),
            FdOwnership::FdOwnedByEmbedder,
        );
        wrapper.as_wasm_memory_map_descriptor()
    }

    pub unsafe fn map(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        wasm_memory_map_descriptor: Local<v8_object::Object>,
        memory: Local<v8_wasm::WasmMemoryObject>,
        offset: usize,
    ) -> usize {
        check_3!(V8_FLAGS.wasm_memory_control, c"i::v8_flags.wasm_memory_control");
        let descriptor = v8_object::Object::unwrap_2::<28418, wasm_memory_map_descriptor::WasmMemoryMapDescriptor>(
            v8_isolate,
            wasm_memory_map_descriptor.p(),
        );
        if descriptor.is_null() {
            return 0;
        }
        descriptor.map(v8_isolate, Utils::open_direct_handle_wasm_memory_object(memory.deref()), offset)
    }

    pub unsafe fn unmap(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        wasm_memory_map_descriptor: Local<v8_object::Object>,
    ) -> bool {
        check_3!(V8_FLAGS.wasm_memory_control, c"i::v8_flags.wasm_memory_control");
        let descriptor = v8_object::Object::unwrap_2::<28418, wasm_memory_map_descriptor::WasmMemoryMapDescriptor>(
            v8_isolate,
            wasm_memory_map_descriptor.p(),
        );
        if !descriptor.is_null() {
            return descriptor.unmap(v8_isolate);
        }
        v8_isolate.throw_error::<64, 64>(Ptr::new(rt::literal(
            b"Incompatible receiver, expected WebAssembly.MemoryMapDescriptor\0",
        )));
        false
    }
}

impl v8_array_buffer::ArrayBufferAllocator {
    /// Convenience allocator.
    ///
    /// When the sandbox is enabled, this allocator will allocate its backing
    /// memory inside the default global sandbox. Otherwise, it will rely on
    /// malloc/free.
    ///
    /// Caller takes ownership, i.e. the returned object needs to be freed using
    /// |delete allocator| once it is no longer in use.
    pub unsafe fn new_default_allocator() -> Ptr<Self> {
        rt::new_at(
            rt::operator_new(size_of::<ArrayBufferAllocator>()).cast::<ArrayBufferAllocator>(),
            ArrayBufferAllocator::new(IsolateGroup::get_default()),
        )
        .cast()
    }
}

impl ArrayBufferBase {
    /// Returns true if this is a SharedArrayBuffer, false if it is an ArrayBuffer.
    pub unsafe fn is_shared(&self) -> bool {
        *Ptr::to(&mut Utils::open_direct_handle_array_buffer_base(self.p()).is_shared()).value_move()
    }

    /// Returns true if this ArrayBuffer may be detached. Always false for
    /// SharedArrayBuffer.
    pub unsafe fn is_detachable(&self) -> bool { Utils::open_direct_handle_array_buffer_base(self.p()).is_detachable() }

    /// Returns true if this ArrayBuffer has been detached. Always false for
    /// SharedArrayBuffer.
    pub unsafe fn was_detached(&self) -> bool { Utils::open_direct_handle_array_buffer_base(self.p()).was_detached() }

    /// Returns true if this ArrayBuffer is immutable. Always false for
    /// SharedArrayBuffer.
    pub unsafe fn is_immutable(&self) -> bool { Utils::open_direct_handle_array_buffer_base(self.p()).is_immutable() }

    /// Copy up to |bytes_to_copy| bytes from this ArrayBufferBase starting at
    /// position |source_start| to the target ArrayBufferBase starting at position
    /// |target_start|. Nothing is copied if the source or target ArrayBuffer is
    /// detached, or if the target ArrayBuffer is immutable.
    /// Returns the number of bytes actually copied.
    pub unsafe fn copy_array_buffer_bytes(
        &self,
        source_start: usize,
        bytes_to_copy: usize,
        target: Local<Self>,
        target_start: usize,
    ) -> usize {
        let self_ = Utils::open_direct_handle_array_buffer_base(self.p());
        let that = Utils::open_direct_handle_array_buffer_base(target.deref());
        if self_.was_detached() {
            return 0;
        }
        if that.was_detached() || that.is_immutable() {
            return 0;
        }
        if *self_.is_shared().to_ref() || *that.is_shared().to_ref() {
            return copy_array_buffer_bytes_impl_is_shared(
                self_.backing_store(),
                source_start,
                self_.get_byte_length(),
                that.backing_store(),
                target_start,
                that.get_byte_length(),
                bytes_to_copy,
            );
        }
        copy_array_buffer_bytes_impl_no_is_shared(
            self_.backing_store(),
            source_start,
            self_.get_byte_length(),
            that.backing_store(),
            target_start,
            that.get_byte_length(),
            bytes_to_copy,
        )
    }
}

pub unsafe fn to_internal(mut backing_store: shared_ptr<BackingStoreBase>) -> shared_ptr<backing_store::BackingStore> {
    let _backing_store = rt::guard(backing_store.p());
    static_pointer_cast(backing_store)
}

impl ArrayBuffer {
    /// Detaches this ArrayBuffer and all its views (typed arrays).
    /// Detaching sets the byte length of the buffer and all typed arrays to zero,
    /// preventing JavaScript from ever accessing underlying backing store.
    /// ArrayBuffer should have been externalized and must be detachable. Returns
    /// Nothing if the key didn't pass the [[ArrayBufferDetachKey]] check,
    /// just(true) otherwise.
    pub unsafe fn detach_with_key(&self, key: Local<Value>) -> Maybe<bool> {
        let obj = Utils::open_direct_handle_array_buffer(self.p());
        let i_isolate = Isolate::Current();
        Utils::api_check(
            obj.is_detachable(),
            c"v8::ArrayBuffer::Detach".p(),
            c"Only detachable ArrayBuffers can be detached".p(),
        );
        let context = i_isolate.cast::<v8_isolate::Isolate>().get_current_context();
        // TODO(verwaest): Remove this case after forcing the embedder to enter the
        // context.
        if context.base.is_empty() {
            let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
            if key.base.is_empty() {
                JSArrayBuffer::detach(obj, false, DirectHandle::new()).check();
            } else {
                let i_key = Utils::open_direct_handle_data(key.deref().cast());
                let force_for_wasm_memory = false;
                JSArrayBuffer::detach(obj, force_for_wasm_memory, i_key).check();
            }
            return just(true);
        }
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_ArrayBuffer_Detach
            )
        );
        if key.base.is_empty() {
            return JSArrayBuffer::detach(obj, false, DirectHandle::new());
        }
        let i_key = Utils::open_direct_handle_data(key.deref().cast());
        let force_for_wasm_memory = false;
        JSArrayBuffer::detach(obj, force_for_wasm_memory, i_key)
    }

    /// Detaches this ArrayBuffer and all its views (typed arrays).
    /// Detaching sets the byte length of the buffer and all typed arrays to zero,
    /// preventing JavaScript from ever accessing underlying backing store.
    /// ArrayBuffer should have been externalized and must be detachable.
    pub unsafe fn detach(&self) { self.detach_with_key(Local::new()).check(); }

    /// Sets the ArrayBufferDetachKey.
    pub unsafe fn set_detach_key(&self, key: Local<Value>) {
        let i_isolate = Isolate::Current();
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let obj = Utils::open_direct_handle_array_buffer(self.p());
        let i_key = Utils::open_direct_handle_data(key.deref().cast());
        JSArrayBuffer::set_detach_key_js_array_buffer(obj, i_key, i_isolate);
    }
}

impl ArrayBufferBase {
    /// Data length in bytes.
    pub unsafe fn byte_length(&self) -> usize {
        Utils::open_direct_handle_array_buffer_base(self.p()).get_byte_length()
    }

    /// Maximum length in bytes.
    pub unsafe fn max_byte_length(&self) -> usize {
        Utils::open_direct_handle_array_buffer_base(self.p()).max_byte_length()
    }
}

pub unsafe fn get_initialized_flag(initialization_mode: BackingStoreInitializationMode) -> InitializedFlag {
    match initialization_mode {
        BackingStoreInitializationMode::Uninitialized => InitializedFlag::new(false),
        BackingStoreInitializationMode::ZeroInitialized => InitializedFlag::new(true),
    }
}

impl ArrayBuffer {
    #[cfg(not(feature = "libv8.so"))]
    /// Attempt to create a new ArrayBuffer. Allocate |byte_length| bytes.
    /// Allocated memory will be owned by a created ArrayBuffer and
    /// will be deallocated when it is garbage-collected,
    /// unless the object is externalized. If allocation fails, the Maybe
    /// returned will be empty.
    pub unsafe fn maybe_new(
        isolate: Ptr<v8_isolate::Isolate>,
        byte_length: usize,
        initialization_mode: BackingStoreInitializationMode,
    ) -> MaybeLocal<Self> {
        let i_isolate = isolate.cast::<Isolate>();
        let max = i_isolate.array_buffer_allocator().dyn_max_allocation_size();
        rt::dcheck!(max <= ArrayBufferBase::MAX_BYTE_LENGTH);
        if byte_length > max {
            return MaybeLocal::new();
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let result = MaybeDirectHandle::from_maybe_handle(i_isolate.factory().new_js_array_buffer_and_backing_store(
            byte_length,
            get_initialized_flag(initialization_mode),
            AllocationType::Young,
        ));
        let mut array_buffer = <DirectHandle<JSArrayBuffer>>::new();
        if !result.to_handle(array_buffer.p()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_unshared(array_buffer))
    }

    /// Create a new ArrayBuffer. Allocate |byte_length| bytes, which are either
    /// zero-initialized or uninitialized. Allocated memory will be owned by a
    /// created ArrayBuffer and will be deallocated when it is garbage-collected,
    /// unless the object is externalized.
    pub unsafe fn make_usize(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        byte_length: usize,
        initialization_mode: BackingStoreInitializationMode,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let result = MaybeDirectHandle::from_maybe_handle(i_isolate.factory().new_js_array_buffer_and_backing_store(
            byte_length,
            get_initialized_flag(initialization_mode),
            AllocationType::Young,
        ));
        let mut array_buffer = <DirectHandle<JSArrayBuffer>>::new();
        if !result.to_handle(array_buffer.p()) {
            V8::fatal_process_out_of_memory(i_isolate, c"v8::ArrayBuffer::New".p(), NO_OOM_DETAILS.p());
        }
        Utils::to_local_unshared(array_buffer)
    }
}

rt::forward!(ArrayBuffer as Make: make(v8_isolate: Ptr<v8_isolate::Isolate>, byte_length: usize, initialization_mode: BackingStoreInitializationMode) -> Local<ArrayBuffer> = Self::make_usize);

impl ArrayBuffer {
    /// Create a new ArrayBuffer with an existing backing store.
    /// The created array keeps a reference to the backing store until the array
    /// is garbage collected. Note that the is_external bit does not affect this
    /// reference from the array to the backing store.
    ///
    /// In future is_external bit will be removed. Until then the bit is set as
    /// follows. If the backing store does not own the underlying buffer, then
    /// the array is created in externalized state. Otherwise, the array is created
    /// in internalized state. In the latter case the array can be transitioned
    /// to the externalized state using externalize(backing_store).
    pub unsafe fn make(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        mut backing_store: shared_ptr<BackingStore>,
    ) -> Local<Self> {
        let _backing_store = rt::guard(backing_store.p());
        check_implies!(
            backing_store.byte_length() != 0,
            !backing_store.data().is_null(),
            c"backing_store->ByteLength() != 0 implies backing_store->Data() != nullptr"
        );
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::scoped!(
            shared_ptr<backing_store::BackingStore>,
            i_backing_store = to_internal(shared_ptr::from_shared_ptr(backing_store.p()))
        );
        Utils::api_check(
            !*i_backing_store.is_shared().to_ref(),
            c"v8_ArrayBuffer_New".p(),
            c"Cannot construct ArrayBuffer with a BackingStore of SharedArrayBuffer".p(),
        );
        let obj = <DirectHandle<JSArrayBuffer>>::from_handle(
            i_isolate.factory().new_js_array_buffer(shared_ptr::new_move(i_backing_store.p()), AllocationType::Young),
        );
        if !obj.backing_store().is_null() && *rt::scoped(obj.get_backing_store()).0.get().is_immutable().to_ref() {
            obj.make_immutable(i_isolate);
        }
        Utils::to_local_unshared(obj)
    }

    /// Returns a new standalone BackingStore that is allocated using the array
    /// buffer allocator of the isolate. The allocation can either be zero
    /// initialized, or uninitialized. The result can be later passed to
    /// ArrayBuffer::New.
    ///
    /// If the allocator returns nullptr, then the function may cause GCs in the
    /// given isolate and re-try the allocation.
    ///
    /// If GCs do not help and on_failure is OutOfMemory, then the
    /// function will crash with an out-of-memory error.
    ///
    /// Otherwise if GCs do not help (or the allocation is too large for GCs to
    /// help) and on_failure is ReturnNull, then a null result is returned.
    pub unsafe fn new_backing_store(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        byte_length: usize,
        initialization_mode: BackingStoreInitializationMode,
        on_failure: BackingStoreOnFailureMode,
    ) -> unique_ptr<BackingStore, default_delete<BackingStore>> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        if matches!(on_failure, BackingStoreOnFailureMode::OutOfMemory) {
            let _cmp = byte_length <= JSArrayBuffer::MAX_BYTE_LENGTH;
            rt::check!(_cmp, v8_fatal, c"byte_length <= i::JSArrayBuffer::kMaxByteLength");
        } else if byte_length > JSArrayBuffer::MAX_BYTE_LENGTH {
            rt::dcheck!(matches!(on_failure, BackingStoreOnFailureMode::ReturnNull));
            return unique_ptr::new();
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::scoped!(unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>, backing_store = unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::from_unique_ptr(Ptr::to(&mut rt::scoped(backing_store::BackingStore::allocate(i_isolate, byte_length, SharedFlag::new(false), get_initialized_flag(initialization_mode))).0)));
        if !backing_store.to_bool() {
            if matches!(on_failure, BackingStoreOnFailureMode::OutOfMemory) {
                V8::fatal_process_out_of_memory(i_isolate, c"v8::ArrayBuffer::NewBackingStore".p(), NO_OOM_DETAILS.p());
            } else {
                rt::dcheck!(matches!(on_failure, BackingStoreOnFailureMode::ReturnNull));
                return unique_ptr::new();
            }
        }
        unique_ptr::with_ptr(backing_store.release().cast())
    }
}

impl v8_isolate::IsolateGroup {
    /// Whether the sandbox of the isolate group contains a given pointer.
    /// Will always return true if the sandbox is not enabled.
    pub unsafe fn sandbox_contains(&self, pointer: Ptr<rt::c_void>) -> bool {
        self.isolate_group.sandbox().contains_void(pointer)
    }

    pub unsafe fn get_sandbox_address_space(&self) -> Ptr<VirtualAddressSpace> {
        let sandbox = self.isolate_group.sandbox();
        Utils::api_check(
            sandbox.is_initialized(),
            c"v8::V8::GetSandboxAddressSpace".p(),
            c"The sandbox must be initialized first".p(),
        );
        sandbox.address_space()
    }

    /// Sets the allocator used for allocations inside this group's sandbox.
    /// This must be called before the first Isolate is created in the group.
    pub unsafe fn set_in_sandbox_allocator(&self, mut allocator: shared_ptr<Allocator>) {
        let _allocator = rt::guard(allocator.p());
        Utils::api_check(
            self.isolate_group.get_isolate_count() == 0,
            c"v8::IsolateGroup::SetInSandboxAllocator".p(),
            c"The allocator must be set before creating an Isolate".p(),
        );
        self.isolate_group.sandbox().set_in_sandbox_allocator(shared_ptr::new_move(allocator.p()));
    }
}

impl ArrayBuffer {
    #[cfg(not(feature = "libv8.so"))]
    /// Returns a new standalone BackingStore that takes over the ownership of
    /// the given buffer. The destructor of the BackingStore invokes the given
    /// deleter callback.
    ///
    /// The result can be later passed to ArrayBuffer::New. The raw pointer
    /// to the buffer must not be passed again to any V8 API function.
    pub unsafe fn new_backing_store_void(
        data: Ptr<rt::c_void>,
        byte_length: usize,
        deleter: Option<unsafe fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: Ptr<rt::c_void>,
    ) -> unique_ptr<BackingStore, default_delete<BackingStore>> {
        let _cmp = byte_length <= JSArrayBuffer::MAX_BYTE_LENGTH;
        rt::check!(_cmp, v8_fatal, c"byte_length <= i::JSArrayBuffer::kMaxByteLength");
        Utils::api_check(data.is_null() || Sandbox::current().contains_void(data), c"v8_ArrayBuffer_NewBackingStore".p(), c"When the V8 Sandbox is enabled, ArrayBuffer backing stores must be allocated inside the sandbox address space. Please use an appropriate ArrayBuffer::Allocator to allocate these buffers, or disable the sandbox.".p());
        rt::scoped!(unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>, backing_store = unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::from_unique_ptr(Ptr::to(&mut rt::scoped(backing_store::BackingStore::wrap_allocation(data, byte_length, deleter, deleter_data, SharedFlag::new(false))).0)));
        unique_ptr::with_ptr(backing_store.release().cast())
    }

    /// Returns a new resizable standalone BackingStore that is allocated using the
    /// array buffer allocator of the isolate. The result can be later passed to
    /// ArrayBuffer::New.
    ///
    /// |byte_length| must be <= |max_byte_length|.
    ///
    /// This function is usable without an isolate. Unlike |new_backing_store| calls
    /// with an isolate, GCs cannot be triggered, and there are no
    /// retries. Allocation failure will cause the function to crash with an
    /// out-of-memory error.
    pub unsafe fn new_resizable_backing_store(
        byte_length: usize,
        max_byte_length: usize,
    ) -> unique_ptr<BackingStore, default_delete<BackingStore>> {
        Utils::api_check(
            byte_length <= max_byte_length,
            c"v8::ArrayBuffer::NewResizableBackingStore".p(),
            c"Cannot construct resizable ArrayBuffer, byte_length must be <= max_byte_length".p(),
        );
        Utils::api_check(
            byte_length <= JSArrayBuffer::MAX_BYTE_LENGTH,
            c"v8::ArrayBuffer::NewResizableBackingStore".p(),
            c"Cannot construct resizable ArrayBuffer, requested length is too big".p(),
        );
        let mut page_size: usize = 0;
        let mut initial_pages: usize = 0;
        let mut max_pages: usize = 0;
        if JSArrayBuffer::get_resizable_backing_store_page_configuration(
            Ptr::null(),
            byte_length,
            max_byte_length,
            ShouldThrow::DontThrow,
            page_size.p(),
            initial_pages.p(),
            max_pages.p(),
        )
        .is_nothing()
        {
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"v8::ArrayBuffer::NewResizableBackingStore".p(),
                NO_OOM_DETAILS.p(),
            );
        }
        rt::scoped!(unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>, backing_store = unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::from_unique_ptr(Ptr::to(&mut rt::scoped(backing_store::BackingStore::try_allocate_and_partially_commit_memory(Ptr::null(), byte_length, max_byte_length, page_size, initial_pages, max_pages, WasmMemoryFlag::NotWasm, SharedFlag::new(false), HasGuardRegions::new(false))).0)));
        if !backing_store.to_bool() {
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"v8::ArrayBuffer::NewResizableBackingStore".p(),
                NO_OOM_DETAILS.p(),
            );
        }
        unique_ptr::with_ptr(backing_store.release().cast())
    }
}

impl ArrayBufferView {
    /// Returns underlying ArrayBuffer.
    pub unsafe fn buffer(&self) -> Local<ArrayBuffer> { self.get_buffer().unsafe_as::<ArrayBuffer>() }

    /// Returns underlying ArrayBuffer or SharedArrayBuffer.
    pub unsafe fn get_buffer(&self) -> Local<ArrayBufferBase> {
        let obj = Utils::open_direct_handle_array_buffer_view(self.p());
        let i_isolate = Isolate::Current();
        if is_js_data_view_heap_object(obj.deref().base) {
            let data_view = <DirectHandle<JSDataView>>::with_object(
                cast::<JSDataView, JSArrayBufferView, _, Tagged<JSDataView>>(obj.deref()),
                i_isolate,
            );
            rt::dcheck!(is_js_array_buffer_heap_object(JSArrayBufferView::buffer(&data_view).base));
            Utils::to_local_js_array_buffer(direct_handle_tagged(
                cast::<JSArrayBuffer, JSArrayBuffer, _, Tagged<JSArrayBuffer>>(data_view.buffer()),
                i_isolate,
            ))
        } else if is_js_rab_gsab_data_view_heap_object(obj.deref().base) {
            let data_view = <DirectHandle<JSRabGsabDataView>>::with_object(
                cast::<JSRabGsabDataView, JSArrayBufferView, _, Tagged<JSRabGsabDataView>>(obj.deref()),
                i_isolate,
            );
            rt::dcheck!(is_js_array_buffer_heap_object(JSArrayBufferView::buffer(&data_view).base));
            Utils::to_local_js_array_buffer(direct_handle_tagged(
                cast::<JSArrayBuffer, JSArrayBuffer, _, Tagged<JSArrayBuffer>>(data_view.buffer()),
                i_isolate,
            ))
        } else {
            Utils::to_local::<JSArrayBuffer, _, ArrayBufferBase>(
                cast::<JSTypedArray, JSArrayBufferView, _, Tagged<JSTypedArray>>(obj.deref()).get_buffer(i_isolate),
            )
        }
    }

    /// Copy the contents of the ArrayBufferView's buffer to an embedder defined
    /// memory without additional overhead that calling ArrayBufferView::Buffer
    /// might incur.
    ///
    /// Will write at most min(|byte_length|, byte_length) bytes starting at
    /// byte_offset of the underlying buffer to the memory starting at |dest|.
    /// Returns the number of bytes actually written.
    pub unsafe fn copy_contents(&self, dest: Ptr<rt::c_void>, byte_length: usize) -> usize {
        let bytes_to_copy = byte_length.min(self.byte_length());
        let self_ = Utils::open_direct_handle_array_buffer_view(self.p());
        if bytes_to_copy != 0 {
            let source: Ptr<i8>;
            let is_shared: bool;
            if is_js_typed_array_heap_object(self_.deref().base) {
                let array = cast::<JSTypedArray, JSArrayBufferView, _, Tagged<JSTypedArray>>(self_.deref());
                is_shared = *Ptr::to(&mut array.buffer().is_shared()).value_move();
                source = array.data_ptr().cast();
            } else {
                // DCHECK(i::is_js_data_view(*self) || i::is_js_rab_gsab_data_view(*self));
                let data_view =
                    cast::<JSDataViewOrRabGsabDataView, JSArrayBufferView, _, Tagged<JSDataViewOrRabGsabDataView>>(
                        self_.deref(),
                    );
                is_shared = *Ptr::to(&mut data_view.buffer().is_shared()).value_move();
                source = data_view.data_pointer().cast();
            }
            if is_shared {
                relaxed_memcpy(dest.cast(), source, bytes_to_copy);
            } else {
                rt::memcpy(dest, source.cast::<rt::c_void>(), bytes_to_copy);
            }
        }
        bytes_to_copy
    }

    /// Returns the contents of the ArrayBufferView's buffer as a std::span. If
    /// the contents are on the V8 heap, they get copied into `storage`. Otherwise
    /// a view into the off-heap backing store is returned. The provided storage
    /// should be at least as large as the maximum on-heap size of a TypedArray,
    /// was defined in gn with `typed_array_max_size_in_heap`. The default value is
    /// 64 bytes.
    pub unsafe fn get_contents(&self, storage: span<u8>) -> span<u8> {
        let self_ = Utils::open_direct_handle_array_buffer_view(self.p());
        if self_.is_detached_or_out_of_bounds() {
            return span::new();
        }
        if is_js_typed_array_heap_object(self_.deref().base) {
            let typed_array = cast::<JSTypedArray, JSArrayBufferView, _, Tagged<JSTypedArray>>(self_.deref());
            if typed_array.is_on_heap() {
                // The provided storage does not have enough capacity for the content of
                // the TypedArray.
                let bytes_to_copy = self_.byte_length();
                check_le!(bytes_to_copy, storage.size(), c"bytes_to_copy <= storage.size()");
                let source = typed_array.data_ptr().cast::<u8>();
                rt::memcpy(storage.data().cast::<rt::c_void>(), source.cast::<rt::c_void>(), bytes_to_copy);
                return span::with_first(storage.data(), bytes_to_copy);
            }
            // The TypedArray already has off-heap storage, just return a view on it.
            return span::with_first(typed_array.data_ptr().cast(), typed_array.get_byte_length());
        }
        if is_js_data_view_heap_object(self_.deref().base) {
            let data_view = cast::<JSDataView, JSArrayBufferView, _, Tagged<JSDataView>>(self_.deref());
            return span::with_first(data_view.data_pointer().cast(), data_view.byte_length());
        }
        // Other types of ArrayBufferView always have an off-heap storage.
        // DCHECK(i::is_js_rab_gsab_data_view(*self));
        let data_view = cast::<JSRabGsabDataView, JSArrayBufferView, _, Tagged<JSRabGsabDataView>>(self_.deref());
        span::with_first(data_view.data_pointer().cast(), data_view.get_byte_length())
    }

    /// Returns true if ArrayBufferView's backing ArrayBuffer has already been
    /// allocated.
    pub unsafe fn has_buffer(&self) -> bool {
        let self_ = Utils::open_direct_handle_array_buffer_view(self.p());
        if !is_js_typed_array_heap_object(self_.deref().base) {
            return true;
        }
        let typed_array = cast::<JSTypedArray, JSArrayBufferView, _, DirectHandle<JSTypedArray>>(self_);
        !typed_array.is_on_heap()
    }

    /// Byte offset in |Buffer|.
    pub unsafe fn byte_offset(&self) -> usize {
        let obj = Utils::open_direct_handle_array_buffer_view(self.p());
        if obj.is_detached_or_out_of_bounds() { 0 } else { obj.byte_offset() }
    }

    /// Size of a view in bytes.
    pub unsafe fn byte_length(&self) -> usize {
        let obj = Utils::open_direct_handle_array_buffer_view(self.p()).deref();
        if obj.is_detached_or_out_of_bounds() {
            return 0;
        }
        if is_js_typed_array_heap_object(obj.base) {
            return cast::<JSTypedArray, JSArrayBufferView, _, Tagged<JSTypedArray>>(obj).get_byte_length();
        }
        if is_js_data_view_heap_object(obj.base) {
            return cast::<JSDataView, JSArrayBufferView, _, Tagged<JSDataView>>(obj).byte_length();
        }
        cast::<JSRabGsabDataView, JSArrayBufferView, _, Tagged<JSRabGsabDataView>>(obj).get_byte_length()
    }
}

impl TypedArray {
    /// Number of elements in this typed array
    /// (e.g. for Int16Array, |byte_length|/2).
    pub unsafe fn length(&self) -> usize {
        let obj = Utils::open_direct_handle_typed_array(self.p()).deref();
        if obj.is_detached_or_out_of_bounds() { 0 } else { obj.get_length() }
    }
}

const _: () = assert!(
    TypedArray::MAX_BYTE_LENGTH == JSTypedArray::MAX_BYTE_LENGTH,
    "v8::TypedArray::kMaxByteLength must match i::JSTypedArray::kMaxByteLength"
);

impl BigInt64Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::BigInt64Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_BIGINT64_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_bigint64_array(obj)
    }
}

impl BigUint64Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::BigUint64Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_BIG_UINT64_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_big_uint64_array(obj)
    }
}

impl Float16Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::Float16Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_FLOAT16_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_float16_array(obj)
    }
}

impl Float32Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::Float32Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_FLOAT32_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_float32_array(obj)
    }
}

impl Float64Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::Float64Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_FLOAT64_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_float64_array(obj)
    }
}

impl Int16Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::Int16Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_INT16_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_int16_array(obj)
    }
}

impl Int32Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::Int32Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_INT32_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_int32_array(obj)
    }
}

impl Int8Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::Int8Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_INT8_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_int8_array(obj)
    }
}

impl Uint16Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::Uint16Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_UINT16_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_uint16_array(obj)
    }
}

impl Uint32Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::Uint32Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_UINT32_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_uint32_array(obj)
    }
}

impl Uint8Array {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::Uint8Array::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_UINT8_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_uint8_array(obj)
    }
}

impl Uint8ClampedArray {
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if !Utils::api_check(
            length <= Self::MAX_LENGTH,
            c"v8::Uint8ClampedArray::New(Local<ArrayBufferBase>, size_t, size_t)".p(),
            c"length exceeds max allowed value".p(),
        ) {
            return Local::new();
        }
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let obj = <DirectHandle<JSTypedArray>>::from_handle(i_isolate.factory().new_js_typed_array(
            EXTERNAL_UINT8_CLAMPED_ARRAY,
            buffer,
            byte_offset,
            length,
            false,
        ));
        Utils::to_local_uint8_clamped_array(obj)
    }
}

rt::forward!(Float32Array as test_api_array_buffer::Make: make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Float32Array> = Self::make);
rt::forward!(Float64Array as test_api_array_buffer::Make: make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Float64Array> = Self::make);
rt::forward!(Int16Array as test_api_array_buffer::Make: make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Int16Array> = Self::make);
rt::forward!(Int32Array as test_api_array_buffer::Make: make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Int32Array> = Self::make);
rt::forward!(Int8Array as Make_2: make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Int8Array> = Self::make);
rt::forward!(Uint16Array as test_api_array_buffer::Make: make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Uint16Array> = Self::make);
rt::forward!(Uint32Array as test_api_array_buffer::Make: make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Uint32Array> = Self::make);
rt::forward!(Uint8Array as Make_2: make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Uint8Array> = Self::make);
rt::forward!(Uint8ClampedArray as Make_2: make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Uint8ClampedArray> = Self::make);

impl DataView {
    /// TODO(v8:11111): Support creating length tracking DataViews via the API.
    pub unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, byte_length: usize) -> Local<Self> {
        let buffer = Utils::open_direct_handle_array_buffer_base(array_buffer.deref());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let obj = cast::<JSDataView, JSDataViewOrRabGsabDataView, _, Handle_2<JSDataView>>(
            i_isolate.factory().new_js_data_view_or_rab_gsab_data_view(buffer, byte_offset, byte_length, false),
        );
        Utils::to_local::<JSDataView, _, Self>(obj)
    }
}

impl SharedArrayBuffer {
    /// Create a new SharedArrayBuffer. Allocate |byte_length| bytes, which are
    /// either zero-initialized or uninitialized. Allocated memory will be owned by
    /// a created SharedArrayBuffer and will be deallocated when it is
    /// garbage-collected, unless the object is externalized.
    pub unsafe fn make_usize(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        byte_length: usize,
        initialization_mode: BackingStoreInitializationMode,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::scoped!(unique_ptr<backing_store::BackingStore, default_delete<backing_store::BackingStore>>, backing_store = backing_store::BackingStore::allocate(i_isolate, byte_length, SharedFlag::new(true), get_initialized_flag(initialization_mode)));
        if !backing_store.to_bool() {
            V8::fatal_process_out_of_memory(i_isolate, c"v8::SharedArrayBuffer::New".p(), NO_OOM_DETAILS.p());
        }
        let obj = <DirectHandle<JSArrayBuffer>>::from_handle(
            i_isolate.factory().new_js_shared_array_buffer(shared_ptr::from_unique_ptr(backing_store.p())),
        );
        Utils::to_local_shared(obj)
    }
}

rt::forward!(SharedArrayBuffer as Make: make(v8_isolate: Ptr<v8_isolate::Isolate>, byte_length: usize, initialization_mode: BackingStoreInitializationMode) -> Local<SharedArrayBuffer> = Self::make_usize);

impl SharedArrayBuffer {
    /// Create a new SharedArrayBuffer. Allocate |byte_length| bytes, which are
    /// either zero-initialized or uninitialized. Allocated memory will be owned by
    /// a created SharedArrayBuffer and will be deallocated when it is
    /// garbage-collected, unless the object is externalized.  If allocation
    /// fails, the Maybe returned will be empty.
    pub unsafe fn maybe_new(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        byte_length: usize,
        initialization_mode: BackingStoreInitializationMode,
    ) -> MaybeLocal<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::scoped!(unique_ptr<backing_store::BackingStore, default_delete<backing_store::BackingStore>>, backing_store = backing_store::BackingStore::allocate(i_isolate, byte_length, SharedFlag::new(true), get_initialized_flag(initialization_mode)));
        if !backing_store.to_bool() {
            return MaybeLocal::new();
        }
        let obj = <DirectHandle<JSArrayBuffer>>::from_handle(
            i_isolate.factory().new_js_shared_array_buffer(shared_ptr::from_unique_ptr(backing_store.p())),
        );
        MaybeLocal::from_local(Utils::to_local_shared(obj))
    }

    /// Create a new SharedArrayBuffer with an existing backing store.
    /// The created array keeps a reference to the backing store until the array
    /// is garbage collected. Note that the is_external bit does not affect this
    /// reference from the array to the backing store.
    ///
    /// In future is_external bit will be removed. Until then the bit is set as
    /// follows. If the backing store does not own the underlying buffer, then
    /// the array is created in externalized state. Otherwise, the array is created
    /// in internalized state. In the latter case the array can be transitioned
    /// to the externalized state using externalize(backing_store).
    pub unsafe fn make(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        mut backing_store: shared_ptr<BackingStore>,
    ) -> Local<Self> {
        let _backing_store = rt::guard(backing_store.p());
        check_implies!(
            backing_store.byte_length() != 0,
            !backing_store.data().is_null(),
            c"backing_store->ByteLength() != 0 implies backing_store->Data() != nullptr"
        );
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::scoped!(
            shared_ptr<backing_store::BackingStore>,
            i_backing_store = to_internal(shared_ptr::from_shared_ptr_copy(backing_store))
        );
        Utils::api_check(
            *Ptr::to(&mut i_backing_store.is_shared()).value_move(),
            c"v8::SharedArrayBuffer::New".p(),
            c"Cannot construct SharedArrayBuffer with BackingStore of ArrayBuffer".p(),
        );
        let obj = <DirectHandle<JSArrayBuffer>>::from_handle(
            i_isolate.factory().new_js_shared_array_buffer(shared_ptr::new_move(i_backing_store.p())),
        );
        Utils::to_local_shared(obj)
    }

    /// Returns a new standalone BackingStore that is allocated using the array
    /// buffer allocator of the isolate. The allocation can either be zero
    /// initialized, or uninitialized. The result can be later passed to
    /// SharedArrayBuffer::New.
    ///
    /// If the allocator returns nullptr, then the function may cause GCs in the
    /// given isolate and re-try the allocation.
    ///
    /// If on_failure is OutOfMemory and GCs do not help, then the function will
    /// crash with an out-of-memory error.
    ///
    /// Otherwise, if on_failure is ReturnNull and GCs do not help (or the
    /// byte_length is so large that the allocation cannot succeed), then a null
    /// result is returned.
    pub unsafe fn new_backing_store(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        byte_length: usize,
        initialization_mode: BackingStoreInitializationMode,
        on_failure: BackingStoreOnFailureMode,
    ) -> unique_ptr<BackingStore, default_delete<BackingStore>> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        if matches!(on_failure, BackingStoreOnFailureMode::OutOfMemory) {
            Utils::api_check(
                byte_length <= JSArrayBuffer::MAX_BYTE_LENGTH,
                c"v8::SharedArrayBuffer::NewBackingStore".p(),
                c"Cannot construct SharedArrayBuffer, requested length is too big".p(),
            );
        } else if byte_length > JSArrayBuffer::MAX_BYTE_LENGTH {
            return unique_ptr::new();
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::scoped!(unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>, backing_store = unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::from_unique_ptr(Ptr::to(&mut rt::scoped(backing_store::BackingStore::allocate(i_isolate, byte_length, SharedFlag::new(true), get_initialized_flag(initialization_mode))).0)));
        if !backing_store.to_bool() {
            if matches!(on_failure, BackingStoreOnFailureMode::OutOfMemory) {
                V8::fatal_process_out_of_memory(
                    i_isolate,
                    c"v8::SharedArrayBuffer::NewBackingStore".p(),
                    NO_OOM_DETAILS.p(),
                );
            } else {
                rt::dcheck!(matches!(on_failure, BackingStoreOnFailureMode::ReturnNull));
                return unique_ptr::new();
            }
        }
        unique_ptr::with_ptr(backing_store.release().cast())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a new standalone BackingStore that takes over the ownership of
    /// the given buffer. The destructor of the BackingStore invokes the given
    /// deleter callback.
    ///
    /// The result can be later passed to SharedArrayBuffer::New. The raw pointer
    /// to the buffer must not be passed again to any V8 functions.
    pub unsafe fn new_backing_store_void(
        data: Ptr<rt::c_void>,
        byte_length: usize,
        deleter: Option<unsafe fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: Ptr<rt::c_void>,
    ) -> unique_ptr<BackingStore, default_delete<BackingStore>> {
        let _cmp = byte_length <= JSArrayBuffer::MAX_BYTE_LENGTH;
        rt::check!(_cmp, v8_fatal, c"byte_length <= i::JSArrayBuffer::kMaxByteLength");
        rt::scoped!(unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>, backing_store = unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::from_unique_ptr(Ptr::to(&mut rt::scoped(backing_store::BackingStore::wrap_allocation(data, byte_length, deleter, deleter_data, SharedFlag::new(true))).0)));
        unique_ptr::with_ptr(backing_store.release().cast())
    }
}

impl v8_primitive::Symbol {
    /// Create a symbol. If description is not empty, it will be used as the
    /// description.
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, name: Local<v8_primitive::String>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let result = <DirectHandle<Symbol>>::from_handle(i_isolate.factory().new_symbol(AllocationType::Old));
        if !name.base.is_empty() {
            result.set_description(
                TaggedUnion::from_tagged(Utils::open_direct_handle_string(name.deref()).deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Utils::to_local_symbol(result)
    }

    /// Access global symbol registry.
    /// Note that symbols created this way are never collected, so
    /// they should only be used for statically fixed properties.
    /// Also, there is only one global name space for the descriptions used as
    /// keys.
    /// To minimize the potential for clashes, use qualified names as keys.
    pub unsafe fn for_(v8_isolate: Ptr<v8_isolate::Isolate>, name: Local<v8_primitive::String>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let i_name = Utils::open_handle_ptr(name.deref());
        Utils::to_local_symbol(i_isolate.symbol_for(RootIndex::PublicSymbolTable, i_name, false))
    }

    /// Retrieve a global symbol. Similar to |for|, but using a separate
    /// registry that is not accessible by (and cannot clash with) JavaScript code.
    pub unsafe fn for_api(v8_isolate: Ptr<v8_isolate::Isolate>, name: Local<v8_primitive::String>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let i_name = Utils::open_handle_ptr(name.deref());
        Utils::to_local_symbol(i_isolate.symbol_for(RootIndex::ApiSymbolTable, i_name, false))
    }

    pub unsafe fn get_async_dispose(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().async_dispose_symbol())
    }

    /// Well-known symbols
    pub unsafe fn get_async_iterator(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().async_iterator_symbol())
    }

    pub unsafe fn get_dispose(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().dispose_symbol())
    }

    pub unsafe fn get_has_instance(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().has_instance_symbol())
    }

    pub unsafe fn get_is_concat_spreadable(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().is_concat_spreadable_symbol())
    }

    pub unsafe fn get_iterator(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().iterator_symbol())
    }

    pub unsafe fn get_match(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().match_symbol())
    }

    pub unsafe fn get_replace(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().replace_symbol())
    }

    pub unsafe fn get_search(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().search_symbol())
    }

    pub unsafe fn get_split(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().split_symbol())
    }

    pub unsafe fn get_to_primitive(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().to_primitive_symbol())
    }

    pub unsafe fn get_to_string_tag(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().to_string_tag_symbol())
    }

    pub unsafe fn get_unscopables(v8_isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        Utils::to_local::<Symbol, _, Self>(i_isolate.factory().unscopables_symbol())
    }
}

impl Private {
    /// Create a private symbol. If name is not empty, it will be the description.
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, name: Local<v8_primitive::String>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let symbol = <DirectHandle<Symbol>>::from_handle(i_isolate.factory().new_private_symbol(AllocationType::Old));
        if !name.base.is_empty() {
            symbol.set_description(
                TaggedUnion::from_tagged(Utils::open_direct_handle_string(name.deref()).deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let result = Utils::to_local_symbol(symbol);
        result.unsafe_as::<Self>()
    }

    /// Retrieve a global private symbol. If a symbol with this name has not
    /// been retrieved in the same isolate before, it is created.
    /// Note that private symbols created this way are never collected, so
    /// they should only be used for statically fixed properties.
    /// Also, there is only one global name space for the names used as keys.
    /// To minimize the potential for clashes, use qualified names as keys,
    /// e.g., "Class#property".
    pub unsafe fn for_api(v8_isolate: Ptr<v8_isolate::Isolate>, name: Local<v8_primitive::String>) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let i_name = Utils::open_handle_ptr(name.deref());
        let result = Utils::to_local_symbol(i_isolate.symbol_for(RootIndex::ApiPrivateSymbolTable, i_name, true));
        result.unsafe_as::<Self>()
    }
}

impl v8_primitive::Number {
    pub unsafe fn new_from_int32(v8_isolate: Ptr<v8_isolate::Isolate>, value: i32) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let result =
            DirectHandle::<Object, Handle<Object>>::from_handle_number(i_isolate.factory().new_number_from_int(value));
        Utils::number_to_local(result)
    }

    pub unsafe fn new_from_uint32(v8_isolate: Ptr<v8_isolate::Isolate>, value: u32) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let result = DirectHandle::<Object, Handle<Object>>::from_handle_number(
            i_isolate.factory().new_number_from_uint_young(value),
        );
        Utils::number_to_local(result)
    }

    pub unsafe fn make_f64(v8_isolate: Ptr<v8_isolate::Isolate>, mut value: f64) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        if isnan_f64(value) {
            // Introduce only canonical NaN value into the VM, to avoid signaling NaNs.
            value = f64::NAN;
        }
        let result =
            DirectHandle::<Object, Handle<Object>>::from_handle_number(i_isolate.factory().new_number_young(value));
        Utils::number_to_local(result)
    }
}

impl Integer {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, value: i32) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if Smi::is_valid(value) {
            return Utils::integer_to_local(DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(Smi::from_int(value).base),
                i_isolate,
            ));
        }
        let result = DirectHandle::<Object, Handle<Object>>::from_handle_number(
            i_isolate.factory().new_number_young(value as f64),
        );
        Utils::integer_to_local(result)
    }

    pub unsafe fn new_from_unsigned(v8_isolate: Ptr<v8_isolate::Isolate>, value: u32) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let fits_into_int32_t = (value & (1 << 31)) == 0;
        if fits_into_int32_t {
            return Self::make(v8_isolate, value as i32);
        }
        let result = DirectHandle::<Object, Handle<Object>>::from_handle_number(
            i_isolate.factory().new_number_young(value as f64),
        );
        Utils::integer_to_local(result)
    }
}

impl v8_primitive::BigInt {
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, value: isize) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let result =
            <DirectHandle<BigInt>>::from_handle(BigInt::from_int64_isolate(i_isolate, value, AllocationType::Young));
        Utils::to_local_bigint(result)
    }

    pub unsafe fn new_from_unsigned(v8_isolate: Ptr<v8_isolate::Isolate>, value: usize) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let result =
            <DirectHandle<BigInt>>::from_handle(BigInt::from_uint64_isolate(i_isolate, value, AllocationType::Young));
        Utils::to_local_bigint(result)
    }

    /// Creates a new BigInt object using a specified sign bit and a
    /// specified list of digits/words.
    /// The resulting number is calculated as:
    ///
    /// (-1)^sign_bit * (words[0] * (2^64)^0 + words[1] * (2^64)^1 + ...)
    pub unsafe fn new_from_words(
        context: Local<Context>,
        sign_bit: i32,
        word_count: i32,
        words: Ptr<usize>,
    ) -> MaybeLocal<Self> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<InternalEscapableScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_BigInt_NewFromWords
            )
        );
        api_scope.escape_maybe_value::<MaybeDirectHandle<BigInt>, Self, Handle_2<BigInt>>(BigInt::from_words64(
            i_isolate,
            sign_bit,
            word_count as u32,
            words,
        ))
    }

    /// Returns the value of this BigInt as an unsigned 64-bit integer.
    /// If `lossless` is provided, it will reflect whether the return value was
    /// truncated or wrapped around. In particular, it is set to `false` if this
    /// BigInt is negative.
    pub unsafe fn uint64_value(&self, lossless: Ptr<bool>) -> usize {
        Utils::open_direct_handle_bigint(self.p()).as_uint64(lossless)
    }

    /// Returns the value of this BigInt as a signed 64-bit integer.
    /// If `lossless` is provided, it will reflect whether this BigInt was
    /// truncated or not.
    pub unsafe fn int64_value(&self, lossless: Ptr<bool>) -> isize {
        Utils::open_direct_handle_bigint(self.p()).as_int64(lossless)
    }

    /// Returns the number of 64-bit words needed to store the result of
    /// to_words_array().
    pub unsafe fn word_count(&self) -> i32 { Utils::open_direct_handle_bigint(self.p()).words64_count() as i32 }

    /// Writes the contents of this BigInt to a specified memory location.
    /// `sign_bit` must be provided and will be set to 1 if this BigInt is
    /// negative.
    /// `*word_count` has to be initialized to the length of the `words` array.
    /// Upon return, it will be set to the actual number of words that would
    /// be needed to store this BigInt (i.e. the return value of `word_count()`).
    pub unsafe fn to_words_array(&self, sign_bit: Ptr<i32>, word_count: Ptr<i32>, words: Ptr<usize>) {
        // TODO(saelo): consider migrating the public API to also use uint32_t or
        // size_t for length and count values.
        let mut unsigned_word_count = *word_count as u32;
        Utils::open_direct_handle_bigint(self.p()).to_words_array64(sign_bit, unsigned_word_count.p(), words);
        *word_count.m() = checked_cast_i32_u32(unsigned_word_count);
    }
}

impl v8_isolate::Isolate {
    pub unsafe fn adjust_amount_of_external_allocated_memory_impl(&self, change_in_bytes: isize) -> isize {
        // Try to check for unreasonably large or small values from the embedder;
        if V8_FLAGS.external_memory_max_reasonable_size.to_value() > 0 {
            let max_reasonable_bytes = V8_FLAGS.external_memory_max_reasonable_size.to_value() as isize * GB as isize;
            let min_reasonable_bytes = -max_reasonable_bytes;
            check_le!(min_reasonable_bytes, change_in_bytes, c"kMinReasonableBytes <= change_in_bytes");
            check_lt!(change_in_bytes, max_reasonable_bytes, c"change_in_bytes < kMaxReasonableBytes");
        }
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().update_external_memory(change_in_bytes) as isize
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This triggers garbage collections until either `allocate` succeeds, or
    /// until v8 gives up and triggers an OOM error.
    pub unsafe fn retry_custom_allocate(&self, allocate: Ptr<function_3<bool>>) -> bool {
        let heap = self.p().cast::<Isolate>().heap_mut();
        heap.allocator().retry_custom_allocate(
            rt::function_ref!(move || allocate.call()),
            AllocationType::Old,
            GarbageCollectionReason::AllocationFailure,
        )
    }
}

impl v8_isolate::IsolateGroup {
    /// The isolate_group pointer should be already acquired.
    pub unsafe fn construct(&self, isolate_group: Ptr<Ptr<IsolateGroup>>) {
        self.m().isolate_group = *isolate_group;
        rt::dcheck!(!self.isolate_group.is_null());
    }

    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().isolate_group = other.isolate_group;
        if !self.isolate_group.is_null() {
            self.isolate_group.acquire();
        }
    }

    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() != other && self.isolate_group != other.isolate_group {
            if !self.isolate_group.is_null() {
                self.isolate_group.release();
            }
            self.m().isolate_group = other.isolate_group;
            if !self.isolate_group.is_null() {
                self.isolate_group.acquire();
            }
        }
        self.p()
    }

    pub unsafe fn destroy(&self) {
        if !self.isolate_group.is_null() {
            self.isolate_group.release();
        }
    }

    /// Get the default isolate group. If this V8's build configuration only
    /// supports a single group, this is a reference to that single group.
    /// Otherwise this is a group like any other, distinguished only
    /// in that it is the first group.
    pub unsafe fn get_default(ret: Ptr<Self>) { ret.construct(Ptr::to(&mut IsolateGroup::acquire_default())); }

    /// Return true if new isolate groups can be created at run-time, or false if
    /// all isolates must be in the same group.
    pub unsafe fn can_create_new_groups() -> bool { IsolateGroup::can_create_new_groups() }

    /// Create a new isolate group. If this V8's build configuration only supports
    /// a single group, abort.
    pub unsafe fn create(ret: Ptr<Self>) { ret.construct(Ptr::to(&mut IsolateGroup::make())); }

    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().isolate_group = other.isolate_group;
        other.m().isolate_group = Ptr::null();
    }

    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        if !self.isolate_group.is_null() {
            self.isolate_group.release();
        }
        self.m().isolate_group = other.isolate_group;
        other.m().isolate_group = Ptr::null();
        self.p()
    }
}

impl v8_isolate::Isolate {
    /// Returns heap profiler for this isolate. Will return NULL until the isolate
    /// is initialized.
    pub unsafe fn get_heap_profiler(&self) -> Ptr<HeapProfiler> {
        let heap_profiler = self.p().cast::<Isolate>().heap_mut().heap_profiler();
        heap_profiler.cast()
    }

    /// Tells the VM whether the embedder is idle or not.
    pub unsafe fn set_idle(&self, is_idle: bool) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_idle(is_idle);
    }

    /// Returns the ArrayBuffer::Allocator used in this isolate.
    pub unsafe fn get_array_buffer_allocator(&self) -> Ptr<v8_array_buffer::ArrayBufferAllocator> {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.array_buffer_allocator()
    }

    /// Returns true if this isolate has a current context.
    pub unsafe fn in_context(&self) -> bool {
        let i_isolate = self.p().cast::<Isolate>();
        !i_isolate.context().base.is_null()
    }

    /// Clears the set of objects held strongly by the heap. This set of
    /// objects are originally built when a WeakRef is created or
    /// successfully dereferenced.
    ///
    /// This is invoked automatically after microtasks are run. See
    /// MicrotasksPolicy for when microtasks are run.
    ///
    /// This needs to be manually invoked only if the embedder is manually running
    /// microtasks via a custom MicrotaskQueue class's perform_checkpoint. In that
    /// case, it is the embedder's responsibility to make this call at a time which
    /// does not interrupt synchronous ECMAScript code execution.
    pub unsafe fn clear_kept_objects(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.clear_kept_objects();
    }

    /// Returns the context of the currently running JavaScript, or the context
    /// on the top of the stack if no JavaScript is running.
    pub unsafe fn get_current_context(&self) -> Local<Context> {
        let i_isolate = self.p().cast::<Isolate>();
        let context = i_isolate.context();
        if context.base.is_null() {
            return Local::new();
        }
        let native_context = context.native_context();
        Utils::to_local_native_context(direct_handle_tagged(native_context, i_isolate))
    }

    /// Returns either the last context entered through V8's C++ API, or the
    /// context of the currently running microtask while processing microtasks.
    /// If a context is entered while executing a microtask, that context is
    /// returned.
    /// TODO(ishell): rename back to GetEnteredContext().
    pub unsafe fn get_entered_or_microtask_context(&self) -> Local<Context> {
        let i_isolate = self.p().cast::<Isolate>();
        let last = i_isolate.handle_scope_implementer().last_entered_context();
        if last.is_null() {
            return Local::new();
        }
        Utils::to_local_native_context(last)
    }

    /// Returns the Context that corresponds to the Incumbent realm in HTML spec.
    /// https://html.spec.whatwg.org/multipage/webappapis.html#incumbent
    pub unsafe fn get_incumbent_context(&self) -> Local<Context> {
        let i_isolate = self.p().cast::<Isolate>();
        let context = i_isolate.get_incumbent_context();
        Utils::to_local_native_context(context)
    }

    /// Returns the host defined options set for currently running script or
    /// module, if available.
    pub unsafe fn get_current_host_defined_options(&self) -> MaybeLocal<Data> {
        let i_isolate = self.p().cast::<Isolate>();
        let mut script = <DirectHandle<Script>>::new();
        if !i_isolate.current_referrer_script().to_handle(script.p()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(to_api_handle::<Data>(DirectHandle::from_direct_handle_fixed_array(
            direct_handle_tagged(script.host_defined_options(), i_isolate),
        )))
    }

    pub unsafe fn throw_error_string(&self, message: Local<v8_primitive::String>) -> Local<Value> {
        self.throw_exception(Exception::error(message, Local::new()))
    }

    /// Schedules an exception to be thrown when returning to JavaScript.  When an
    /// exception has been scheduled it is illegal to invoke any JavaScript
    /// operation; the caller must return immediately and only after the exception
    /// has been handled does it become legal to invoke JavaScript operations.
    pub unsafe fn throw_exception(&self, value: Local<Value>) -> Local<Value> {
        let i_isolate = self.p().cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8BasicScope::new(i_isolate));
        i_isolate.clear_internal_exception();
        // If we're passed an empty handle, we throw an undefined exception
        // to deal more gracefully with out of memory situations.
        if value.base.is_empty() {
            i_isolate.throw(
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base),
                Ptr::null(),
                false,
            );
        } else {
            i_isolate.throw(Utils::open_direct_handle_data(value.deref().cast()).deref_object(), Ptr::null(), false);
        }
        Local::from_local_primitive(undefined(i_isolate.cast()))
    }

    /// Returns true if an exception was thrown but not processed yet by an
    /// exception handler on JavaScript side or by v8::TryCatch handler.
    ///
    /// This is an experimental feature and may still change significantly.
    pub unsafe fn has_pending_exception(&self) -> bool {
        let i_isolate = self.p().cast::<Isolate>();
        if i_isolate.has_exception() {
            return true;
        }
        let try_catch_handler = i_isolate.thread_local_top_mut().try_catch_handler;
        !try_catch_handler.is_null() && try_catch_handler.has_caught()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// \copydoc add_gc_prologue_callback(GCCallback, GCType)
    ///
    /// \param data Additional data that should be passed to the callback.
    pub unsafe fn add_gc_prologue_callback_void(
        &self,
        callback: Option<unsafe fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
        gc_type: GCType,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().add_gc_prologue_callback(callback, gc_type, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// \copydoc add_gc_prologue_callback(GCCallback)
    ///
    /// \param data Additional data that was used to install the callback.
    pub unsafe fn remove_gc_prologue_callback_with_data(
        &self,
        callback: Option<unsafe fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().remove_gc_prologue_callback(callback, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// \copydoc add_gc_epilogue_callback(GCCallback, GCType)
    ///
    /// \param data Additional data that should be passed to the callback.
    pub unsafe fn add_gc_epilogue_callback_void(
        &self,
        callback: Option<unsafe fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
        gc_type: GCType,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().add_gc_epilogue_callback(callback, gc_type, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// \copydoc remove_gc_epilogue_callback(GCCallback)
    ///
    /// \param data Additional data that was used to install the callback.
    pub unsafe fn remove_gc_epilogue_callback_with_data(
        &self,
        callback: Option<unsafe fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().remove_gc_epilogue_callback(callback, data);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn call_gc_callback_without_data_plain(
    p0: *mut v8_isolate::Isolate,
    p1: GCType,
    p2: GCCallbackFlags,
    p3: *mut rt::c_void,
) {
    call_gc_callback_without_data(Ptr::new(p0), p1, p2, Ptr::new(p3))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn call_gc_callback_without_data(
    v8_isolate: Ptr<v8_isolate::Isolate>,
    type_: GCType,
    flags: GCCallbackFlags,
    data: Ptr<rt::c_void>,
) {
    rt::known(rt::fn_from_address::<Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(
        data.raw() as usize
    ))(v8_isolate.raw(), type_, flags);
}

impl v8_isolate::Isolate {
    #[cfg(not(feature = "libv8.so"))]
    /// Enables the host application to receive a notification before a
    /// garbage collection.
    ///
    /// \param callback The callback to be invoked. The callback is allowed to
    ///    allocate but invocation is not re-entrant: a callback triggering
    ///    garbage collection will not be called again. JS execution is prohibited
    ///    from these callbacks. A single callback may only be registered once.
    /// \param gc_type_filter A filter in case it should be applied.
    pub unsafe fn add_gc_prologue_callback(
        &self,
        callback: Option<unsafe fn(*mut Self, GCType, GCCallbackFlags)>,
        gc_type: GCType,
    ) {
        let data = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        self.add_gc_prologue_callback_void(Some(call_gc_callback_without_data_plain), data, gc_type);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This function removes a callback which was added by
    /// `add_gc_prologue_callback`.
    ///
    /// \param callback the callback to remove.
    pub unsafe fn remove_gc_prologue_callback(&self, callback: Option<unsafe fn(*mut Self, GCType, GCCallbackFlags)>) {
        let data = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        self.remove_gc_prologue_callback_with_data(Some(call_gc_callback_without_data_plain), data);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Enables the host application to receive a notification after a
    /// garbage collection.
    ///
    /// \copydetails add_gc_prologue_callback(GCCallback, GCType)
    pub unsafe fn add_gc_epilogue_callback(
        &self,
        callback: Option<unsafe fn(*mut Self, GCType, GCCallbackFlags)>,
        gc_type: GCType,
    ) {
        let data = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        self.add_gc_epilogue_callback_void(Some(call_gc_callback_without_data_plain), data, gc_type);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This function removes a callback which was added by
    /// `add_gc_epilogue_callback`.
    ///
    /// \param callback the callback to remove.
    pub unsafe fn remove_gc_epilogue_callback(&self, callback: Option<unsafe fn(*mut Self, GCType, GCCallbackFlags)>) {
        let data = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        self.remove_gc_epilogue_callback_with_data(Some(call_gc_callback_without_data_plain), data);
    }

    /// Sets an embedder roots handle that V8 should consider when performing
    /// non-unified heap garbage collections. The intended use case is for setting
    /// a custom handler after invoking `attach_cpp_heap()`.
    ///
    /// V8 does not take ownership of the handler.
    pub unsafe fn set_embedder_roots_handler(&self, handler: Ptr<EmbedderRootsHandler>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().set_embedder_roots_handler(handler);
    }

    /// \returns the C++ heap managed by V8.
    pub unsafe fn get_cpp_heap(&self) -> Ptr<CppHeap> {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap().cpp_heap()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets a callback on the isolate that gets called when the CppHeap gets
    /// detached. The callback can then either take ownership of the CppHeap, or
    /// the CppHeap gets deallocated.
    pub unsafe fn set_release_cpp_heap_callback_for_testing(&self, callback: Option<unsafe fn(usize)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_release_cpp_heap_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback that tells V8 how much memory is currently allocated
    /// externally of the V8 heap. Ideally this memory is somehow connected to V8
    /// objects and may get freed-up when the corresponding V8 objects get
    /// collected by a V8 garbage collection.
    pub unsafe fn set_get_externally_allocated_memory_in_bytes_callback(&self, callback: Option<unsafe fn() -> usize>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().set_get_externally_allocated_memory_in_bytes_callback(callback);
    }

    /// Forcefully terminate the current thread of JavaScript execution
    /// in the given isolate.
    ///
    /// This method can be used by any thread even if that thread has not
    /// acquired the V8 lock with a Locker object.
    pub unsafe fn terminate_execution(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.stack_guard().request_terminate_execution();
    }

    /// Is V8 terminating JavaScript execution.
    ///
    /// Returns true if JavaScript execution is currently terminating
    /// because of a call to terminate_execution.  In that case there are
    /// still JavaScript frames on the stack and the termination
    /// exception is still active.
    pub unsafe fn is_execution_terminating(&self) -> bool {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.is_execution_terminating()
    }

    /// Resume execution capability in the given isolate, whose execution
    /// was previously forcefully terminated using terminate_execution().
    ///
    /// When execution is forcefully terminated using terminate_execution(),
    /// the isolate can not resume execution until all JavaScript frames
    /// have propagated the uncatchable exception which is generated.  This
    /// method allows the program embedding the engine to handle the
    /// termination event and resume execution capability, even if
    /// JavaScript frames remain on the stack.
    ///
    /// This method can be used by any thread even if that thread has not
    /// acquired the V8 lock with a Locker object.
    pub unsafe fn cancel_terminate_execution(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.stack_guard().clear_terminate_execution();
        i_isolate.cancel_terminate_execution();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Request V8 to interrupt long running JavaScript code and invoke
    /// the given |callback| passing the given |data| to it. After |callback|
    /// returns control will be returned to the JavaScript code.
    /// There may be a number of interrupt requests in flight.
    /// Can be called from another thread without acquiring a |Locker|.
    /// Registered |callback| must not reenter interrupted Isolate.
    pub unsafe fn request_interrupt(
        &self,
        callback: Option<unsafe fn(*mut Self, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.request_interrupt(callback, data);
    }

    /// Returns true if there is ongoing background work within V8 that will
    /// eventually post a foreground task, like asynchronous WebAssembly
    /// compilation.
    pub unsafe fn has_pending_background_tasks(&self) -> bool {
        let i_isolate = self.p().cast::<Isolate>();
        get_wasm_engine().has_running_compile_job(i_isolate)
    }

    /// Request garbage collection in this Isolate. It is only valid to call this
    /// function if --expose_gc was specified.
    ///
    /// This should only be used for testing purposes and not to enforce a garbage
    /// collection schedule. It has strong negative impact on the garbage
    /// collection performance. Use memory_pressure_notification() instead to
    /// influence the garbage collection schedule.
    pub unsafe fn request_garbage_collection_for_testing(&self, type_: GarbageCollectionType) {
        Utils::api_check(
            V8_FLAGS.expose_gc.to_value(),
            c"v8::Isolate::RequestGarbageCollectionForTesting".p(),
            c"Must use --expose-gc".p(),
        );
        // The embedder must have entered the isolate (via `Isolate::Scope`) such that
        // the GC can get the "current" isolate from TLS.
        rt::dcheck!(self.p() == Self::try_get_current());
        if matches!(type_, GarbageCollectionType::MinorGarbageCollection) {
            self.p().cast::<Isolate>().heap_mut().collect_garbage(
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::Testing,
                GC_CALLBACK_FLAG_FORCED,
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        } else {
            rt::dcheck!(matches!(type_, GarbageCollectionType::FullGarbageCollection));
            self.p().cast::<Isolate>().heap_mut().precise_collect_all_garbage(
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::Testing,
                GC_CALLBACK_FLAG_FORCED,
            );
        }
    }

    /// Request garbage collection with a specific embedderstack state in this
    /// Isolate. It is only valid to call this function if --expose_gc was
    /// specified.
    ///
    /// This should only be used for testing purposes and not to enforce a garbage
    /// collection schedule. It has strong negative impact on the garbage
    /// collection performance. Use memory_pressure_notification() instead to
    /// influence the garbage collection schedule.
    pub unsafe fn request_garbage_collection_for_testing_with_stack_state(
        &self,
        type_: GarbageCollectionType,
        mut stack_state: EmbedderStackState,
    ) {
        rt::scoped!(OptionalEmbedderStackStateScope, stack_scope = OptionalEmbedderStackStateScope::new());
        if matches!(type_, GarbageCollectionType::FullGarbageCollection) {
            stack_scope.emplace_with_3_args::<EmbedderStackStateOrigin, Ptr<EmbedderStackState>, Heap, EmbedderStackStateOrigin, EmbedderStackState, Heap>(Ptr::to(&mut self.p().cast::<Isolate>().heap_mut()), Ptr::to(&mut EmbedderStackStateOrigin::ExplicitInvocation), stack_state.p());
        }
        self.request_garbage_collection_for_testing(type_);
    }

    /// Returns the entered isolate for the current thread or NULL in
    /// case there is no current isolate.
    ///
    /// This method must not be invoked before V8::Initialize() was invoked.
    pub unsafe fn get_current() -> Ptr<Self> {
        let i_isolate = Isolate::Current();
        i_isolate.cast()
    }

    /// Returns the entered isolate for the current thread or NULL in
    /// case there is no current isolate.
    ///
    /// No checks are performed by this method.
    pub unsafe fn try_get_current() -> Ptr<Self> {
        let i_isolate = Isolate::try_get_current();
        i_isolate.cast()
    }

    /// Return true if this isolate is currently active.
    pub unsafe fn is_current(&self) -> bool { self.p().cast::<Isolate>().is_current() }

    /// Allocates a new isolate but does not initialize it. Does not change the
    /// currently entered isolate.
    ///
    /// Only Isolate::get_data() and Isolate::set_data(), which access the
    /// embedder-controlled parts of the isolate, as well as Isolate::get_group(),
    /// are allowed to be called on the uninitialized isolate. To initialize the
    /// isolate, call `Isolate::Initialize()` or initialize a `SnapshotCreator`.
    ///
    /// When an isolate is no longer used its resources should be freed
    /// by calling Dispose().  Using the delete operator is not allowed.
    ///
    /// V8::Initialize() must have run prior to this.
    pub unsafe fn allocate() -> Ptr<Self> {
        rt::object!(t = v8_isolate::IsolateGroup::get_default());
        Self::allocate_with_group(t)
    }

    pub unsafe fn allocate_with_group(group: Ptr<v8_isolate::IsolateGroup>) -> Ptr<Self> {
        let isolate_group = group.isolate_group.acquire();
        Isolate::make_with_group(isolate_group).cast()
    }

    /// Return the group for this isolate.
    pub unsafe fn get_group(&self, ret: Ptr<v8_isolate::IsolateGroup>) {
        let i_isolate = self.p().cast::<Isolate>();
        ret.construct(Ptr::to(&mut i_isolate.isolate_group().acquire()));
    }
}

impl CreateParams {
    pub unsafe fn construct(&self) {
        self.m().code_event_handler = None;
        self.m().constraints = ResourceConstraints::new();
        self.m().snapshot_blob = Ptr::null();
        self.m().counter_lookup_callback = None;
        self.m().create_histogram_callback = None;
        self.m().add_histogram_sample_callback = None;
        self.m().array_buffer_allocator = Ptr::null();
        self.m().array_buffer_allocator_shared = <shared_ptr<v8_array_buffer::ArrayBufferAllocator>>::new();
        self.m().external_references = Ptr::null();
        self.m().allow_atomics_wait = true;
        self.m().fatal_error_callback = None;
        self.m().oom_error_callback = None;
        self.m().cpp_heap = Ptr::null();
    }

    pub unsafe fn destroy(&self) { self.array_buffer_allocator_shared.destroy(); }
}

impl v8_isolate::Isolate {
    #[cfg(not(feature = "libv8.so"))]
    /// Initialize an Isolate previously allocated by Isolate::Allocate().
    /// This is separate so that tests can provide a different |isolate|.
    pub unsafe fn initialize(v8_isolate: Ptr<Self>, params: Ptr<CreateParams>) {
        let i_isolate = v8_isolate.cast::<Isolate>();
        {
            rt::scoped!(
                shared_ptr<v8_array_buffer::ArrayBufferAllocator>,
                allocator = shared_ptr::new_copy(params.array_buffer_allocator_shared)
            );
            if allocator.to_bool() {
                check!(
                    params.array_buffer_allocator.is_null() || params.array_buffer_allocator == allocator.get(),
                    c"params.array_buffer_allocator == nullptr || params.array_buffer_allocator == allocator.get()"
                );
                i_isolate.set_array_buffer_allocator(allocator.get());
                i_isolate.set_array_buffer_allocator_shared(shared_ptr::new_move(allocator.p()));
            } else {
                check_not_null!(params.array_buffer_allocator, c"(params.array_buffer_allocator) != nullptr");
                i_isolate.set_array_buffer_allocator(params.array_buffer_allocator);
            }
        }
        if !params.snapshot_blob.is_null() {
            i_isolate.set_snapshot_blob(params.snapshot_blob);
        } else {
            i_isolate.set_snapshot_blob(Snapshot::default_snapshot_blob());
        }
        if params.fatal_error_callback.is_some() {
            v8_isolate.set_fatal_error_handler(params.fatal_error_callback);
        }
        if params.oom_error_callback.is_some() {
            v8_isolate.set_oom_error_handler(params.oom_error_callback);
        }
        if params.counter_lookup_callback.is_some() {
            v8_isolate.set_counter_function(params.counter_lookup_callback);
        }
        if params.create_histogram_callback.is_some() {
            v8_isolate.set_create_histogram_function(params.create_histogram_callback);
        }
        if params.add_histogram_sample_callback.is_some() {
            v8_isolate.set_add_histogram_sample_function(params.add_histogram_sample_callback);
        }
        i_isolate.set_api_external_references(params.external_references);
        i_isolate.set_allow_atomics_wait(params.allow_atomics_wait);
        let mut cpp_heap = params.cpp_heap;
        if cpp_heap.is_null() {
            cpp_heap = Ptr::to(
                &mut rt::scoped(CppHeap::create(
                    V8::get_current_platform(),
                    Ptr::to(
                        &mut rt::scoped(CppHeapCreateParams::new(Ptr::to(
                            &mut rt::scoped(VectorCustomSpaceBase::new()).0,
                        )))
                        .0,
                    ),
                ))
                .0,
            )
            .release();
        }
        i_isolate.heap_mut().configure_heap(params.constraints.p(), cpp_heap);
        if !params.constraints.stack_limit().is_null() {
            let limit = params.constraints.stack_limit().raw() as usize;
            i_isolate.stack_guard().set_stack_limit(limit);
            i_isolate.set_stack_size(Stack::get_stack_start().to_usize().wrapping_sub(limit));
        }
        // TODO(v8:2487): Once we got rid of Isolate::Current(), we can remove this.
        let _isolate_scope = rt::scoped(IsolateScope::new(v8_isolate));
        if i_isolate.snapshot_blob().is_null() {
            fatal!(c"V8 snapshot blob was not set during initialization. This can mean that the snapshot blob file is corrupted or missing.");
        }
        if !Snapshot::initialize(i_isolate) {
            // If snapshot data was provided and we failed to deserialize it must
            // have been corrupted.
            fatal!(c"Failed to deserialize the V8 snapshot blob. This can mean that the snapshot blob file is corrupted or missing.");
        }
        // Set up code event handlers. Needs to be after i::Snapshot::Initialize
        // because that is where we add the isolate to WasmEngine.
        let code_event_handler = params.code_event_handler;
        if code_event_handler.is_some() {
            v8_isolate.set_jit_code_event_handler(JitCodeEventOptions::JitCodeEventEnumExisting, code_event_handler);
        }
        if !rt::scoped(V8::get_current_platform().get_foreground_task_runner(v8_isolate))
            .0
            .dyn_non_nestable_tasks_enabled()
        {
            fatal!(c"The current platform's foreground task runner does not have non-nestable tasks enabled. The embedder must provide one.");
        }
    }

    /// Creates a new isolate.  Does not change the currently entered
    /// isolate.
    ///
    /// When an isolate is no longer used its resources should be freed
    /// by calling Dispose().  Using the delete operator is not allowed.
    ///
    /// V8::Initialize() must have run prior to this.
    pub unsafe fn make(params: Ptr<CreateParams>) -> Ptr<Self> {
        rt::object!(t = v8_isolate::IsolateGroup::get_default());
        Self::make_isolate_group(t, params)
    }

    pub unsafe fn make_isolate_group(group: Ptr<v8_isolate::IsolateGroup>, params: Ptr<CreateParams>) -> Ptr<Self> {
        let v8_isolate = Self::allocate_with_group(group);
        Self::initialize(v8_isolate, params);
        v8_isolate
    }

    /// Deinitializes and frees the isolate. The isolate must not be entered by any
    /// thread to be disposable.
    pub unsafe fn dispose(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        if !Utils::api_check(
            !i_isolate.is_in_use(),
            c"v8::Isolate::Dispose()".p(),
            c"Disposing the isolate that is entered by a thread".p(),
        ) {
            return;
        }
        Isolate::delete(i_isolate);
    }

    /// Deinitializes the isolate, but does not free the address. The isolate must
    /// not be entered by any thread to be deinitializable. Embedders must call
    /// Isolate::free() to free the isolate afterwards.
    pub unsafe fn deinitialize(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        if !Utils::api_check(
            !i_isolate.is_in_use(),
            c"v8::Isolate::Deinitialize()".p(),
            c"Deinitializing the isolate that is entered by a thread".p(),
        ) {
            return;
        }
        Isolate::deinitialize(i_isolate);
    }

    /// Frees the memory allocated for the isolate. Can only be called after the
    /// Isolate has already been deinitialized with Isolate::deinitialize(). After
    /// the isolate is freed, the next call to Isolate::New() or
    /// Isolate::Allocate() might return the same address that just get freed.
    pub unsafe fn free(isolate: Ptr<Self>) {
        let i_isolate = isolate.cast::<Isolate>();
        Isolate::free(i_isolate);
    }

    /// Dumps activated low-level V8 internal stats. This can be used instead
    /// of performing a full isolate disposal.
    pub unsafe fn dump_and_reset_stats(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.dump_and_reset_stats();
    }

    /// Discards all V8 thread-specific data for the Isolate. Should be used
    /// if a thread is terminating and it has used an Isolate that will outlive
    /// the thread -- all thread-specific data for an Isolate is discarded when
    /// an Isolate is disposed so this call is pointless if an Isolate is about
    /// to be Disposed.
    pub unsafe fn discard_thread_specific_metadata(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.discard_per_thread_data_for_this_thread();
    }

    // Methods below this point require holding a lock (using Locker) in
    // a multi-threaded environment.

    /// Sets this isolate as the entered one for the current thread.
    /// Saves the previously entered one (if any), so that it can be
    /// restored when exiting.  Re-entering an isolate is allowed.
    pub unsafe fn enter(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.enter();
    }

    /// Exits this isolate by restoring the previously entered one in the
    /// current thread.  The isolate may still stay the same, if it was
    /// entered more than once.
    ///
    /// Requires: this == Isolate::get_current().
    pub unsafe fn exit(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.exit();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_abort_on_uncaught_exception_callback(&self, callback: Option<unsafe fn(*mut Self) -> bool>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_abort_on_uncaught_exception_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This specifies the callback called by the upcoming dynamic
    /// import() language feature to load modules.
    pub unsafe fn set_host_import_module_dynamically_callback(
        &self,
        callback: Option<unsafe fn(usize, usize, usize, usize, usize) -> MaybeLocal<Promise>>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_host_import_module_dynamically_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This specifies the callback called by the upcoming dynamic
    /// import() and import.source() language feature to load modules.
    ///
    /// This API is experimental and is expected to be changed or removed in the
    /// future. The callback is currently only called when for source-phase
    /// imports. Evaluation-phase imports use the existing
    /// host_import_module_dynamically_callback callback.
    pub unsafe fn set_host_import_module_with_phase_dynamically_callback(
        &self,
        callback: Option<unsafe fn(usize, usize, usize, usize, i32, usize) -> MaybeLocal<Promise>>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_host_import_module_with_phase_dynamically_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This specifies the callback called by the upcoming import.meta
    /// language feature to retrieve host-defined meta data for a module.
    pub unsafe fn set_host_initialize_import_meta_object_callback(
        &self,
        callback: Option<unsafe fn(usize, usize, usize)>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_host_initialize_import_meta_object_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This specifies the callback called by the upcoming ShadowRealm
    /// construction language feature to retrieve host created globals.
    pub unsafe fn set_host_create_shadow_realm_context_callback(
        &self,
        callback: Option<unsafe fn(usize) -> MaybeLocal<Context>>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_host_create_shadow_realm_context_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This specifies the callback called when the stack property of Error
    /// is accessed.
    pub unsafe fn set_prepare_stack_trace_callback(
        &self,
        callback: Option<unsafe fn(usize, usize, usize) -> MaybeLocal<Value>>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_prepare_stack_trace_callback(callback);
    }

    /// Get the stackTraceLimit property of Error.
    pub unsafe fn get_stack_trace_limit(&self) -> i32 {
        let i_isolate = self.p().cast::<Isolate>();
        let mut stack_trace_limit: i32 = 0;
        if !i_isolate.get_stack_trace_limit(i_isolate, stack_trace_limit.p()) {
            return V8_FLAGS.stack_trace_limit.to_value();
        }
        stack_trace_limit
    }
}

impl DisallowJavascriptExecutionScope {
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>, on_failure: OnFailure) {
        self.m().v8_isolate = v8_isolate;
        self.m().on_failure = on_failure;
        let i_isolate = v8_isolate.cast::<Isolate>();
        match self.on_failure {
            OnFailure::CRASH_ON_FAILURE => {
                DisallowJavascriptExecution::open(i_isolate, self.was_execution_allowed.p());
            }
            OnFailure::THROW_ON_FAILURE => {
                ThrowOnJavascriptExecution::open(i_isolate, self.was_execution_allowed.p());
            }
            OnFailure::DUMP_ON_FAILURE => {
                DumpOnJavascriptExecution::open(i_isolate, self.was_execution_allowed.p());
            }
        }
    }

    pub unsafe fn destroy(&self) {
        let i_isolate = self.v8_isolate.cast::<Isolate>();
        match self.on_failure {
            OnFailure::CRASH_ON_FAILURE => {
                DisallowJavascriptExecution::close(i_isolate, self.was_execution_allowed);
            }
            OnFailure::THROW_ON_FAILURE => {
                ThrowOnJavascriptExecution::close(i_isolate, self.was_execution_allowed);
            }
            OnFailure::DUMP_ON_FAILURE => {
                DumpOnJavascriptExecution::close(i_isolate, self.was_execution_allowed);
            }
        }
    }
}

impl AllowJavascriptExecutionScope {
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>) {
        self.m().v8_isolate = v8_isolate;
        let i_isolate = v8_isolate.cast::<Isolate>();
        AllowJavascriptExecution::open(i_isolate, self.was_execution_allowed_assert.p());
        NoThrowOnJavascriptExecution::open(i_isolate, self.was_execution_allowed_throws.p());
        NoDumpOnJavascriptExecution::open(i_isolate, self.was_execution_allowed_dump.p());
    }

    pub unsafe fn destroy(&self) {
        let i_isolate = self.v8_isolate.cast::<Isolate>();
        AllowJavascriptExecution::close(i_isolate, self.was_execution_allowed_assert);
        NoThrowOnJavascriptExecution::close(i_isolate, self.was_execution_allowed_throws);
        NoDumpOnJavascriptExecution::close(i_isolate, self.was_execution_allowed_dump);
    }
}

impl SuppressMicrotaskExecutionScope {
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>, microtask_queue: Ptr<MicrotaskQueue>) {
        self.m().i_isolate = v8_isolate.cast();
        self.m().microtask_queue =
            if !microtask_queue.is_null() { microtask_queue.cast() } else { self.i_isolate.default_microtask_queue() };
        self.i_isolate.thread_local_top_mut().increment_call_depth_suppress_microtask_execution_scope(self.p());
        self.microtask_queue.increment_microtasks_suppressions();
    }

    pub unsafe fn destroy(&self) {
        self.microtask_queue.decrement_microtasks_suppressions();
        self.i_isolate.thread_local_top_mut().decrement_call_depth_suppress_microtask_execution_scope(self.p());
    }
}

impl v8_isolate::Isolate {
    pub unsafe fn get_data_from_snapshot_once(&self, index: usize) -> Ptr<usize> {
        let i_isolate = self.p().cast::<Isolate>();
        let list = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(i_isolate.heap_mut().serialized_objects());
        get_serialized_data_from_fixed_array(i_isolate, list, index)
    }

    /// Returns the value set by `set_continuation_preserved_embedder_data_v2()` or
    /// restored during microtask execution for the currently running continuation,
    /// if any. Returns undefiend if no continuation preserved embedder data was
    /// set.
    pub unsafe fn get_continuation_preserved_embedder_data_v2(&self) -> Local<Data> {
        self.get_continuation_preserved_embedder_data()
    }

    /// Sets a value that will be stored on continuations and restored while the
    /// continuation runs. If `data` is empty, the continuation preserved embedder
    /// data is set to undefined.
    pub unsafe fn set_continuation_preserved_embedder_data_v2(&self, data: Local<Data>) {
        self.set_continuation_preserved_embedder_data(data);
    }

    /// Returns the value set by `set_continuation_preserved_embedder_data()` or
    /// restored during microtask execution for the currently running continuation,
    /// if any. Returns undefiend if no continuation preserved embedder data was
    /// set.
    pub unsafe fn get_continuation_preserved_embedder_data(&self) -> Local<Data> {
        let i_isolate = self.p().cast::<Isolate>();
        to_api_handle(direct_handle_tagged(
            i_isolate.isolate_data_mut().continuation_preserved_embedder_data(),
            i_isolate,
        ))
    }

    /// Sets a value that will be stored on continuations and restored while the
    /// continuation runs. If `data` is empty, the continuation preserved embedder
    /// data is set to undefined.
    pub unsafe fn set_continuation_preserved_embedder_data(&self, mut data: Local<Data>) {
        let i_isolate = self.p().cast::<Isolate>();
        if data.base.is_empty() {
            data = Local::<Data>::from_local_primitive(undefined(self.p()));
        }
        i_isolate
            .isolate_data_mut()
            .set_continuation_preserved_embedder_data(Utils::open_direct_handle_data(data.deref()).deref_object());
    }

    /// Get statistics about the heap memory usage.
    pub unsafe fn get_heap_statistics(&self, heap_statistics: Ptr<HeapStatistics>) {
        let i_isolate = self.p().cast::<Isolate>();
        let heap = i_isolate.heap_mut();
        // Embedder may call get_heap_statistics() from any thread. Make sure to set the
        // TLS variable to *this.
        let _set_current_isolate = rt::scoped(SetCurrentIsolateScope::new(i_isolate));
        heap.free_main_thread_linear_allocation_areas();
        // The order of acquiring memory statistics is important here. We query in
        // this order because of concurrent allocation: 1) used memory 2) committed
        // physical memory 3) committed memory. Therefore the condition used <=
        // committed physical <= committed should hold.
        heap_statistics.m().used_global_handles_size = heap.used_global_handles_size();
        heap_statistics.m().total_global_handles_size = heap.total_global_handles_size();
        rt::dcheck!(heap_statistics.used_global_handles_size <= heap_statistics.total_global_handles_size);
        heap_statistics.m().used_heap_size = heap.size_of_objects();
        heap_statistics.m().total_physical_size = heap.committed_physical_memory();
        heap_statistics.m().total_heap_size = heap.committed_memory();
        heap_statistics.m().total_available_size = heap.available();
        // TODO(dinfuehr): Right now used <= committed physical does not hold. Fix
        // this and add DCHECK.
        rt::dcheck!(heap_statistics.used_heap_size <= heap_statistics.total_heap_size);
        heap_statistics.m().total_heap_size_executable = heap.committed_memory_executable();
        heap_statistics.m().heap_size_limit = heap.max_reserved();
        // TODO(7424): There is no public API for the {WasmEngine} yet. Once such an
        // API becomes available we should report the malloced memory separately. For
        // now we just add the values, thereby over-approximating the peak slightly.
        heap_statistics.m().malloced_memory = i_isolate
            .allocator()
            .get_current_memory_usage()
            .wrapping_add(i_isolate.string_table().get_current_memory_usage());
        // On 32-bit systems backing_store_bytes() might overflow size_t temporarily
        // due to concurrent array buffer sweeping.
        heap_statistics.m().external_memory = saturated_cast::<
            usize,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED_2 },
            SaturateFastOp<usize, usize>,
            DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
        >(i_isolate.heap_mut().backing_store_bytes());
        heap_statistics.m().peak_malloced_memory = i_isolate.allocator().get_max_memory_usage();
        heap_statistics.m().number_of_native_contexts = heap.number_of_native_contexts();
        heap_statistics.m().number_of_detached_contexts = heap.number_of_detached_contexts();
        heap_statistics.m().total_allocated_bytes = heap.get_total_allocated_bytes();
        heap_statistics.m().does_zap_garbage = should_zap_garbage();
        let v = get_wasm_engine().allocator().get_current_memory_usage();
        heap_statistics.m().malloced_memory = heap_statistics.malloced_memory.wrapping_add(v);
        let v_2 = get_wasm_engine().allocator().get_max_memory_usage();
        heap_statistics.m().peak_malloced_memory = heap_statistics.peak_malloced_memory.wrapping_add(v_2);
    }

    /// Returns the number of spaces in the heap.
    pub unsafe fn number_of_heap_spaces(&self) -> usize {
        (AllocationSpace::LAST_SPACE as i32 - AllocationSpace::FIRST_SPACE as i32 + 1) as usize
    }

    /// Get the memory usage of a space in the heap.
    ///
    /// \param space_statistics The HeapSpaceStatistics object to fill in
    ///  statistics.
    /// \param index The index of the space to get statistics from, which ranges
    ///  from 0 to number_of_heap_spaces() - 1.
    /// \returns true on success.
    pub unsafe fn get_heap_space_statistics(&self, space_statistics: Ptr<HeapSpaceStatistics>, index: usize) -> bool {
        if space_statistics.is_null() {
            return false;
        }
        // Embedder may call get_heap_space_statistics() from any thread. Make sure to
        // set the TLS variable to *this.
        let i_isolate = self.p().cast::<Isolate>();
        let _set_current_isolate = rt::scoped(SetCurrentIsolateScope::new(i_isolate));
        let maybe_space = Heap::try_get_allocation_space_from_index(index);
        if !maybe_space.to_bool() {
            return false;
        }
        let allocation_space = *maybe_space.value();
        let heap = i_isolate.heap_mut();
        heap.free_main_thread_linear_allocation_areas();
        space_statistics.m().space_name = to_string(allocation_space);
        if matches!(allocation_space, AllocationSpace::RO_SPACE) {
            // Read-only space is shard across all isolates. Its statistics can be
            // retrieved using `V8::get_shared_memory_statistics()`.
            space_statistics.m().space_size = 0;
            space_statistics.m().space_used_size = 0;
            space_statistics.m().space_available_size = 0;
            space_statistics.m().physical_space_size = 0;
        } else {
            let space = heap.space_allocation_space(allocation_space);
            space_statistics.m().space_size = if !space.is_null() { space.dyn_committed_memory() } else { 0 };
            space_statistics.m().space_used_size = if !space.is_null() { space.dyn_size_of_objects() } else { 0 };
            space_statistics.m().space_available_size = if !space.is_null() { space.available() } else { 0 };
            space_statistics.m().physical_space_size =
                if !space.is_null() { space.committed_physical_memory() } else { 0 };
        }
        true
    }

    /// Returns the number of types of objects tracked in the heap at GC.
    pub unsafe fn number_of_tracked_heap_object_types(&self) -> usize {
        let i_isolate = self.p().cast::<Isolate>();
        let heap = i_isolate.heap_mut();
        heap.number_of_tracked_heap_object_types()
    }

    /// Get statistics about objects in the heap.
    ///
    /// \param object_statistics The HeapObjectStatistics object to fill in
    ///  statistics of objects of given type, which were live in the previous GC.
    /// \param type_index The index of the type of object to fill details about,
    ///  which ranges from 0 to number_of_tracked_heap_object_types() - 1.
    /// \returns true on success.
    pub unsafe fn get_heap_object_statistics_at_last_gc(
        &self,
        object_statistics: Ptr<HeapObjectStatistics>,
        type_index: usize,
    ) -> bool {
        if object_statistics.is_null() {
            return false;
        }
        if !TracingFlags::is_gc_stats_enabled() {
            return false;
        }
        let i_isolate = self.p().cast::<Isolate>();
        // Embedder may call get_heap_object_statistics_at_last_gc() from any thread. Make
        // sure to set the TLS variable to *this.
        let _set_current_isolate = rt::scoped(SetCurrentIsolateScope::new(i_isolate));
        let heap = i_isolate.heap_mut();
        if type_index >= heap.number_of_tracked_heap_object_types() {
            return false;
        }
        let mut object_type = Ptr::<i8>::null();
        let mut object_sub_type = Ptr::<i8>::null();
        let object_count = heap.object_count_at_last_gc(type_index);
        let object_size = heap.object_size_at_last_gc(type_index);
        if !heap.get_object_type_name(type_index, object_type.p(), object_sub_type.p()) {
            // There should be no objects counted when the type is unknown.
            rt::dcheck!(object_count == 0);
            rt::dcheck!(object_size == 0);
            return false;
        }
        object_statistics.m().object_type = object_type;
        object_statistics.m().object_sub_type = object_sub_type;
        object_statistics.m().object_count = object_count;
        object_statistics.m().object_size = object_size;
        true
    }

    /// Get statistics about code and its metadata in the heap.
    ///
    /// \param object_statistics The HeapCodeStatistics object to fill in
    ///  statistics of code, bytecode and their metadata.
    /// \returns true on success.
    pub unsafe fn get_heap_code_and_metadata_statistics(&self, code_statistics: Ptr<HeapCodeStatistics>) -> bool {
        if code_statistics.is_null() {
            return false;
        }
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().collect_code_statistics();
        code_statistics.m().code_and_metadata_size = i_isolate.code_and_metadata_size() as usize;
        code_statistics.m().bytecode_and_metadata_size = i_isolate.bytecode_and_metadata_size() as usize;
        code_statistics.m().external_script_source_size = i_isolate.external_script_source_size() as usize;
        code_statistics.m().cpu_profiler_metadata_size = CpuProfiler::get_all_profilers_memory_size(i_isolate);
        true
    }

    /// This API is experimental and may change significantly.
    ///
    /// Enqueues a memory measurement request and invokes the delegate with the
    /// results.
    ///
    /// \param delegate the delegate that defines which contexts to measure and
    ///  reports the results.
    ///
    /// \param execution promptness executing the memory measurement.
    ///  The Eager value is expected to be used only in tests.
    pub unsafe fn measure_memory(
        &self,
        mut delegate: unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>,
        execution: MeasureMemoryExecution,
    ) -> bool {
        let _delegate = rt::guard(delegate.p());
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().measure_memory(unique_ptr::new_move(delegate.p()), execution)
    }
}

impl MeasureMemoryDelegate {
    /// Returns a default delegate that resolves the given promise when
    /// the memory measurement completes.
    ///
    /// \param isolate the current isolate
    /// \param context the current context
    /// \param promise_resolver the promise resolver that is given the
    ///  result of the memory measurement.
    /// \param mode the detail level of the result.
    pub unsafe fn default(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        context: Local<Context>,
        promise_resolver: Local<PromiseResolver>,
        mode: MeasureMemoryMode,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        i_isolate.heap_mut().create_default_measure_memory_delegate(context, promise_resolver, mode)
    }
}

impl v8_isolate::Isolate {
    /// Get a call stack sample from the isolate.
    /// \param state Execution state.
    /// \param frames Caller allocated buffer to store stack frames.
    /// \param frames_limit Maximum number of frames to capture. The buffer must
    ///                    be large enough to hold the number of frames.
    /// \param sample_info The sample info is filled up by the function
    ///                   provides number of actual captured stack frames and
    ///                   the current VM state.
    /// \note get_stack_sample should only be called when the JS thread is paused or
    ///      interrupted. Otherwise the behavior is undefined.
    pub unsafe fn get_stack_sample(
        &self,
        state: Ptr<RegisterState>,
        frames: Ptr<Ptr<rt::c_void>>,
        frames_limit: usize,
        sample_info: Ptr<SampleInfo>,
    ) {
        rt::object!(regs = RegisterState::construct_copy(state));
        let i_isolate = self.p().cast::<Isolate>();
        if TickSample::get_stack_sample(
            i_isolate,
            regs,
            RecordCEntryFrame::SkipCEntryFrame,
            frames,
            frames_limit,
            sample_info,
            Ptr::null(),
            true,
        ) {
            return;
        }
        sample_info.m().frames_count = 0;
        sample_info.m().vm_state = StateTag::OTHER;
        sample_info.m().external_callback_entry = Ptr::null();
    }

    /// Adjusts the amount of registered external memory.
    ///
    /// \param change_in_bytes the change in externally allocated memory that is
    ///  kept alive by JavaScript objects.
    /// \returns the adjusted value.
    pub unsafe fn adjust_amount_of_external_allocated_memory(&self, change_in_bytes: isize) -> isize {
        self.adjust_amount_of_external_allocated_memory_impl(change_in_bytes)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback to invoke for logging event.
    pub unsafe fn set_event_logger(&self, that: Option<unsafe fn(*const i8, i32)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_event_logger(that);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Adds a callback to notify the host application right before a script
    /// is about to run. If a script re-enters the runtime during executing, the
    /// BeforeCallEnteredCallback is invoked for each re-entrance.
    /// Executing scripts inside the callback will re-trigger the callback.
    pub unsafe fn add_before_call_entered_callback(&self, callback: Option<unsafe fn(*mut Self)>) {
        if callback.is_none() {
            return;
        }
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.add_before_call_entered_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Removes callback that was installed by add_before_call_entered_callback.
    pub unsafe fn remove_before_call_entered_callback(&self, callback: Option<unsafe fn(*mut Self)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.remove_before_call_entered_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Adds a callback to notify the host application when a script finished
    /// running.  If a script re-enters the runtime during executing, the
    /// CallCompletedCallback is only invoked when the outer-most script
    /// execution ends.  Executing scripts inside the callback do not trigger
    /// further callbacks.
    pub unsafe fn add_call_completed_callback(&self, callback: Option<unsafe fn(*mut Self)>) {
        if callback.is_none() {
            return;
        }
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.add_call_completed_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Removes callback that was installed by add_call_completed_callback.
    pub unsafe fn remove_call_completed_callback(&self, callback: Option<unsafe fn(*mut Self)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.remove_call_completed_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the PromiseHook callback for various promise lifecycle
    /// events.
    pub unsafe fn set_promise_hook(&self, hook: Option<unsafe fn(i32, usize, usize)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_promise_hook(hook);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set callback to notify about promise reject with no handler, or
    /// revocation of such a previous notification once the handler is added.
    pub unsafe fn set_promise_reject_callback(&self, callback: Option<unsafe fn(PromiseRejectMessage)>) {
        if callback.is_none() {
            return;
        }
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_promise_reject_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This is a part of experimental Api and might be changed without further
    /// notice.
    /// Do not use it.
    ///
    /// Set callback to notify about a new exception being thrown.
    pub unsafe fn set_exception_propagation_callback(&self, callback: Option<unsafe fn(ExceptionPropagationMessage)>) {
        if callback.is_none() {
            return;
        }
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_exception_propagation_callback(callback);
    }

    /// Runs the default MicrotaskQueue until it gets empty and perform other
    /// microtask checkpoint steps, such as calling clear_kept_objects. Asserts that
    /// the MicrotasksPolicy is not Scoped. Any exceptions thrown by microtask
    /// callbacks are swallowed.
    pub unsafe fn perform_microtask_checkpoint(&self) {
        rt::dcheck!(!matches!(self.get_microtasks_policy(), MicrotasksPolicy::Scoped));
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.default_microtask_queue().perform_checkpoint(self.p());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Enqueues the callback to the default MicrotaskQueue
    pub unsafe fn enqueue_microtask(&self, v8_function: Local<Function>) {
        let i_isolate = self.p().cast::<Isolate>();
        let function = Utils::open_direct_handle_function(v8_function.deref());
        let mut handler_context = <DirectHandle<NativeContext>>::new();
        if !JSReceiver::get_context_for_microtask(function).to_handle_direct_handle(handler_context.p()) {
            handler_context = <DirectHandle<NativeContext>>::from_handle(i_isolate.native_context());
        }
        let microtask_queue = handler_context.microtask_queue().cast::<MicrotaskQueue>();
        if !microtask_queue.is_null() {
            microtask_queue.cast::<microtask_queue::MicrotaskQueue>().enqueue_microtask_isolate(self.p(), v8_function);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Enqueues the callback to the default MicrotaskQueue.
    pub unsafe fn enqueue_microtask_fn(&self, callback: Option<unsafe fn(*mut rt::c_void)>, data: Ptr<rt::c_void>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.default_microtask_queue().enqueue_microtask_isolate_fn(self.p(), callback, data);
    }

    /// Controls how Microtasks are invoked. See MicrotasksPolicy for details.
    pub unsafe fn set_microtasks_policy(&self, policy: MicrotasksPolicy) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.default_microtask_queue().set_microtasks_policy(policy);
    }

    /// Returns the policy controlling how Microtasks are invoked.
    pub unsafe fn get_microtasks_policy(&self) -> MicrotasksPolicy {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.default_microtask_queue().microtasks_policy()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Adds a callback to notify the host application after
    /// microtasks were run on the default MicrotaskQueue. The callback is
    /// triggered by explicit run_microtasks call or automatic microtasks execution
    /// (see SetMicrotaskPolicy).
    ///
    /// Callback will trigger even if microtasks were attempted to run,
    /// but the microtasks queue was empty and no single microtask was actually
    /// executed.
    ///
    /// Executing scripts inside the callback will not re-trigger microtasks and
    /// the callback.
    pub unsafe fn add_microtasks_completed_callback(
        &self,
        callback: Option<unsafe fn(*mut Self, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        rt::dcheck!(callback.is_some());
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.default_microtask_queue().add_microtasks_completed_callback(callback, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Removes callback that was installed by add_microtasks_completed_callback.
    pub unsafe fn remove_microtasks_completed_callback(
        &self,
        callback: Option<unsafe fn(*mut Self, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.default_microtask_queue().remove_microtasks_completed_callback(callback, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets a callback for counting the number of times a feature of V8 is used.
    pub unsafe fn set_use_counter_callback(&self, callback: Option<unsafe fn(*mut Self, u32)>) {
        self.p().cast::<Isolate>().set_use_counter_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Enables the host application to provide a mechanism for recording
    /// statistics counters.
    pub unsafe fn set_counter_function(&self, callback: Option<unsafe fn(*const i8) -> *mut i32>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.counters().reset_counter_function(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Enables the host application to provide a mechanism for recording
    /// histograms. The create_histogram function returns a
    /// histogram which will later be passed to the add_histogram_sample
    /// function.
    pub unsafe fn set_create_histogram_function(
        &self,
        callback: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.counters().reset_create_histogram_function(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_add_histogram_sample_function(&self, callback: Option<unsafe fn(*mut rt::c_void, i32)>) {
        self.p().cast::<Isolate>().counters().set_add_histogram_sample_function(callback);
    }

    /// Enables the host application to provide a mechanism for recording
    /// event based metrics. In order to use this interface
    ///  include/v8-metrics.h
    /// needs to be included and the recorder needs to be derived from the
    /// Recorder base class defined there.
    /// This method can only be called once per isolate and must happen during
    /// isolate initialization before background threads are spawned.
    pub unsafe fn set_metrics_recorder(&self, metrics_recorder: Ptr<shared_ptr<Recorder>>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.metrics_recorder().set_embedder_recorder(i_isolate, metrics_recorder);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Enables the host application to provide a mechanism for recording a
    /// predefined set of data as crash keys to be used in postmortem debugging in
    /// case of a crash.
    pub unsafe fn set_add_crash_key_callback(&self, p1: Option<unsafe fn(i32, *const string)>) {
        // Deprecated no-op.
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Enables the host application to provide a mechanism for allocating a new
    /// crash key and setting/updating values for them.
    pub unsafe fn set_crash_key_string_callbacks(
        &self,
        alloc_: Ptr<function_4<*const i8, i32, *mut rt::c_void>>,
        set: Ptr<function_5<*const __policy_storage, *mut rt::c_void, *mut string_view>>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_crash_key_string_callbacks(
            Ptr::to(&mut rt::scoped(function_4::new_copy(alloc_)).0),
            Ptr::to(&mut rt::scoped(function_5::new_copy(set)).0),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Optional notification that the system is running low on memory.
    /// V8 uses these notifications to attempt to free memory.
    pub unsafe fn low_memory_notification(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        rt::object!(
            idle_notification_scope =
                NestedTimedHistogramScope::construct(i_isolate.counters().gc_low_memory_notification(), Ptr::null())
        );
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC10926.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC10926.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.GCLowMemoryNotification".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.GCLowMemoryNotification".p(),
                h,
            );
        }
        i_isolate.heap_mut().collect_all_available_garbage(GarbageCollectionReason::LowMemoryNotification);
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC10926: rt::Global<isize> = rt::Global::new(0);

impl v8_isolate::Isolate {
    /// Optional notification that a context has been disposed. V8 uses these
    /// notifications to guide the GC heuristic and cancel FinalizationRegistry
    /// cleanup tasks. Returns the number of context disposals - including this one
    /// - since the last time V8 had a chance to clean up.
    ///
    /// The optional parameter |dependant_context| specifies whether the disposed
    /// context was depending on state from other contexts or not.
    pub unsafe fn context_disposed_notification(&self, dependant_context: bool) -> i32 {
        let i_isolate = self.p().cast::<Isolate>();
        if V8_FLAGS.trace_context_disposal.to_value() {
            i_isolate.print_with_timestamp(
                c"[context-disposal] Disposing %s context\n".p(),
                rt::va!(if dependant_context { c"nested".p() } else { c"top-level".p() }),
            );
        }
        if !dependant_context {
            if !i_isolate.context().base.is_null() {
                // We left the current context, we can abort all WebAssembly compilations
                // of that context.
                // A handle scope for the native context.
                let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
                get_wasm_engine().delete_compile_jobs_on_context(
                    <DirectHandle<contexts::Context>>::from_handle_native_context(i_isolate.native_context()),
                );
            }
        }
        i_isolate.abort_concurrent_optimization(BlockingBehavior::DontBlock);
        i_isolate.heap_mut().notify_context_disposed(dependant_context)
    }

    /// Optional notification that a context has been disposed. V8 uses these
    /// notifications to guide heuristics on e.g. GC or compilers.
    ///
    /// \param dependants A signal on whether this context possibly had any
    ///    dependants.
    pub unsafe fn context_disposed_notification_context_dependants(&self, dependants: ContextDependants) {
        self.context_disposed_notification(matches!(dependants, ContextDependants::SomeDependants));
    }

    /// Optional notification that the isolate switched to the foreground.
    /// V8 uses these notifications to guide heuristics.
    pub unsafe fn isolate_in_foreground_notification(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_priority(IsolatePriority::UserBlocking);
    }

    /// Optional notification that the isolate switched to the background.
    /// V8 uses these notifications to guide heuristics.
    pub unsafe fn isolate_in_background_notification(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_priority(IsolatePriority::BestEffort);
    }

    /// Optional notification that the isolate changed `priority`.
    /// V8 uses the priority value to guide heuristics.
    pub unsafe fn set_priority(&self, priority: IsolatePriority) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_priority(priority);
    }

    /// Optional notification that the system is running low on memory.
    /// V8 uses these notifications to guide heuristics.
    /// It is allowed to call this function from another thread while
    /// the isolate is executing long running JavaScript code.
    pub unsafe fn memory_pressure_notification(&self, level_: MemoryPressureLevel) {
        let i_isolate = self.p().cast::<Isolate>();
        let on_isolate_thread: bool = if i_isolate.was_locker_ever_used() {
            i_isolate.thread_manager().is_locked_by_current_thread()
        } else {
            ThreadId::current().eq(i_isolate.thread_id())
        };
        i_isolate.heap_mut().memory_pressure_notification(level_, on_isolate_thread);
    }

    /// Optional request from the embedder to tune v8 towards energy efficiency
    /// rather than speed if `battery_saver_mode_enabled` is true, because the
    /// embedder is in battery saver mode. If false, the correct tuning is left
    /// to v8 to decide.
    pub unsafe fn set_battery_saver_mode(&self, battery_saver_mode_enabled: bool) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_battery_saver_mode_enabled(battery_saver_mode_enabled);
    }

    /// Optional request from the embedder to tune v8 towards memory efficiency
    /// rather than speed if `memory_saver_mode_enabled` is true, because the
    /// embedder is in memory saver mode. If false, the correct tuning is left
    /// to v8 to decide.
    pub unsafe fn set_memory_saver_mode(&self, memory_saver_mode_enabled: bool) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_memory_saver_mode_enabled(memory_saver_mode_enabled);
    }

    /// Drop non-essential caches. Should only be called from testing code.
    /// The method can potentially block for a long time and does not necessarily
    /// trigger GC.
    pub unsafe fn clear_caches_for_testing(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.abort_concurrent_optimization(BlockingBehavior::Block);
        i_isolate.clear_serializer_data();
        i_isolate.compilation_cache().clear();
    }

    /// Optional notification to tell V8 whether the embedder is currently loading
    /// resources. If the embedder uses this notification, it should call
    /// set_is_loading(true) when loading starts and set_is_loading(false) when it
    /// ends.
    /// It's valid to call set_is_loading(true) again while loading, which will
    /// update the timestamp when V8 considers the load started. Calling
    /// set_is_loading(false) while not loading does nothing.
    /// V8 uses these notifications to guide heuristics.
    /// This is an unfinished experimental feature. Semantics and implementation
    /// may change frequently.
    pub unsafe fn set_is_loading(&self, is_loading: bool) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_is_loading(is_loading);
    }

    /// Optional notification to tell V8 whether the embedder is currently
    /// handling user input. If the embedder uses this notification, it should
    /// call set_is_input_handling(true) when input handling starts, and
    /// set_is_input_handling(false) when it ends.
    /// Calling set_is_input_handling(true) while handling input, or calling
    /// set_is_input_handling(false) while not handling input, both have no effect.
    /// V8 uses these notifications to guide heuristics.
    /// This is an unfinished experimental feature. Semantics and implementation
    /// may change frequently.
    pub unsafe fn set_is_input_handling(&self, is_input_handling: bool) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_is_input_handling(is_input_handling);
    }

    /// Optional notification to tell V8 whether the embedder is currently frozen.
    /// V8 uses these notifications to guide heuristics.
    /// This is an unfinished experimental feature. Semantics and implementation
    /// may change frequently.
    pub unsafe fn freeze(&self, is_frozen: bool) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.freeze(is_frozen);
    }

    /// Optional notification to tell V8 the current isolate is used for debugging
    /// and requires higher heap limit.
    pub unsafe fn increase_heap_limit_for_debugging(&self) {
        // No-op.
    }

    /// Restores the original heap limit after increase_heap_limit_for_debugging().
    pub unsafe fn restore_original_heap_limit(&self) {
        // No-op.
    }

    /// Returns true if the heap limit was increased for debugging and the
    /// original heap limit was not restored yet.
    pub unsafe fn is_heap_limit_increased_for_debugging(&self) -> bool { false }

    #[cfg(not(feature = "libv8.so"))]
    /// Allows the host application to provide the address of a function that is
    /// notified each time code is added, moved or removed.
    ///
    /// \param options options for the JIT code event handler.
    /// \param event_handler the JIT code event handler, which will be invoked
    ///    each time code is added, moved or removed.
    /// \note \p event_handler won't get notified of existent code.
    /// \note since code removal notifications are not currently issued, the
    ///    \p event_handler may get notifications of code that overlaps earlier
    ///    code notifications. This happens when code areas are reused, and the
    ///    earlier overlapping code areas should therefore be discarded.
    /// \note the events passed to \p event_handler and the strings they point to
    ///    are not guaranteed to live past each call. The \p event_handler must
    ///    copy strings and other parameters it needs to keep around.
    /// \note the set of events declared in JitCodeEvent::EventType is expected to
    ///    grow over time, and the JitCodeEvent structure is expected to accrue
    ///    new members. The \p event_handler function must ignore event codes
    ///    it does not recognize to maintain future compatibility.
    /// \note Use Isolate::CreateParams to get events for code executed during
    ///    Isolate setup.
    pub unsafe fn set_jit_code_event_handler(
        &self,
        options: JitCodeEventOptions,
        event_handler: Option<unsafe fn(*const JitCodeEvent)>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        // Ensure that logging is initialized for our isolate.
        i_isolate.initialize_logging_and_counters();
        i_isolate.v8_file_logger().set_code_event_handler(options as u32, event_handler);
    }

    /// Modifies the stack limit for this Isolate.
    ///
    /// \param stack_limit An address beyond which the Vm's stack may not grow.
    ///
    /// \note  If you are using threads then you should hold the V8::Locker lock
    ///    while setting the stack limit and you must set a non-default stack
    ///    limit separately for each thread.
    pub unsafe fn set_stack_limit(&self, stack_limit: usize) {
        let i_isolate = self.p().cast::<Isolate>();
        check_4!(stack_limit, c"stack_limit");
        i_isolate.stack_guard().set_stack_limit(stack_limit);
        i_isolate.set_stack_size(Stack::get_stack_start().to_usize().wrapping_sub(stack_limit));
    }

    /// Returns a memory range that can potentially contain jitted code. Code for
    /// V8's 'builtins' will not be in this range if embedded builtins is enabled.
    ///
    /// On Win64, embedders are advised to install function table callbacks for
    /// these ranges, as default SEH won't be able to unwind through jitted code.
    /// The first page of the code range is reserved for the embedder and is
    /// committed, writable, and executable, to be used to store unwind data, as
    /// documented in
    /// https://docs.microsoft.com/en-us/cpp/build/exception-handling-x64.
    ///
    /// Might be empty on other platforms.
    ///
    /// https://code.google.com/p/v8/issues/detail?id=3598
    pub unsafe fn get_code_range(&self, start: Ptr<Ptr<rt::c_void>>, length_in_bytes: Ptr<usize>) {
        let i_isolate = self.p().cast::<Isolate>();
        let code_region = i_isolate.heap_mut().code_region();
        *start.m() = Ptr::new(code_region.begin() as *mut rt::c_void);
        *length_in_bytes.m() = code_region.size();
    }

    /// As get_code_range, but for embedded builtins (these live in a distinct
    /// memory region from other V8 Code objects).
    pub unsafe fn get_embedded_code_range(&self, start: Ptr<Ptr<rt::c_void>>, length_in_bytes: Ptr<usize>) {
        // Note, we should return the embedded code rande from the .text section here.
        let d = EmbeddedData::from_blob();
        *start.m() = d.code().cast();
        *length_in_bytes.m() = d.code_size() as usize;
    }

    /// Returns the JSEntryStubs necessary for use with the Unwinder API.
    pub unsafe fn get_js_entry_stubs(&self) -> JSEntryStubs {
        let mut entry_stubs = JSEntryStubs::new();
        let i_isolate = self.p().cast::<Isolate>();
        let stubs = array::<pair<Builtin, Ptr<JSEntryStub>>, 3> {
            __elems: [
                pair::with_u1(builtin::JSEntry, entry_stubs.js_entry_stub.p()),
                pair::with_u1(builtin::JSConstructEntry, entry_stubs.js_construct_entry_stub.p()),
                pair::with_u1(builtin::JSRunMicrotasksEntry, entry_stubs.js_run_microtasks_entry_stub.p()),
            ],
        };
        for pair in rt::each(stubs.begin_mut().__i, stubs.end_mut().__i) {
            let js_entry = i_isolate.builtins().code(pair.first);
            pair.second.m().code.start = Ptr::new(js_entry.instruction_start() as *mut rt::c_void);
            pair.second.m().code.length_in_bytes = js_entry.instruction_size() as usize;
        }
        entry_stubs
    }

    /// Copies the code heap pages currently in use by V8 into |code_pages_out|.
    /// |code_pages_out| must have at least MIN_CODE_PAGES_BUFFER_SIZE capacity and
    /// must be empty.
    ///
    /// Signal-safe, does not allocate, does not access the V8 heap.
    /// No code on the stack can rely on pages that might be missing.
    ///
    /// Returns the number of pages available to be copied, which might be greater
    /// than |capacity|. In this case, only |capacity| pages will be copied into
    /// |code_pages_out|. The caller should provide a bigger buffer on the next
    /// call in order to get all available code pages, but this is not required.
    pub unsafe fn copy_code_pages(&self, capacity: usize, code_pages_out: Ptr<MemoryRange>) -> usize {
        let i_isolate = self.p().cast::<Isolate>();
        let code_pages = i_isolate.get_code_pages();
        rt::dcheck!(!code_pages.is_null());
        // Copy as many elements into the output vector as we can. If the
        // caller-provided buffer is not big enough, we fill it, and the caller can
        // provide a bigger one next time. We do it this way because allocation is not
        // allowed in signal handlers.
        let limit = capacity.min(code_pages.size());
        for i in 0..limit {
            *code_pages_out.add(i).m() = *code_pages.at_mut(i);
        }
        code_pages.size()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback to invoke in case of fatal errors.
    pub unsafe fn set_fatal_error_handler(&self, callback: Option<unsafe fn(*const i8, *const i8)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_exception_behavior(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback to invoke to check if code generation from
    /// strings should be allowed.
    pub unsafe fn set_modify_code_generation_from_strings_callback(
        &self,
        callback: Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_modify_code_gen_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback to invoke when a dynamic script (e.g. eval or Function) is
    /// compiled from the embedder without a calling user JavaScript script on the
    /// stack.
    pub unsafe fn set_dynamic_script_compiled_from_embedder_callback(&self, callback: Option<unsafe fn(usize, i32)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_dynamic_script_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback to invoke to check if wasm code generation should
    /// be allowed.
    pub unsafe fn set_allow_wasm_code_generation_callback(&self, callback: Option<unsafe fn(usize, usize) -> bool>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_allow_wasm_code_gen_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Embedder over{ride|load} injection points for wasm APIs. The expectation
    /// is that the embedder sets them at most once.
    pub unsafe fn set_wasm_module_callback(&self, callback: Option<unsafe fn(*mut Self, usize) -> bool>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_module_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_wasm_module_callback_2(
        &self,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_deprecated_wasm_module_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_wasm_instance_callback(&self, callback: Option<unsafe fn(*mut Self, usize) -> bool>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_instance_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_wasm_instance_callback_2(
        &self,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_deprecated_wasm_instance_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_wasm_streaming_callback(&self, callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_streaming_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_wasm_async_resolve_promise_callback(
        &self,
        callback: Option<unsafe fn(*mut Self, usize, usize, usize, i32)>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_async_resolve_promise_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_wasm_load_source_map_callback(
        &self,
        callback: Option<unsafe fn(*mut Self, *const i8) -> Local<v8_primitive::String>>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_load_source_map_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_wasm_custom_descriptors_enabled_callback(&self, callback: Option<unsafe fn(usize) -> bool>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_custom_descriptors_enabled_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_shared_array_buffer_constructor_enabled_callback(
        &self,
        callback: Option<unsafe fn(usize) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_sharedarraybuffer_constructor_enabled_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback that checks whether a Error.isError should return true for
    /// a JSApiWrapper object, i.e. whether it represents a native JS error. For
    /// example, in an HTML embedder, DOMExceptions are considered native errors.
    pub unsafe fn set_is_js_api_wrapper_native_error_callback(
        &self,
        callback: Option<unsafe fn(*mut Self, usize) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_is_js_api_wrapper_native_error_callback(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback invoked when an ArrayBuffer wrapping an embedder object
    /// is detached.
    pub unsafe fn set_array_buffer_detach_callback(&self, callback: Option<unsafe fn(*mut Self, usize)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_array_buffer_detach_callback(callback);
    }

    /// This function can be called by the embedder to signal V8 that the dynamic
    /// enabling of features has finished. V8 can now set up dynamically added
    /// features.
    pub unsafe fn install_conditional_features(&self, context: Local<Context>) {
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(self.p()));
        rt::object!(context_scope = ContextScope::construct(context));
        let i_isolate = self.p().cast::<Isolate>();
        if i_isolate.is_execution_terminating() {
            return;
        }
        i_isolate.install_conditional_features(Utils::open_direct_handle_context(context.deref()));
        if i_isolate.has_exception() {
            return;
        }
        WasmJs::install_conditional_features(i_isolate, Utils::open_direct_handle_context(context.deref()));
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Set the callback to invoke in case of OOM errors.
    pub unsafe fn set_oom_error_handler(&self, callback: Option<unsafe fn(*const i8, *const OOMDetails)>) {
        let data = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        self.set_oom_error_handler_with_data(
            Some(|location: *const i8, details: *const OOMDetails, data: *mut rt::c_void| {
                let location = Ptr::new(location);
                let details = Ptr::new(details);
                let data = Ptr::new(data);
                rt::known(rt::fn_from_address::<Option<unsafe fn(*const i8, *const OOMDetails)>>(data.raw() as usize))(
                    location.raw(),
                    details.raw(),
                );
            }),
            data,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// \copydoc set_oom_error_handler(OOMErrorCallback)
    ///
    /// \param data Additional data that should be passed to the callback.
    pub unsafe fn set_oom_error_handler_with_data(
        &self,
        callback: Option<unsafe fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_oom_behavior(callback);
        i_isolate.set_oom_callback_data(data);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Add a callback to invoke in case the heap size is close to the heap limit.
    /// If multiple callbacks are added, only the most recently added callback is
    /// invoked.
    pub unsafe fn add_near_heap_limit_callback(
        &self,
        callback: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().add_near_heap_limit_callback(callback, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Remove the given callback and restore the heap limit to the
    /// given limit. If the given limit is zero, then it is ignored.
    /// If the current heap size is greater than the given limit,
    /// then the heap limit is restored to the minimal limit that
    /// is possible for the current heap size.
    pub unsafe fn remove_near_heap_limit_callback(
        &self,
        callback: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
        heap_limit: usize,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().remove_near_heap_limit_callback(callback, heap_limit);
    }

    /// If the heap limit was changed by the near_heap_limit_callback, then the
    /// initial heap limit will be restored once the heap size falls below the
    /// given threshold percentage of the initial heap limit.
    /// The threshold percentage is a number in (0.0, 1.0) range.
    pub unsafe fn automatically_restore_initial_heap_limit(&self, threshold_percent: f64) {
        rt::dcheck!(threshold_percent > 0.0);
        rt::dcheck!(threshold_percent < 1.0);
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().automatically_restore_initial_heap_limit(threshold_percent);
    }

    /// Check if V8 is dead and therefore unusable.  This is the case after
    /// fatal errors such as out-of-memory situations.
    pub unsafe fn is_dead(&self) -> bool {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.is_dead()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Adds a message listener (errors only).
    ///
    /// The same message listener can be added more than once and in that
    /// case it will be called more than once for each message.
    ///
    /// If data is specified, it will be passed to the callback when it is called.
    /// Otherwise, the exception object will be passed to the callback instead.
    pub unsafe fn add_message_listener(&self, callback: Option<unsafe fn(usize, usize)>, data: Local<Value>) -> bool {
        self.add_message_listener_with_error_level(callback, Self::MESSAGE_ERROR as i32, data)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Adds a message listener.
    ///
    /// The same message listener can be added more than once and in that
    /// case it will be called more than once for each message.
    ///
    /// If data is specified, it will be passed to the callback when it is called.
    /// Otherwise, the exception object will be passed to the callback instead.
    ///
    /// A listener can listen for particular error levels by providing a mask.
    pub unsafe fn add_message_listener_with_error_level(
        &self,
        callback: Option<unsafe fn(usize, usize)>,
        message_levels: i32,
        data: Local<Value>,
    ) -> bool {
        let i_isolate = self.p().cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let mut list = <DirectHandle<ArrayList>>::from_handle(i_isolate.factory().message_listeners());
        let listener = <DirectHandle<FixedArray>>::from_handle(i_isolate.factory().new_fixed_array(
            3,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let callback_obj =
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi_union(from_c_data::<
                { MESSAGE_LISTENER_TAG },
                usize,
            >(i_isolate, callback));
        listener.set_value(0, callback_obj.deref_object(), DEFAULT_MODE);
        listener.set_value(
            1,
            if data.base.is_empty() {
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base)
            } else {
                Utils::open_direct_handle_data(data.deref().cast()).deref_object()
            },
            DEFAULT_MODE,
        );
        listener.set(2, Smi::from_int(message_levels));
        list = ArrayList::add_object(
            i_isolate,
            list,
            DirectHandle::from_direct_handle_fixed_array(listener),
            AllocationType::Young,
        );
        i_isolate.heap_mut().set_message_listeners_2(list.deref());
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Remove all message listeners from the specified callback function.
    pub unsafe fn remove_message_listeners(&self, callback: Option<unsafe fn(usize, usize)>) {
        let i_isolate = self.p().cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let listeners = i_isolate.heap_mut().message_listeners();
        let roots = ReadOnlyRoots::from_isolate(i_isolate);
        let mut i: i32 = 0;
        while i < listeners.length() {
            'next: {
                if is_undefined_object(listeners.get(i as u32)) {
                    // skip deleted ones
                    break 'next;
                }
                let listener = cast::<FixedArray, Object, _, Tagged<FixedArray>>(listeners.get(i as u32));
                let cur_callback = to_c_data::<{ MESSAGE_LISTENER_TAG }, usize>(i_isolate, listener.get(0));
                if rt::fn_address(cur_callback) == rt::fn_address(callback) {
                    listeners.set_value(
                        i as u32,
                        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
                        DEFAULT_MODE,
                    );
                }
            }
            i += 1;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Callback function for reporting failed access checks.
    pub unsafe fn set_failed_access_check_callback_function(&self, callback: Option<unsafe fn(usize, u32, usize)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_failed_access_check_callback(callback);
    }

    /// Tells V8 to capture current stack trace when uncaught exception occurs
    /// and report it to the message listeners. The option is off by default.
    pub unsafe fn set_capture_stack_trace_for_uncaught_exceptions(
        &self,
        capture: bool,
        frame_limit: i32,
        options: StackTraceOptions,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_capture_stack_trace_for_uncaught_exceptions(capture, frame_limit, options);
    }

    /// Check if this isolate is in use.
    /// True if at least one thread Enter'ed this isolate.
    pub unsafe fn is_in_use(&self) -> bool {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.is_in_use()
    }

    /// Set whether calling Atomics.wait (a function that may block) is allowed in
    /// this isolate. This can also be configured via
    /// CreateParams::allow_atomics_wait.
    pub unsafe fn set_allow_atomics_wait(&self, allow: bool) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_allow_atomics_wait(allow);
    }

    /// Notification that the embedder has changed the time zone, daylight savings
    /// time or other date / time configuration parameters. V8 keeps a cache of
    /// various values used for date / time computation. This notification will
    /// reset those cached values for the current context so that date / time
    /// configuration changes would be reflected.
    ///
    /// This API should not be called more than needed as it will negatively impact
    /// the performance of date operations.
    pub unsafe fn date_time_configuration_change_notification(&self, time_zone_detection: IsolateTimeZoneDetection) {
        let i_isolate = self.p().cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        i_isolate.date_cache().reset_date_cache(TimezoneCacheTimeZoneDetection::from_raw(time_zone_detection as i32));
        i_isolate.increase_date_cache_stamp_and_invalidate_protector();
        i_isolate.clear_cached_icu_object(ICUObjectCacheType::DefaultSimpleDateFormat);
        i_isolate.clear_cached_icu_object(ICUObjectCacheType::DefaultSimpleDateFormatForTime);
        i_isolate.clear_cached_icu_object(ICUObjectCacheType::DefaultSimpleDateFormatForDate);
    }

    /// Notification that the embedder has changed the locale. V8 keeps a cache of
    /// various values used for locale computation. This notification will reset
    /// those cached values for the current context so that locale configuration
    /// changes would be reflected.
    ///
    /// This API should not be called more than needed as it will negatively impact
    /// the performance of locale operations.
    pub unsafe fn locale_configuration_change_notification(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        i_isolate.reset_default_locale();
    }

    /// Returns the default locale in a string if Intl support is enabled.
    /// Otherwise returns an empty string.
    pub unsafe fn get_default_locale(&self, ret: Ptr<string>) {
        let i_isolate = self.p().cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        *ret.m() = string::new_copy(i_isolate.default_locale());
    }

    /// Returns a canonical and case-regularized form of locale if Intl support is
    /// enabled. If the locale is not syntactically well-formed, throws a
    /// range_error.
    ///
    /// If Intl support is not enabled, returns Nothing<std::string>().
    ///
    /// Corresponds to the combination of the abstract operations
    /// is_structurally_valid_language_tag and CanonicalizeUnicodeLocaleId. See:
    /// https://tc39.es/ecma402/#sec-isstructurallyvalidlanguagetag
    /// https://tc39.es/ecma402/#sec-canonicalizeunicodelocaleid
    pub unsafe fn validate_and_canonicalize_unicode_locale_id(&self, ret: Ptr<Maybe<string>>, tag: string_view) {
        let i_isolate = self.p().cast::<Isolate>();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct_runtime_call_counter_id(
                i_isolate,
                RuntimeCallCounterId::API_Isolate_ValidateAndCanonicalizeUnicodeLocaleId
            )
        );
        Intl::validate_and_canonicalize_unicode_locale_id(ret, i_isolate, tag);
    }

    /// Returns the hash seed for that isolate, for testing purposes.
    pub unsafe fn get_hash_seed(&self) -> usize {
        let i_isolate = self.p().cast::<Isolate>();
        HashSeed::from_isolate(i_isolate).seed()
    }
}

impl v8_object::Object {
    /// Support for TC39 "dynamic code brand checks" proposal.
    ///
    /// This API allows to query whether an object was constructed from a
    /// "code like" ObjectTemplate.
    ///
    /// See also: v8::ObjectTemplate::set_code_like
    pub unsafe fn is_code_like(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> bool {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        Utils::open_direct_handle_object(self.p()).is_code_like(i_isolate)
    }
}

impl MicrotaskQueue {
    /// Creates an empty MicrotaskQueue instance.
    pub unsafe fn make(v8_isolate: Ptr<v8_isolate::Isolate>, policy: MicrotasksPolicy) -> Ptr<Self> {
        let microtask_queue = microtask_queue::MicrotaskQueue::make(v8_isolate.cast());
        microtask_queue.set_microtasks_policy(policy);
        microtask_queue.cast()
    }
}

impl MicrotasksScope {
    pub unsafe fn construct(&self, v8_context: Local<Context>, type_: MicrotasksScopeType) {
        self.construct_with_v8_isolate(v8_isolate::Isolate::get_current(), v8_context.get_microtask_queue(), type_);
    }

    pub unsafe fn construct_with_v8_isolate(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        microtask_queue: Ptr<MicrotaskQueue>,
        type_: MicrotasksScopeType,
    ) {
        self.m().i_isolate = v8_isolate.cast();
        self.m().microtask_queue =
            if !microtask_queue.is_null() { microtask_queue.cast() } else { self.i_isolate.default_microtask_queue() };
        self.m().run = matches!(type_, MicrotasksScopeType::RunMicrotasks);
        if self.run {
            self.microtask_queue.increment_microtasks_scope_depth();
        }
    }

    pub unsafe fn destroy(&self) {
        if self.run {
            self.microtask_queue.decrement_microtasks_scope_depth();
            if matches!(self.microtask_queue.microtasks_policy(), MicrotasksPolicy::Scoped)
                && !self.i_isolate.has_exception()
            {
                self.microtask_queue.perform_checkpoint(self.i_isolate.cast());
                rt::dcheck!(!self.i_isolate.has_exception() || self.i_isolate.is_execution_terminating());
            }
        }
    }

    /// Runs microtasks if no RunMicrotasks scope is currently active.
    pub unsafe fn perform_checkpoint(v8_isolate: Ptr<v8_isolate::Isolate>) {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let microtask_queue = i_isolate.default_microtask_queue();
        microtask_queue.perform_checkpoint(v8_isolate);
    }

    /// Returns current depth of nested RunMicrotasks scopes.
    pub unsafe fn get_current_depth(v8_isolate: Ptr<v8_isolate::Isolate>) -> i32 {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let microtask_queue = i_isolate.default_microtask_queue();
        microtask_queue.get_microtasks_scope_depth()
    }

    /// Returns true while microtasks are being executed.
    pub unsafe fn is_running_microtasks(v8_isolate: Ptr<v8_isolate::Isolate>) -> bool {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let microtask_queue = i_isolate.default_microtask_queue();
        microtask_queue.is_running_microtasks()
    }
}

impl Utf8Value {
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>, obj: Local<Value>) {
        self.m().str_ = Ptr::null();
        self.m().length = 0;
        if obj.base.is_empty() {
            return;
        }
        let i_isolate = v8_isolate.cast::<Isolate>();
        let context = v8_isolate.get_current_context();
        let _api_scope = rt::scoped(EnterV8BasicScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        rt::object!(try_catch = TryCatch::construct(v8_isolate));
        let mut str_ = Local::<v8_primitive::String>::new();
        if !obj.to_string(context).to_local(str_.p()) {
            return;
        }
        self.m().length = str_.utf8_length(v8_isolate);
        self.m().str_ = new_array::<i8>(self.length.wrapping_add(1));
        let flags = WriteFlags::NULL_TERMINATE as i32 | WriteFlags::REPLACE_INVALID_UTF8 as i32;
        str_.write_utf8(v8_isolate, self.str_, self.length.wrapping_add(1), flags, Ptr::null());
    }

    pub unsafe fn destroy(&self) { delete_array(self.str_); }
}

impl StringValue {
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>, obj: Local<Value>) {
        self.m().str_ = Ptr::null();
        self.m().length = 0;
        if obj.base.is_empty() {
            return;
        }
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let context = v8_isolate.get_current_context();
        let _api_scope = rt::scoped(EnterV8BasicScope::new(i_isolate));
        rt::object!(try_catch = TryCatch::construct(v8_isolate));
        let mut str_ = Local::<v8_primitive::String>::new();
        if !obj.to_string(context).to_local(str_.p()) {
            return;
        }
        self.m().length = str_.length() as u32;
        let _cmp = cmp_lt_impl(self.length, v8_primitive::String::MAX_LENGTH);
        rt::check!(_cmp, v8_fatal, c"length_ < String::kMaxLength");
        self.m().str_ = new_array::<u16>(self.length.wrapping_add(1) as usize);
        str_.write(v8_isolate, 0, self.length, self.str_, WriteFlags::NULL_TERMINATE as i32);
    }

    pub unsafe fn destroy(&self) { delete_array(self.str_); }
}

impl ValueView {
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>, str_: Local<v8_primitive::String>) {
        self.m().flat_str = Local::<v8_primitive::String>::new();
        let i_isolate = v8_isolate.cast::<Isolate>();
        let i_str = Utils::open_direct_handle_string(str_.deref());
        // If the underlying string is flat, we can access its content directly.
        // Otherwise, we need to create a handle scope to flatten the string.
        if i_str.is_flat() {
            let no_gc = self.no_gc_debug_scope.p().cast::<DisallowGarbageCollectionInRelease>();
            no_gc.construct();
            rt::local!(FlatContent, mut flat_content = i_str.get_flat_content(no_gc.cast()));
            self.m().flat_str = str_;
            self.m().is_one_byte = flat_content.is_one_byte();
            self.m().length = flat_content.length();
            if self.is_one_byte {
                self.m().data8 = flat_content.to_one_byte_vector().data();
            } else {
                *self.data16_value().m() = flat_content.to_uc16_vector().data();
            }
        } else {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let i_flat_str = String::flatten_isolate_string_direct_handle(i_isolate, i_str, AllocationType::Young);
            self.m().flat_str = Utils::to_local_string(i_flat_str);
            let no_gc = self.no_gc_debug_scope.p().cast::<DisallowGarbageCollectionInRelease>();
            no_gc.construct();
            rt::local!(FlatContent, mut flat_content = i_flat_str.get_flat_content(no_gc.cast()));
            rt::dcheck!(flat_content.is_flat());
            self.m().is_one_byte = flat_content.is_one_byte();
            self.m().length = flat_content.length();
            if self.is_one_byte {
                self.m().data8 = flat_content.to_one_byte_vector().data();
            } else {
                *self.data16_value().m() = flat_content.to_uc16_vector().data();
            }
        }
    }

    pub unsafe fn destroy(&self) {
        let no_gc = self.no_gc_debug_scope.p().cast::<DisallowGarbageCollectionInRelease>();
        no_gc.destroy();
    }

    pub unsafe fn check_one_byte(&self, is_one_byte: bool) {
        if is_one_byte {
            Utils::api_check(
                self.is_one_byte,
                c"v8::String::ValueView::data8".p(),
                c"Called the one-byte accessor on a two-byte string view.".p(),
            );
        } else {
            Utils::api_check(
                !self.is_one_byte,
                c"v8::String::ValueView::data16".p(),
                c"Called the two-byte accessor on a one-byte string view.".p(),
            );
        }
    }
}

impl Exception {
    pub unsafe fn range_error(raw_message: Local<v8_primitive::String>, raw_options: Local<Value>) -> Local<Value> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let error = TaggedObject::new();
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let mut options = DirectHandle::<Object, Handle<Object>>::new();
            if !raw_options.base.is_empty() {
                options = Utils::open_direct_handle_data(raw_options.deref().cast());
            }
            let message = Utils::open_direct_handle_string(raw_message.deref());
            let constructor = <DirectHandle<JSFunction>>::from_handle(i_isolate.range_error_function());
            error.assign(
                i_isolate.factory().new_error_js_function_string(constructor, message, options).deref().base.base,
            );
        }
        Utils::to_local_object(direct_handle_tagged(error, i_isolate))
    }

    pub unsafe fn reference_error(raw_message: Local<v8_primitive::String>, raw_options: Local<Value>) -> Local<Value> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let error = TaggedObject::new();
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let mut options = DirectHandle::<Object, Handle<Object>>::new();
            if !raw_options.base.is_empty() {
                options = Utils::open_direct_handle_data(raw_options.deref().cast());
            }
            let message = Utils::open_direct_handle_string(raw_message.deref());
            let constructor = <DirectHandle<JSFunction>>::from_handle(i_isolate.reference_error_function());
            error.assign(
                i_isolate.factory().new_error_js_function_string(constructor, message, options).deref().base.base,
            );
        }
        Utils::to_local_object(direct_handle_tagged(error, i_isolate))
    }

    pub unsafe fn syntax_error(raw_message: Local<v8_primitive::String>, raw_options: Local<Value>) -> Local<Value> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let error = TaggedObject::new();
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let mut options = DirectHandle::<Object, Handle<Object>>::new();
            if !raw_options.base.is_empty() {
                options = Utils::open_direct_handle_data(raw_options.deref().cast());
            }
            let message = Utils::open_direct_handle_string(raw_message.deref());
            let constructor = <DirectHandle<JSFunction>>::from_handle(i_isolate.syntax_error_function());
            error.assign(
                i_isolate.factory().new_error_js_function_string(constructor, message, options).deref().base.base,
            );
        }
        Utils::to_local_object(direct_handle_tagged(error, i_isolate))
    }

    pub unsafe fn type_error(raw_message: Local<v8_primitive::String>, raw_options: Local<Value>) -> Local<Value> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let error = TaggedObject::new();
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let mut options = DirectHandle::<Object, Handle<Object>>::new();
            if !raw_options.base.is_empty() {
                options = Utils::open_direct_handle_data(raw_options.deref().cast());
            }
            let message = Utils::open_direct_handle_string(raw_message.deref());
            let constructor = <DirectHandle<JSFunction>>::from_handle(i_isolate.type_error_function());
            error.assign(
                i_isolate.factory().new_error_js_function_string(constructor, message, options).deref().base.base,
            );
        }
        Utils::to_local_object(direct_handle_tagged(error, i_isolate))
    }

    pub unsafe fn wasm_compile_error(
        raw_message: Local<v8_primitive::String>,
        raw_options: Local<Value>,
    ) -> Local<Value> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let error = TaggedObject::new();
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let mut options = DirectHandle::<Object, Handle<Object>>::new();
            if !raw_options.base.is_empty() {
                options = Utils::open_direct_handle_data(raw_options.deref().cast());
            }
            let message = Utils::open_direct_handle_string(raw_message.deref());
            let constructor = <DirectHandle<JSFunction>>::from_handle(i_isolate.wasm_compile_error_function());
            error.assign(
                i_isolate.factory().new_error_js_function_string(constructor, message, options).deref().base.base,
            );
        }
        Utils::to_local_object(direct_handle_tagged(error, i_isolate))
    }

    pub unsafe fn wasm_link_error(raw_message: Local<v8_primitive::String>, raw_options: Local<Value>) -> Local<Value> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let error = TaggedObject::new();
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let mut options = DirectHandle::<Object, Handle<Object>>::new();
            if !raw_options.base.is_empty() {
                options = Utils::open_direct_handle_data(raw_options.deref().cast());
            }
            let message = Utils::open_direct_handle_string(raw_message.deref());
            let constructor = <DirectHandle<JSFunction>>::from_handle(i_isolate.wasm_link_error_function());
            error.assign(
                i_isolate.factory().new_error_js_function_string(constructor, message, options).deref().base.base,
            );
        }
        Utils::to_local_object(direct_handle_tagged(error, i_isolate))
    }

    pub unsafe fn wasm_runtime_error(
        raw_message: Local<v8_primitive::String>,
        raw_options: Local<Value>,
    ) -> Local<Value> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let error = TaggedObject::new();
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let mut options = DirectHandle::<Object, Handle<Object>>::new();
            if !raw_options.base.is_empty() {
                options = Utils::open_direct_handle_data(raw_options.deref().cast());
            }
            let message = Utils::open_direct_handle_string(raw_message.deref());
            let constructor = <DirectHandle<JSFunction>>::from_handle(i_isolate.wasm_runtime_error_function());
            error.assign(
                i_isolate.factory().new_error_js_function_string(constructor, message, options).deref().base.base,
            );
        }
        Utils::to_local_object(direct_handle_tagged(error, i_isolate))
    }

    pub unsafe fn wasm_suspend_error(
        raw_message: Local<v8_primitive::String>,
        raw_options: Local<Value>,
    ) -> Local<Value> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let error = TaggedObject::new();
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let mut options = DirectHandle::<Object, Handle<Object>>::new();
            if !raw_options.base.is_empty() {
                options = Utils::open_direct_handle_data(raw_options.deref().cast());
            }
            let message = Utils::open_direct_handle_string(raw_message.deref());
            let constructor = <DirectHandle<JSFunction>>::from_handle(i_isolate.wasm_suspend_error_function());
            error.assign(
                i_isolate.factory().new_error_js_function_string(constructor, message, options).deref().base.base,
            );
        }
        Utils::to_local_object(direct_handle_tagged(error, i_isolate))
    }

    pub unsafe fn error(raw_message: Local<v8_primitive::String>, raw_options: Local<Value>) -> Local<Value> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let error = TaggedObject::new();
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let mut options = DirectHandle::<Object, Handle<Object>>::new();
            if !raw_options.base.is_empty() {
                options = Utils::open_direct_handle_data(raw_options.deref().cast());
            }
            let message = Utils::open_direct_handle_string(raw_message.deref());
            let constructor = <DirectHandle<JSFunction>>::from_handle(i_isolate.error_function());
            error.assign(
                i_isolate.factory().new_error_js_function_string(constructor, message, options).deref().base.base,
            );
        }
        Utils::to_local_object(direct_handle_tagged(error, i_isolate))
    }

    /// Creates an error message for the given exception.
    /// Will try to reconstruct the original stack trace from the exception value,
    /// or capture the current stack trace if not available.
    pub unsafe fn create_message(v8_isolate: Ptr<v8_isolate::Isolate>, exception: Local<Value>) -> Local<Message> {
        let obj = Utils::open_handle_data(exception.deref().cast());
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        rt::scoped!(HandleScope, scope = HandleScope::new(i_isolate));
        Utils::message_to_local(
            scope.close_and_escape(i_isolate.create_message(DirectHandle::from_handle(obj), Ptr::null())),
        )
    }

    /// Returns the original stack trace that was captured at the creation time
    /// of a given exception, or an empty handle if not available.
    pub unsafe fn get_stack_trace(exception: Local<Value>) -> Local<StackTrace> {
        let obj = Utils::open_direct_handle_data(exception.deref().cast());
        if !is_js_object(obj.deref_object()) {
            return Local::new();
        }
        let js_obj = cast::<JSObject, Object, _, DirectHandle<JSObject>>(obj);
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let stack_trace = i_isolate.get_detailed_stack_trace(DirectHandle::from_direct_handle_js_object(js_obj));
        Utils::stack_trace_to_local(stack_trace)
    }

    /// Captures the current stack trace and attaches it to the given object in the
    /// form of `stack` property.
    pub unsafe fn capture_stack_trace(context: Local<Context>, object: Local<v8_object::Object>) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Exception_CaptureStackTrace
            )
        );
        let obj = Utils::open_handle_object(object.deref());
        if !is_js_object_heap_object(obj.deref().base) {
            return just(false);
        }
        let js_obj = cast::<JSObject, JSReceiver, _, Handle_2<JSObject>>(obj);
        let mode = FrameSkipMode::SKIP_FIRST;
        let result = ErrorUtils::capture_stack_trace(i_isolate, DirectHandle::from_handle(js_obj), mode, Handle::new());
        let mut handle = DirectHandle::<Object, Handle<Object>>::new();
        if !result.to_handle_direct_handle_direct_handle_ptr(handle.p()) {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }
}

impl v8_object::Object {
    /// If this object is a Set, Map, WeakSet or WeakMap, this returns a
    /// representation of the elements of this object as an array.
    /// If this object is a SetIterator or MapIterator, this returns all
    /// elements of the underlying collection, starting at the iterator's current
    /// position.
    /// For other types, this will return an empty MaybeLocal<Array> (without
    /// scheduling an exception).
    pub unsafe fn preview_entries(&self, is_key_value: Ptr<bool>) -> MaybeLocal<Array> {
        let object = Utils::open_direct_handle_object(self.p());
        let i_isolate = Isolate::Current();
        if i_isolate.is_execution_terminating() {
            return MaybeLocal::new();
        }
        if self.is_map() {
            *is_key_value.m() = true;
            return MaybeLocal::from_local(Map::cast(self.p().cast()).as_array());
        }
        if self.is_set() {
            *is_key_value.m() = false;
            return MaybeLocal::from_local(Set::cast(self.p().cast()).as_array());
        }
        let v8_isolate = i_isolate.cast::<v8_isolate::Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if is_js_weak_collection_heap_object(object.deref().base) {
            *is_key_value.m() = is_js_weak_map_heap_object(object.deref().base);
            return MaybeLocal::from_local(Utils::to_local_js_array(JSWeakCollection::get_entries(
                cast::<JSWeakCollection, JSReceiver, _, _>(object),
                0,
            )));
        }
        if is_js_map_iterator_heap_object(object.deref().base) {
            let it = cast::<JSMapIterator, JSReceiver, _, DirectHandle<JSMapIterator>>(object);
            let kind = it.map().instance_type() as MapAsArrayKind;
            *is_key_value.m() = kind == map_as_array_kind::ENTRIES;
            if !it.has_more::<2, { OrderedHashMap::PREFIX_SIZE }>() {
                return MaybeLocal::from_local(Array::make(v8_isolate, 0));
            }
            return MaybeLocal::from_local(Utils::to_local_js_array(map_as_array(
                i_isolate,
                it.table(),
                Smi::to_int(it.index()),
                kind,
            )));
        }
        if is_js_set_iterator_heap_object(object.deref().base) {
            let it = cast::<JSSetIterator, JSReceiver, _, DirectHandle<JSSetIterator>>(object);
            let kind = it.map().instance_type() as SetAsArrayKind;
            *is_key_value.m() = kind == set_as_array_kind::ENTRIES;
            if !it.has_more::<1, { OrderedHashSet::PREFIX_SIZE }>() {
                return MaybeLocal::from_local(Array::make(v8_isolate, 0));
            }
            return MaybeLocal::from_local(Utils::to_local_js_array(set_as_array(
                i_isolate,
                it.table(),
                Smi::to_int(it.index()),
                kind,
            )));
        }
        MaybeLocal::new()
    }
}

impl CpuProfileNode {
    /// Returns function name (empty string for anonymous functions.)
    pub unsafe fn get_function_name(&self) -> Local<v8_primitive::String> {
        let node = self.p().cast::<ProfileNode>();
        let i_isolate = node.isolate();
        let entry = node.entry();
        let name = <DirectHandle<String>>::from_handle(
            i_isolate.factory().internalize_utf8_string(string_view::from_value(entry.name())),
        );
        to_api_handle(DirectHandle::from_direct_handle(name))
    }

    /// Returns function name (empty string for anonymous functions.)
    /// The string ownership is *not* passed to the caller. It stays valid until
    /// profile is deleted. The function is thread safe.
    pub unsafe fn get_function_name_str(&self) -> Ptr<i8> {
        let node = self.p().cast::<ProfileNode>();
        node.entry().name()
    }

    /// Returns id of the script where function is located.
    pub unsafe fn get_script_id(&self) -> i32 {
        let node = self.p().cast::<ProfileNode>();
        let entry = node.entry();
        entry.script_id()
    }

    /// Returns resource name for script from where the function originates.
    pub unsafe fn get_script_resource_name(&self) -> Local<v8_primitive::String> {
        let node = self.p().cast::<ProfileNode>();
        let i_isolate = node.isolate();
        to_api_handle(DirectHandle::from_handle_string(
            i_isolate.factory().internalize_utf8_string(string_view::from_value(node.entry().resource_name())),
        ))
    }

    /// Returns resource name for script from where the function originates.
    /// The string ownership is *not* passed to the caller. It stays valid until
    /// profile is deleted. The function is thread safe.
    pub unsafe fn get_script_resource_name_str(&self) -> Ptr<i8> {
        let node = self.p().cast::<ProfileNode>();
        node.entry().resource_name()
    }

    /// Return true if the script from where the function originates is flagged as
    /// being shared cross-origin.
    pub unsafe fn is_script_shared_cross_origin(&self) -> bool {
        let node = self.p().cast::<ProfileNode>();
        node.entry().is_shared_cross_origin()
    }

    /// Returns the number, 1-based, of the line where the function originates.
    /// NO_LINE_NUMBER_INFO if no line number information is available.
    pub unsafe fn get_line_number(&self) -> i32 { self.p().cast::<ProfileNode>().line_and_column().line }

    /// Returns 1-based number of the column where the function originates.
    /// NO_COLUMN_NUMBER_INFO if no column number information is available.
    pub unsafe fn get_column_number(&self) -> i32 { self.p().cast::<ProfileNode>().line_and_column().column }

    /// Returns the number of the function's source lines that collect the samples.
    pub unsafe fn get_hit_line_count(&self) -> u32 {
        let node = self.p().cast::<ProfileNode>();
        node.get_hit_line_count()
    }

    /// Returns the set of source lines that collect the samples.
    /// The caller allocates buffer and responsible for releasing it.
    /// True if all available entries are copied, otherwise false.
    /// The function copies nothing if buffer is not large enough.
    pub unsafe fn get_line_ticks(&self, entries: Ptr<LineTick>, length: u32) -> bool {
        let node = self.p().cast::<ProfileNode>();
        node.get_line_ticks(entries, length)
    }

    /// Returns bailout reason for the function
    /// if the optimization was disabled for it.
    pub unsafe fn get_bailout_reason(&self) -> Ptr<i8> {
        let node = self.p().cast::<ProfileNode>();
        node.entry().bailout_reason()
    }

    /// Returns the count of samples where the function was currently executing.
    pub unsafe fn get_hit_count(&self) -> u32 { self.p().cast::<ProfileNode>().self_ticks() }

    /// Returns id of the node. The id is unique within the tree
    pub unsafe fn get_node_id(&self) -> u32 { self.p().cast::<ProfileNode>().id() }

    /// Gets the type of the source which the node was captured from.
    pub unsafe fn get_source_type(&self) -> CpuProfileNodeSourceType { self.p().cast::<ProfileNode>().source_type() }

    /// Returns child nodes count of the node.
    pub unsafe fn get_children_count(&self) -> i32 { self.p().cast::<ProfileNode>().children().size() as i32 }

    /// Retrieves a child node by index.
    pub unsafe fn get_child(&self, index: i32) -> Ptr<Self> {
        let child = *self.p().cast::<ProfileNode>().children().at(index as usize);
        child.cast()
    }

    /// Retrieves the ancestor node, or null if the root.
    pub unsafe fn get_parent(&self) -> Ptr<Self> {
        let parent = self.p().cast::<ProfileNode>().parent();
        parent.cast()
    }

    /// Retrieves deopt infos for the node.
    pub unsafe fn get_deopt_infos(&self) -> Ptr<vector<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>> {
        let node = self.p().cast::<ProfileNode>();
        node.deopt_infos()
    }
}

impl CpuProfile {
    /// Deletes the profile and removes it from CpuProfiler's list.
    /// All pointers to nodes previously returned become invalid.
    pub unsafe fn delete(&self) {
        let profile = self.p().cast::<profile_generator::CpuProfile>();
        let profiler = profile.cpu_profiler();
        rt::dcheck!(!profiler.is_null());
        profiler.delete_profile(profile);
    }

    /// Returns CPU profile title.
    pub unsafe fn get_title(&self) -> Local<v8_primitive::String> {
        let profile = self.p().cast::<profile_generator::CpuProfile>();
        let i_isolate = profile.top_down().isolate();
        to_api_handle(DirectHandle::from_handle_string(
            i_isolate.factory().internalize_utf8_string(string_view::from_value(profile.title())),
        ))
    }

    /// Returns the root node of the top down call tree.
    pub unsafe fn get_top_down_root(&self) -> Ptr<CpuProfileNode> {
        let profile = self.p().cast::<profile_generator::CpuProfile>();
        profile.top_down().root().cast()
    }

    /// Returns profile node corresponding to the top frame the sample at
    /// the given index.
    pub unsafe fn get_sample(&self, index: i32) -> Ptr<CpuProfileNode> {
        let profile = self.p().cast::<profile_generator::CpuProfile>();
        profile.sample(index).node.cast()
    }

    /// Returns the timestamp of the sample. The timestamp is the number of
    /// microseconds since some unspecified starting point.
    /// The point is equal to the starting point used by get_start_time.
    pub unsafe fn get_sample_timestamp(&self, index: i32) -> isize {
        let profile = self.p().cast::<profile_generator::CpuProfile>();
        profile.sample(index).timestamp.since_origin().in_microseconds()
    }

    /// Returns state of the vm when sample was captured.
    pub unsafe fn get_sample_state(&self, index: i32) -> StateTag {
        let profile = self.p().cast::<profile_generator::CpuProfile>();
        profile.sample(index).state_tag
    }

    /// Returns state of the embedder when sample was captured.
    pub unsafe fn get_sample_embedder_state(&self, index: i32) -> EmbedderStateTag {
        let profile = self.p().cast::<profile_generator::CpuProfile>();
        profile.sample(index).embedder_state_tag
    }

    /// Returns the embedder-supplied sample context for the sample at the given
    /// index. The pointer was produced by the SampleContextExtractor installed
    /// on the CpuProfiler that recorded this profile. If no extractor was
    /// installed, or the extractor returned nullptr for this sample, returns
    /// nullptr.
    pub unsafe fn get_sample_context(&self, index: i32) -> Ptr<rt::c_void> {
        let profile = self.p().cast::<profile_generator::CpuProfile>();
        profile.sample(index).sample_context
    }

    /// Returns time when the profile recording was started (in microseconds)
    /// since some unspecified starting point.
    pub unsafe fn get_start_time(&self) -> isize {
        let profile = self.p().cast::<profile_generator::CpuProfile>();
        profile.start_time().since_origin().in_microseconds()
    }

    /// Returns time when the profile recording was stopped (in microseconds)
    /// since some unspecified starting point.
    /// The point is equal to the starting point used by get_start_time.
    pub unsafe fn get_end_time(&self) -> isize {
        let profile = self.p().cast::<profile_generator::CpuProfile>();
        profile.end_time().since_origin().in_microseconds()
    }
}

pub unsafe fn to_internal_cpu_profile(profile: Ptr<CpuProfile>) -> Ptr<profile_generator::CpuProfile> { profile.cast() }

impl CpuProfile {
    #[cfg(not(feature = "libv8.so"))]
    /// Prepare a serialized representation of the profile. The result
    /// is written into the stream provided in chunks of specified size.
    ///
    /// For the JSON format, heap contents are represented as an object
    /// with the following structure:
    ///
    /// {
    ///   nodes: [nodes array],
    ///   startTime: number,
    ///   endTime: number
    ///   samples: [strings array]
    ///   timeDeltas: [numbers array]
    /// }
    pub unsafe fn serialize(&self, stream: Ptr<OutputStream>, format: CpuProfileSerializationFormat) {
        Utils::api_check(
            matches!(format, CpuProfileSerializationFormat::JSON),
            c"v8::CpuProfile::Serialize".p(),
            c"Unknown serialization format".p(),
        );
        Utils::api_check(
            stream.dyn_get_chunk_size() > 0,
            c"v8::CpuProfile::Serialize".p(),
            c"Invalid stream chunk size".p(),
        );
        let serializer = CpuProfileJSONSerializer::new(to_internal_cpu_profile(self.p()));
        serializer.serialize(stream);
    }

    /// Returns number of samples recorded. The samples are not recorded unless
    /// |record_samples| parameter of CpuProfiler::StartCpuProfiling is true.
    pub unsafe fn get_samples_count(&self) -> i32 { self.p().cast::<profile_generator::CpuProfile>().samples_count() }
}

impl v8_profiler::CpuProfiler {
    /// Creates a new CPU profiler for the |isolate|. The isolate must be
    /// initialized. The profiler object must be disposed after use by calling
    /// |Dispose| method.
    pub unsafe fn make(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        naming_mode: CpuProfilingNamingMode,
        logging_mode: CpuProfilingLoggingMode,
    ) -> Ptr<Self> {
        let p = rt::operator_new(size_of::<CpuProfiler>()).cast::<CpuProfiler>();
        p.construct(v8_isolate.cast(), naming_mode, logging_mode);
        p.cast()
    }
}

impl CpuProfilingOptions {
    /// \param mode Type of computation of stack frame line numbers.
    /// \param max_samples The maximum number of samples that should be recorded by
    ///                   the profiler. Samples obtained after this limit will be
    ///                   discarded.
    /// \param sampling_interval_us controls the profile-specific target
    ///                            sampling interval. The provided sampling
    ///                            interval will be snapped to the next lowest
    ///                            non-zero multiple of the profiler's sampling
    ///                            interval, set via set_sampling_interval(). If
    ///                            zero, the sampling interval will be equal to
    ///                            the profiler's sampling interval.
    /// \param filter_context If specified, profiles will only contain frames
    ///                      using this context. Other frames will be elided.
    /// \param profile_source Identifies the source of this CPU profile.
    pub unsafe fn construct(
        &self,
        mode: CpuProfilingMode,
        max_samples: u32,
        sampling_interval_us: i32,
        filter_context: MaybeLocal<Context>,
        profile_source: CpuProfileSource,
    ) {
        self.m().mode = mode;
        self.m().max_samples = max_samples;
        self.m().sampling_interval_us = sampling_interval_us;
        self.m().filter_context = Global::<Context>::new();
        self.m().profile_source = profile_source;
        if !filter_context.is_empty() {
            let local_filter_context = filter_context.to_local_checked();
            self.filter_context.reset_with_isolate(v8_isolate::Isolate::get_current(), local_filter_context.p());
            self.filter_context.set_weak();
        }
    }

    pub unsafe fn raw_filter_context(&self) -> Ptr<rt::c_void> {
        Ptr::new(
            cast::<contexts::Context, Object, _, Tagged<contexts::Context>>(
                Utils::open_persistent(self.filter_context.base.p()).deref_object(),
            )
            .native_context()
            .base
            .address() as *mut rt::c_void,
        )
    }
}

impl v8_profiler::CpuProfiler {
    /// Disposes the CPU profiler object.
    pub unsafe fn dispose(&self) {
        if !self.p().cast::<CpuProfiler>().is_null() {
            self.p().cast::<CpuProfiler>().destroy();
            rt::operator_delete(self.p().cast::<rt::c_void>());
        }
    }

    /// Synchronously collect current stack sample in all profilers attached to
    /// the |isolate|. The call does not affect number of ticks recorded for
    /// the current top node.
    /// |trace_id| is an optional identifier set to the collected sample.
    /// this is useful to associate the sample with a trace event.
    /// |trace_id| is an optional identifier stored in the sample record used
    /// to associate the sample with a trace event.
    pub unsafe fn collect_sample(v8_isolate: Ptr<v8_isolate::Isolate>, trace_id: optional_2<usize>) {
        CpuProfiler::collect_sample_isolate(v8_isolate.cast(), trace_id);
    }

    /// Changes default CPU profiler sampling interval to the specified number
    /// of microseconds. Default interval is 1000us. This method must be called
    /// when there are no profiles being recorded.
    pub unsafe fn set_sampling_interval(&self, us: i32) {
        rt::dcheck!(us >= 0);
        self.p().cast::<CpuProfiler>().set_sampling_interval(TimeDelta::from_microseconds(us as isize));
    }

    /// Sets whether or not the profiler should prioritize consistency of sample
    /// periodicity on Windows. Disabling this can greatly reduce CPU usage, but
    /// may result in greater variance in sample timings from the platform's
    /// scheduler. Defaults to enabled. This method must be called when there are
    /// no profiles being recorded.
    pub unsafe fn set_use_precise_sampling(&self, use_precise_sampling: bool) {
        self.p().cast::<CpuProfiler>().set_use_precise_sampling(use_precise_sampling);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Installs an embedder callback invoked as each sample is captured while
    /// this profiler is recording profiles. The pointer it returns is stored on
    /// the sample, and retrievable via CpuProfile::get_sample_context from every
    /// profile recorded by this profiler. Embedders wanting different extractors
    /// should use a separate CpuProfiler for each. Passing nullptr removes the
    /// extractor. See SampleContextExtractor for the signal-safety contract. This
    /// method must be called when there are no profiles being recorded.
    pub unsafe fn set_sample_context_extractor(
        &self,
        extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        self.p().cast::<CpuProfiler>().set_sample_context_extractor(extractor);
    }

    /// Starts collecting a CPU profile. Several profiles may be collected at once.
    /// Generates an anonymous profiler, without a String identifier.
    pub unsafe fn start(
        &self,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(delegate.p());
        rt::object!(t = CpuProfilingOptions::construct_move(options));
        self.p().cast::<CpuProfiler>().start_profiling(t, unique_ptr::new_move(delegate.p()))
    }

    /// Starts collecting a CPU profile. Title may be an empty string. Several
    /// profiles may be collected at once. Attempts to start collecting several
    /// profiles with the same title are silently ignored.
    pub unsafe fn start_string_cpu_profiling_options(
        &self,
        title: Local<v8_primitive::String>,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(delegate.p());
        let a = Utils::open_direct_handle_string(title.deref()).deref();
        rt::object!(t = CpuProfilingOptions::construct_move(options));
        self.p().cast::<CpuProfiler>().start_profiling_string(a, t, unique_ptr::new_move(delegate.p()))
    }

    /// The same as start_profiling above, but the CpuProfilingMode defaults to
    /// LeafNodeLineNumbers mode, which was the previous default behavior of the
    /// profiler.
    pub unsafe fn start_string(&self, title: Local<v8_primitive::String>, record_samples: bool) -> CpuProfilingResult {
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                if record_samples { CpuProfilingOptions::NO_SAMPLE_LIMIT } else { 0 },
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        let a = Utils::open_direct_handle_string(title.deref()).deref();
        rt::object!(t = CpuProfilingOptions::construct_move(options));
        self.p().cast::<CpuProfiler>().start_profiling_string(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()))
    }

    /// Starts profiling with the same semantics as above, except with expanded
    /// parameters.
    ///
    /// |record_samples| parameter controls whether individual samples should
    /// be recorded in addition to the aggregated tree.
    ///
    /// |max_samples| controls the maximum number of samples that should be
    /// recorded by the profiler. Samples obtained after this limit will be
    /// discarded.
    pub unsafe fn start_string_cpu_profiling_mode(
        &self,
        title: Local<v8_primitive::String>,
        mode: CpuProfilingMode,
        record_samples: bool,
        max_samples: u32,
    ) -> CpuProfilingResult {
        rt::object!(
            options = CpuProfilingOptions::construct(
                mode,
                if record_samples { max_samples } else { 0 },
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        let a = Utils::open_direct_handle_string(title.deref()).deref();
        rt::object!(t = CpuProfilingOptions::construct_move(options));
        self.p().cast::<CpuProfiler>().start_profiling_string(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()))
    }

    /// Starts collecting a CPU profile. Title may be an empty string. Several
    /// profiles may be collected at once. Attempts to start collecting several
    /// profiles with the same title are silently ignored.
    pub unsafe fn start_profiling_cpu_profiling_options(
        &self,
        title: Local<v8_primitive::String>,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingStatus {
        let _delegate = rt::guard(delegate.p());
        rt::object!(t = CpuProfilingOptions::construct_move(options));
        self.start_string_cpu_profiling_options(title, t, unique_ptr::new_move(delegate.p())).status
    }

    /// The same as start_profiling above, but the CpuProfilingMode defaults to
    /// LeafNodeLineNumbers mode, which was the previous default behavior of the
    /// profiler.
    pub unsafe fn start_profiling(
        &self,
        title: Local<v8_primitive::String>,
        record_samples: bool,
    ) -> CpuProfilingStatus {
        self.start_string(title, record_samples).status
    }

    /// Starts profiling with the same semantics as above, except with expanded
    /// parameters.
    ///
    /// |record_samples| parameter controls whether individual samples should
    /// be recorded in addition to the aggregated tree.
    ///
    /// |max_samples| controls the maximum number of samples that should be
    /// recorded by the profiler. Samples obtained after this limit will be
    /// discarded.
    pub unsafe fn start_profiling_cpu_profiling_mode(
        &self,
        title: Local<v8_primitive::String>,
        mode: CpuProfilingMode,
        record_samples: bool,
        max_samples: u32,
    ) -> CpuProfilingStatus {
        self.start_string_cpu_profiling_mode(title, mode, record_samples, max_samples).status
    }

    /// Stops collecting CPU profile with a given title and returns it.
    /// If the title given is empty, finishes the last profile started.
    pub unsafe fn stop_profiling(&self, title: Local<v8_primitive::String>) -> Ptr<CpuProfile> {
        self.p()
            .cast::<CpuProfiler>()
            .stop_profiling_string(Utils::open_direct_handle_string(title.deref()).deref())
            .cast()
    }

    /// Stops collecting CPU profile with a given id and returns it.
    pub unsafe fn stop(&self, id: u32) -> Ptr<CpuProfile> {
        self.p().cast::<CpuProfiler>().stop_profiling_u32(id).cast()
    }

    /// Generate more detailed source positions to code objects. This results in
    /// better results when mapping profiling samples to script source.
    pub unsafe fn use_detailed_source_positions_for_profiling(v8_isolate: Ptr<v8_isolate::Isolate>) {
        v8_isolate.cast::<Isolate>().set_detailed_source_positions_for_profiling(true);
    }
}

impl CodeEvent {
    pub unsafe fn get_code_start_address(&self) -> usize { self.p().cast::<log::CodeEvent>().code_start_address }

    pub unsafe fn get_code_size(&self) -> usize { self.p().cast::<log::CodeEvent>().code_size }

    pub unsafe fn get_function_name(&self) -> Local<v8_primitive::String> {
        to_api_handle(DirectHandle::from_direct_handle(self.p().cast::<log::CodeEvent>().function_name))
    }

    pub unsafe fn get_script_name(&self) -> Local<v8_primitive::String> {
        to_api_handle(DirectHandle::from_direct_handle(self.p().cast::<log::CodeEvent>().script_name))
    }

    pub unsafe fn get_script_line(&self) -> i32 { self.p().cast::<log::CodeEvent>().script_line }

    pub unsafe fn get_script_column(&self) -> i32 { self.p().cast::<log::CodeEvent>().script_column }

    /// NOTE (mmarchini): We can't allocate objects in the heap when we collect
    /// existing code, and both the code type and the comment are not stored in the
    /// heap, so we return those as const char*.
    pub unsafe fn get_code_type(&self) -> CodeEventType { self.p().cast::<log::CodeEvent>().code_type }

    pub unsafe fn get_comment(&self) -> Ptr<i8> { self.p().cast::<log::CodeEvent>().comment }

    pub unsafe fn get_previous_code_start_address(&self) -> usize {
        self.p().cast::<log::CodeEvent>().previous_code_start_address
    }

    pub unsafe fn get_code_event_type_name(code_event_type: CodeEventType) -> Ptr<i8> {
        match code_event_type {
            CodeEventType::UnknownType => c"Unknown".p(),
            CodeEventType::BuiltinType => c"Builtin".p(),
            CodeEventType::CallbackType => c"Callback".p(),
            CodeEventType::EvalType => c"Eval".p(),
            CodeEventType::FunctionType => c"Function".p(),
            CodeEventType::InterpretedFunctionType => c"InterpretedFunction".p(),
            CodeEventType::HandlerType => c"Handler".p(),
            CodeEventType::BytecodeHandlerType => c"BytecodeHandler".p(),
            CodeEventType::LazyCompileType => c"LazyCompile".p(),
            CodeEventType::RegExpType => c"RegExp".p(),
            CodeEventType::ScriptType => c"Script".p(),
            CodeEventType::StubType => c"Stub".p(),
            CodeEventType::RelocationType => c"Relocation".p(),
        }
    }
}

impl CodeEventHandler {
    /// Creates a new listener for the |isolate|. The isolate must be initialized.
    /// The listener object must be disposed after use by calling |Dispose| method.
    /// Multiple listeners can be created for the same isolate.
    pub unsafe fn construct(&self, v8_isolate: Ptr<v8_isolate::Isolate>) {
        self.m().vptr = Ptr::new(rt::table!(CODE_EVENT_HANDLER_VTABLE));
        let p = rt::operator_new(size_of::<ExternalLogEventListener>()).cast::<ExternalLogEventListener>();
        p.construct(v8_isolate.cast());
        self.m().internal_listener = p.cast();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CODE_EVENT_HANDLER_VTABLE));
        if !self.internal_listener.cast::<ExternalLogEventListener>().is_null() {
            self.internal_listener.cast::<ExternalLogEventListener>().delete();
        }
    }

    /// Call `enable()` to starts listening to code creation and code relocation
    /// events. These events will be handled by `Handle()`.
    pub unsafe fn enable(&self) { self.internal_listener.cast::<ExternalLogEventListener>().start_listening(self.p()); }

    /// Call `disable()` to stop listening to code creation and code relocation
    /// events.
    pub unsafe fn disable(&self) { self.internal_listener.cast::<ExternalLogEventListener>().stop_listening(); }
}

pub unsafe fn to_internal_heap_graph_edge(edge: Ptr<HeapGraphEdge>) -> Ptr<heap_snapshot_generator::HeapGraphEdge> {
    edge.cast()
}

impl HeapGraphEdge {
    /// Returns edge type (see HeapGraphEdge::Type).
    pub unsafe fn get_type(&self) -> HeapGraphEdgeType {
        HeapGraphEdgeType::from_raw(to_internal_heap_graph_edge(self.p()).type_() as u32)
    }

    /// Returns edge name. This can be a variable name, an element index, or
    /// a property name.
    pub unsafe fn get_name(&self) -> Local<Value> {
        let edge = to_internal_heap_graph_edge(self.p());
        let i_isolate = edge.isolate();
        match edge.type_() {
            heap_snapshot_generator::HeapGraphEdgeType::ContextVariable
            | heap_snapshot_generator::HeapGraphEdgeType::Internal
            | heap_snapshot_generator::HeapGraphEdgeType::Property
            | heap_snapshot_generator::HeapGraphEdgeType::Shortcut
            | heap_snapshot_generator::HeapGraphEdgeType::Weak => {
                Local::<Value>::from_local(to_api_handle(DirectHandle::from_handle_string(
                    i_isolate.factory().internalize_utf8_string(string_view::from_value(edge.name())),
                )))
            }
            heap_snapshot_generator::HeapGraphEdgeType::Element
            | heap_snapshot_generator::HeapGraphEdgeType::Hidden => Local::<Value>::from_local_number(to_api_handle(
                DirectHandle::from_handle_number(i_isolate.factory().new_number_from_int(edge.index())),
            )),
        }
    }

    /// Returns origin node.
    pub unsafe fn get_from_node(&self) -> Ptr<HeapGraphNode> {
        let from = to_internal_heap_graph_edge(self.p()).from();
        from.cast()
    }

    /// Returns destination node.
    pub unsafe fn get_to_node(&self) -> Ptr<HeapGraphNode> {
        let to = to_internal_heap_graph_edge(self.p()).to();
        to.cast()
    }
}

pub unsafe fn to_internal_heap_graph_node(entry: Ptr<HeapGraphNode>) -> Ptr<HeapEntry> { entry.cast() }

impl HeapGraphNode {
    /// Returns node type (see HeapGraphNode::Type).
    pub unsafe fn get_type(&self) -> HeapGraphNodeType {
        HeapGraphNodeType::from_raw(to_internal_heap_graph_node(self.p()).type_() as u32)
    }

    /// Returns node name. Depending on node's type this can be the name
    /// of the constructor (for objects), the name of the function (for
    /// closures), string value, or an empty string (for compiled code).
    pub unsafe fn get_name(&self) -> Local<v8_primitive::String> {
        let i_isolate = to_internal_heap_graph_node(self.p()).isolate();
        to_api_handle(DirectHandle::from_handle_string(
            i_isolate
                .factory()
                .internalize_utf8_string(string_view::from_value(to_internal_heap_graph_node(self.p()).name())),
        ))
    }

    /// Returns node id. For the same heap object, the id remains the same
    /// across all snapshots.
    pub unsafe fn get_id(&self) -> u32 { to_internal_heap_graph_node(self.p()).id() }

    /// Returns node's own size, in bytes.
    pub unsafe fn get_shallow_size(&self) -> usize { to_internal_heap_graph_node(self.p()).self_size() }

    /// Returns child nodes count of the node.
    pub unsafe fn get_children_count(&self) -> i32 { to_internal_heap_graph_node(self.p()).children_count() }

    /// Retrieves a child by index.
    pub unsafe fn get_child(&self, index: i32) -> Ptr<HeapGraphEdge> {
        to_internal_heap_graph_node(self.p()).child_mut(index).cast()
    }
}

pub unsafe fn to_internal_heap_snapshot(snapshot: Ptr<HeapSnapshot>) -> Ptr<heap_snapshot_generator::HeapSnapshot> {
    snapshot.cast()
}

impl HeapSnapshot {
    /// Deletes the snapshot and removes it from HeapProfiler's list.
    /// All pointers to nodes, edges and paths previously returned become
    /// invalid.
    pub unsafe fn delete(&self) {
        let i_isolate = to_internal_heap_snapshot(self.p()).profiler().isolate();
        if i_isolate.heap_mut().heap_profiler().get_snapshots_count() > 1
            || i_isolate.heap_mut().heap_profiler().is_taking_snapshot()
        {
            to_internal_heap_snapshot(self.p()).delete();
        } else {
            // If this is the last snapshot, clean up all accessory data as well.
            i_isolate.heap_mut().heap_profiler().delete_all_snapshots();
        }
    }

    /// Returns the root node of the heap graph.
    pub unsafe fn get_root(&self) -> Ptr<HeapGraphNode> { to_internal_heap_snapshot(self.p()).root().cast() }

    /// Returns a node by its id.
    pub unsafe fn get_node_by_id(&self, id: u32) -> Ptr<HeapGraphNode> {
        to_internal_heap_snapshot(self.p()).get_entry_by_id_mut(id).cast()
    }

    /// Returns total nodes count in the snapshot.
    pub unsafe fn get_nodes_count(&self) -> i32 { to_internal_heap_snapshot(self.p()).entries_mut().size() as i32 }

    /// Returns a node by index.
    pub unsafe fn get_node(&self, index: i32) -> Ptr<HeapGraphNode> {
        to_internal_heap_snapshot(self.p()).entries_mut().at(index as usize).cast()
    }

    /// Returns a max seen JS object Id.
    pub unsafe fn get_max_snapshot_js_object_id(&self) -> u32 {
        to_internal_heap_snapshot(self.p()).max_snapshot_js_object_id()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Prepare a serialized representation of the snapshot. The result
    /// is written into the stream provided in chunks of specified size.
    /// The total length of the serialized snapshot is unknown in
    /// advance, it can be roughly equal to JS heap size (that means,
    /// it can be really big - tens of megabytes).
    ///
    /// For the JSON format, heap contents are represented as an object
    /// with the following structure:
    ///
    /// {
    ///   snapshot: {
    ///     title: "...",
    ///     uid: nnn,
    ///     meta: { meta-info },
    ///     node_count: nnn,
    ///     edge_count: nnn
    ///   },
    ///   nodes: [nodes array],
    ///   edges: [edges array],
    ///   strings: [strings array]
    /// }
    ///
    /// Nodes reference strings, other nodes, and edges by their indexes
    /// in corresponding arrays.
    pub unsafe fn serialize(&self, stream: Ptr<OutputStream>, format: HeapSnapshotSerializationFormat) {
        Utils::api_check(
            matches!(format, HeapSnapshotSerializationFormat::JSON),
            c"v8::HeapSnapshot::Serialize".p(),
            c"Unknown serialization format".p(),
        );
        Utils::api_check(
            stream.dyn_get_chunk_size() > 0,
            c"v8::HeapSnapshot::Serialize".p(),
            c"Invalid stream chunk size".p(),
        );
        rt::object!(serializer = HeapSnapshotJSONSerializer::construct(to_internal_heap_snapshot(self.p())));
        serializer.serialize(stream);
    }
}

impl HeapProfiler {
    /// Returns the number of snapshots taken.
    pub unsafe fn get_snapshot_count(&self) -> i32 {
        self.p().cast::<heap_profiler::HeapProfiler>().get_snapshots_count()
    }

    pub unsafe fn query_objects(
        &self,
        v8_context: Local<Context>,
        predicate: Ptr<QueryObjectPredicate>,
        objects: Ptr<VectorObjectGlobal>,
    ) {
        let isolate = Isolate::Current();
        let profiler = self.p().cast::<heap_profiler::HeapProfiler>();
        rt::dcheck!(isolate == profiler.isolate());
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
        profiler.query_objects(
            DirectHandle::from_direct_handle_native_context(Utils::open_direct_handle_context(v8_context.deref())),
            predicate,
            objects,
        );
    }

    /// Returns a snapshot by index.
    pub unsafe fn get_heap_snapshot(&self, index: i32) -> Ptr<HeapSnapshot> {
        self.p().cast::<heap_profiler::HeapProfiler>().get_snapshot(index).cast()
    }

    /// Returns SnapshotObjectId for a heap object referenced by |value| if
    /// it has been seen by the heap profiler, UNKNOWN_OBJECT_ID otherwise.
    pub unsafe fn get_object_id(&self, value: Local<Value>) -> u32 {
        let obj = Utils::open_direct_handle_data(value.deref().cast());
        self.p().cast::<heap_profiler::HeapProfiler>().get_snapshot_object_id(obj)
    }

    /// Returns SnapshotObjectId for a native object referenced by |value| if it
    /// has been seen by the heap profiler, UNKNOWN_OBJECT_ID otherwise.
    pub unsafe fn get_object_id_void(&self, value: Ptr<rt::c_void>) -> u32 {
        self.p().cast::<heap_profiler::HeapProfiler>().get_snapshot_object_id_void(value)
    }

    /// Returns heap object with given SnapshotObjectId if the object is alive,
    /// otherwise empty handle is returned.
    pub unsafe fn find_object_by_id(&self, id: u32) -> Local<Value> {
        let obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
            self.p().cast::<heap_profiler::HeapProfiler>().find_heap_object_by_id(id),
        );
        if obj.is_null() {
            return Local::new();
        }
        Utils::to_local_object(obj)
    }

    /// Clears internal map from SnapshotObjectId to heap object. The new objects
    /// will not be added into it unless a heap snapshot is taken or heap object
    /// tracking is kicked off.
    pub unsafe fn clear_object_ids(&self) { self.p().cast::<heap_profiler::HeapProfiler>().clear_heap_object_map(); }

    /// Takes a heap snapshot.
    ///
    /// \returns the snapshot.
    pub unsafe fn take_heap_snapshot(&self, options: Ptr<HeapSnapshotOptions>) -> Ptr<HeapSnapshot> {
        self.p().cast::<heap_profiler::HeapProfiler>().take_snapshot(*options).cast()
    }

    /// Takes a heap snapshot. See `HeapSnapshotOptions` for details on the
    /// parameters.
    ///
    /// \returns the snapshot.
    pub unsafe fn take_heap_snapshot_activity_control(
        &self,
        control: Ptr<ActivityControl>,
        resolver: Ptr<HeapProfilerContextNameResolver>,
        hide_internals: bool,
        capture_numeric_value: bool,
    ) -> Ptr<HeapSnapshot> {
        let mut options = HeapSnapshotOptions::new();
        options.control = control;
        options.context_name_resolver = resolver;
        options.snapshot_mode =
            if hide_internals { HeapSnapshotMode::Regular } else { HeapSnapshotMode::ExposeInternals };
        options.numerics_mode =
            if capture_numeric_value { NumericsMode::ExposeNumericValues } else { NumericsMode::HideNumericValues };
        self.take_heap_snapshot(options.p())
    }

    /// Obtains list of Detached JS Wrapper Objects. This functon calls garbage
    /// collection, then iterates over traced handles in the isolate
    pub unsafe fn get_detached_js_wrapper_objects(&self, ret: Ptr<VectorValueLocal>) {
        self.p().cast::<heap_profiler::HeapProfiler>().get_detached_js_wrapper_objects(ret);
    }

    /// Starts tracking of heap objects population statistics. After calling
    /// this method, all heap objects relocations done by the garbage collector
    /// are being registered.
    ///
    /// |track_allocations| parameter controls whether stack trace of each
    /// allocation in the heap will be recorded and reported as part of
    /// HeapSnapshot.
    pub unsafe fn start_tracking_heap_objects(&self, track_allocations: bool) {
        self.p().cast::<heap_profiler::HeapProfiler>().start_heap_objects_tracking(track_allocations);
    }

    /// Stops tracking of heap objects population statistics, cleans up all
    /// collected data. start_heap_objects_tracking must be called again prior to
    /// calling get_heap_stats next time.
    pub unsafe fn stop_tracking_heap_objects(&self) {
        self.p().cast::<heap_profiler::HeapProfiler>().stop_heap_objects_tracking();
    }

    /// Adds a new time interval entry to the aggregated statistics array. The
    /// time interval entry contains information on the current heap objects
    /// population size. The method also updates aggregated statistics and
    /// reports updates for all previous time intervals via the OutputStream
    /// object. Updates on each time interval are provided as a stream of the
    /// HeapStatsUpdate structure instances.
    /// If |timestamp_us| is supplied, timestamp of the new entry will be written
    /// into it. The return value of the function is the last seen heap object Id.
    ///
    /// start_tracking_heap_objects must be called before the first call to this
    /// method.
    pub unsafe fn get_heap_stats(&self, stream: Ptr<OutputStream>, timestamp_us: Ptr<isize>) -> u32 {
        let heap_profiler = self.p().cast::<heap_profiler::HeapProfiler>();
        heap_profiler.push_heap_objects_stats(stream, timestamp_us)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Starts gathering a sampling heap profile. A sampling heap profile is
    /// similar to tcmalloc's heap profiler and Go's mprof. It samples object
    /// allocations and builds an online 'sampling' heap profile. At any point in
    /// time, this profile is expected to be a representative sample of objects
    /// currently live in the system. Each sampled allocation includes the stack
    /// trace at the time of allocation, which makes this really useful for memory
    /// leak detection.
    ///
    /// This mechanism is intended to be cheap enough that it can be used in
    /// production with minimal performance overhead.
    ///
    /// Allocations are sampled using a randomized Poisson process. On average, one
    /// allocation will be sampled every |sample_interval| bytes allocated. The
    /// |stack_depth| parameter controls the maximum number of stack frames to be
    /// captured on each allocation.
    ///
    /// NOTE: Support for native allocations doesn't exist yet, but is anticipated
    /// in the future.
    ///
    /// Objects allocated before the sampling is started will not be included in
    /// the profile.
    ///
    /// If |sample_context_extractor| is set, it is called on the isolate's thread
    /// for each sampled allocation, and its result is stored in
    /// AllocationProfile::Sample::context. Because it runs while the allocation is
    /// being sampled, it MUST NOT run JavaScript, allocate on a managed heap
    /// (including cppgc) or call into the HeapProfiler. It may create local
    /// handles. It may use Map::Get(Local<Value>, bool*) to read a Map.
    ///
    /// Returns false if a sampling heap profiler is already running.
    pub unsafe fn start_sampling_heap_profiler(
        &self,
        sample_interval: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) -> bool {
        self.p().cast::<heap_profiler::HeapProfiler>().start_sampling_heap_profiler(
            sample_interval,
            stack_depth,
            flags,
            sample_context_extractor,
        )
    }

    /// Stops the sampling heap profile and discards the current profile.
    pub unsafe fn stop_sampling_heap_profiler(&self) {
        self.p().cast::<heap_profiler::HeapProfiler>().stop_sampling_heap_profiler();
    }

    /// Updates the sampling interval for a currently running sampling heap
    /// profiler. The new interval is used for future sample scheduling.
    ///
    /// No-op if the sampling heap profiler is not running.
    pub unsafe fn set_sampling_heap_profiler_interval(&self, sample_interval: usize) {
        self.p().cast::<heap_profiler::HeapProfiler>().set_sampling_heap_profiler_interval(sample_interval);
    }

    /// Returns the currently retained allocation samples without materializing
    /// the full allocation profile tree.
    ///
    /// Returns an empty vector if the sampling heap profiler is not running.
    pub unsafe fn get_sampling_heap_profiler_samples(
        &self,
        ret: Ptr<vector<AllocationProfileSample, allocator<AllocationProfileSample>>>,
    ) {
        self.p().cast::<heap_profiler::HeapProfiler>().get_sampling_heap_profiler_samples(ret);
    }

    /// Returns the sampled profile of allocations allocated (and still live) since
    /// start_sampling_heap_profiler was called. The ownership of the pointer is
    /// transferred to the caller. Returns nullptr if sampling heap profiler is not
    /// active.
    pub unsafe fn get_allocation_profile(&self) -> Ptr<AllocationProfile> {
        self.p().cast::<heap_profiler::HeapProfiler>().get_allocation_profile()
    }

    /// Deletes all snapshots taken. All previously returned pointers to
    /// snapshots and their contents become invalid after this call.
    pub unsafe fn delete_all_heap_snapshots(&self) {
        self.p().cast::<heap_profiler::HeapProfiler>().delete_all_snapshots();
    }
}

#[cfg(not(feature = "libv8.so"))]
impl EmbedderGraph {
    /// Returns a node corresponding to the given V8 value. Ownership is not
    /// transferred. The result pointer is valid while the graph is alive.
    ///
    /// For API compatibility, this default implementation just checks that the
    /// data is a v8::Value and forward it to the variant that takes v8::Value,
    /// which is currently required to be implemented. In the future we'll remove
    /// the v8::Value variant, and make this variant that takes v8::Data abstract
    /// instead. If the embedder subclasses v8::EmbedderGraph and also use
    /// v8::TracedReference<v8::Data>, they must override this variant.
    pub unsafe fn v8_node(&self, data: Ptr<Local<Data>>) -> Ptr<EmbedderGraphNode> {
        check!(data.is_value(), c"data->IsValue()");
        self.p().cast::<EmbedderGraphImpl>().v8_node(Ptr::to(&mut data.as_value()))
    }
}

impl HeapProfiler {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_build_embedder_graph_callback(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.p().cast::<heap_profiler::HeapProfiler>().add_build_embedder_graph_callback(callback, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_build_embedder_graph_callback(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.p().cast::<heap_profiler::HeapProfiler>().remove_build_embedder_graph_callback(callback, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_get_detachedness_callback(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>,
        data: Ptr<rt::c_void>,
    ) {
        self.p().cast::<heap_profiler::HeapProfiler>().set_get_detachedness_callback(callback, data);
    }

    /// Returns whether the heap profiler is currently taking a snapshot.
    pub unsafe fn is_taking_snapshot(&self) -> bool {
        self.p().cast::<heap_profiler::HeapProfiler>().is_taking_snapshot()
    }

    /// Allocates a copy of the provided string within the heap snapshot generator
    /// and returns a pointer to the copy. May only be called during heap snapshot
    /// generation.
    pub unsafe fn copy_name_for_heap_snapshot(&self, name: Ptr<i8>) -> Ptr<i8> {
        self.p().cast::<heap_profiler::HeapProfiler>().copy_name_for_heap_snapshot(name)
    }
}

impl EmbedderStateScope {
    pub unsafe fn construct(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        context: Local<Context>,
        tag: EmbedderStateTag,
    ) {
        let p = rt::operator_new(size_of::<EmbedderState>()).cast::<EmbedderState>();
        p.construct(v8_isolate, context, tag);
        self.m().embedder_state = unique_ptr::<EmbedderState, default_delete<EmbedderState>>::with_ptr(p);
    }

    /// std::unique_ptr's destructor is not compatible with Forward declared
    /// EmbedderState class.
    /// Default destructor must be defined in implementation file.
    pub unsafe fn destroy(&self) { self.embedder_state.destroy::<(), (), (), ()>(); }
}

impl TracedReferenceBase {
    pub unsafe fn check_value(&self) {
        if self.is_empty() {
            return;
        }
        let _cmp = GLOBAL_HANDLE_ZAP_VALUE != **self.slot();
        rt::check!(_cmp, v8_fatal, c"internal::kGlobalHandleZapValue != *reinterpret_cast<uint64_t*>(slot())");
    }
}

impl CFunction {
    pub unsafe fn construct(&self, address: Ptr<rt::c_void>, type_info: Ptr<CFunctionInfo>) {
        self.m().address = address;
        self.m().type_info = type_info;
        check_not_null!(self.address, c"(address_) != nullptr");
        check_not_null!(self.type_info, c"(type_info_) != nullptr");
    }
}

impl CFunctionInfo {
    /// Construct a struct to hold a CFunction's type information.
    /// |return_info| describes the function's return type.
    /// |arg_info| is an array of |arg_count| CTypeInfos describing the
    ///   arguments. Only the last argument may be of the special type
    ///   CTypeInfo::CALLBACK_OPTIONS_TYPE.
    pub unsafe fn construct(
        &self,
        return_info: Ptr<CTypeInfo>,
        arg_count: u32,
        arg_info: Ptr<CTypeInfo>,
        repr: Int64Representation,
    ) {
        self.m().return_info = *return_info;
        self.m().repr = repr;
        self.m().arg_count = arg_count;
        self.m().arg_info = arg_info;
        rt::dcheck!(matches!(repr, Int64Representation::Number | Int64Representation::BigInt));
    }

    /// |index| must be less than argument_count().
    ///  Note: if the last argument passed on construction of CFunctionInfo
    ///  has type CTypeInfo::CALLBACK_OPTIONS_TYPE, it is not included in
    ///  argument_count().
    // DCHECK_LT(index, argument_count());
    pub unsafe fn argument_info(&self, index: u32) -> Ptr<CTypeInfo> { self.arg_info.offset(index as isize) }
}

pub unsafe fn get_function_template_data_v2(isolate: Ptr<v8_isolate::Isolate>, raw_target: Local<Data>) -> Local<Data> {
    let i_isolate = isolate.cast::<Isolate>();
    let target = Utils::open_direct_handle_data(raw_target.deref());
    if is_function_template_info(target.deref_object()) {
        return to_api_handle(DirectHandle::<Object, Handle<Object>>::with_object_object(
            cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(target.deref_object())
                .callback_data(ACQUIRE_LOAD),
            i_isolate,
        ));
    }
    if is_js_function(target.deref_object()) {
        let target_func = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(target);
        let shared = target_func.shared();
        if shared.is_api_function() {
            return to_api_handle(DirectHandle::<Object, Handle<Object>>::with_object_object(
                shared.api_func_data().callback_data(ACQUIRE_LOAD),
                i_isolate,
            ));
        }
    }
    Utils::api_check(
        false,
        c"api_internal::GetFunctionTemplateDataV2".p(),
        c"Target function is not an Api function".p(),
    );
    unreachable!()
}

impl RegisterState {
    pub unsafe fn construct(&self) {
        self.m().pc = Ptr::null();
        self.m().sp = Ptr::null();
        self.m().fp = Ptr::null();
        self.m().lr = Ptr::null();
        self.m().callee_saved = unique_ptr::<CalleeSavedRegisters, default_delete<CalleeSavedRegisters>>::new();
    }

    pub unsafe fn destroy(&self) { self.callee_saved.destroy_2(); }

    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().callee_saved = unique_ptr::<CalleeSavedRegisters, default_delete<CalleeSavedRegisters>>::new();
        self.assign(other);
    }

    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        if other != self.p() {
            self.m().pc = other.pc;
            self.m().sp = other.sp;
            self.m().fp = other.fp;
            self.m().lr = other.lr;
            if other.callee_saved.to_bool() {
                // Make a deep copy if {other.callee_saved} is non-null.
                self.callee_saved.assign_move_unique_ptr_move(Ptr::to(
                    &mut rt::scoped(make_unique::<
                        _,
                        unique_ptr<CalleeSavedRegisters, default_delete<CalleeSavedRegisters>>,
                    >(*other.callee_saved.deref()))
                    .0,
                ));
            } else {
                // Otherwise, set {callee_saved} to null to match {other}.
                self.callee_saved.reset_ptr(Ptr::null());
            }
        }
        self.p()
    }
}

#[cfg(not(feature = "libv8.so"))]
/// This is a wrapper function called from CallApiGetter builtin when profiling
/// or side-effect checking is enabled. It's supposed to set up the runtime
/// call stats scope and check if the getter has side-effects in case debugger
/// enabled the side-effects checking mode.
pub unsafe fn invoke_accessor_getter_callback(
    property: Local<v8_primitive::Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) {
    // Leaving JavaScript.
    let i_isolate = info.get_isolate().cast::<Isolate>();
    let accessor_info = PropertyCallbackArguments::get_accessor_info(info);
    let getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> =
        rt::fn_from_address(accessor_info.getter(IsolateForSandbox::from_isolate(i_isolate)));
    if i_isolate.should_check_side_effects() {
        let receiver_check_unsupported = DirectHandle::<Object, Handle<Object>>::new();
        if !i_isolate.debug().perform_side_effect_check_for_accessor(
            accessor_info,
            receiver_check_unsupported,
            AccessorComponent::ACCESSOR_GETTER,
        ) {
            return;
        }
    }
    rt::object!(
        call_scope = ExternalCallbackScope::construct(
            i_isolate,
            rt::fn_address(getter),
            ExceptionContext::AttributeGet,
            info.cast()
        )
    );
    rt::known(getter)(rt::same_bytes(property), info.raw());
}

#[cfg(not(feature = "libv8.so"))]
/// This is a wrapper function called from CallNamedInterceptorGetter builtin
/// when profiling or side-effect checking is enabled. It's supposed to set up
/// the runtime call stats scope and check if the getter has side-effects
/// in case debugger enabled the side-effects checking mode.
pub unsafe fn invoke_named_interceptor_getter_callback(
    property: Local<v8_primitive::Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    // Leaving JavaScript.
    let i_isolate = info.get_isolate().cast::<Isolate>();
    let interceptor_info = PropertyCallbackArguments::get_interceptor_info(info);
    let getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32> =
        rt::fn_from_address(interceptor_info.named_getter(IsolateForSandbox::from_isolate(i_isolate)));
    if i_isolate.should_check_side_effects()
        && !i_isolate.debug().perform_side_effect_check_for_interceptor(interceptor_info)
    {
        return Intercepted::Yes;
    }
    rt::object!(
        call_scope = ExternalCallbackScope::construct(
            i_isolate,
            rt::fn_address(getter),
            ExceptionContext::NamedGetter,
            info.cast()
        )
    );
    let intercepted = Intercepted::from_raw(rt::known(getter)(rt::same_bytes(property), info.raw()));
    intercepted
}

#[cfg(not(feature = "libv8.so"))]
/// This is a wrapper function called from CallNamedInterceptorSetter builtin
/// when profiling or side-effect checking is enabled. It's supposed to set up
/// the runtime call stats scope and check if the setter has side-effects
/// in case debugger enabled the side-effects checking mode.
pub unsafe fn invoke_named_interceptor_setter_callback(
    property: Local<v8_primitive::Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    // Leaving JavaScript.
    let i_isolate = info.get_isolate().cast::<Isolate>();
    let interceptor_info = PropertyCallbackArguments::get_interceptor_info(info);
    let setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32> =
        rt::fn_from_address(interceptor_info.named_setter(IsolateForSandbox::from_isolate(i_isolate)));
    if i_isolate.should_check_side_effects()
        && !i_isolate.debug().perform_side_effect_check_for_interceptor(interceptor_info)
    {
        return Intercepted::Yes;
    }
    rt::object!(
        call_scope = ExternalCallbackScope::construct(
            i_isolate,
            rt::fn_address(setter),
            ExceptionContext::NamedSetter,
            info.cast()
        )
    );
    let intercepted =
        Intercepted::from_raw(rt::known(setter)(rt::same_bytes(property), rt::same_bytes(value), info.raw()));
    intercepted
}

#[inline]
pub unsafe fn get_target_function_template_info(
    info: Ptr<FunctionCallbackInfo<Value>>,
) -> Tagged<FunctionTemplateInfo> {
    let target = FunctionCallbackArguments::get_target(info);
    check!(is_function_template_info(target), c"IsFunctionTemplateInfo(target)");
    cast::<FunctionTemplateInfo, Object, _, _>(target)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn invoke_function_callback(info: Ptr<FunctionCallbackInfo<Value>>, mode: CallApiCallbackMode) {
    let i_isolate = info.get_isolate().cast::<Isolate>();
    let fti = get_target_function_template_info(info);
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> =
        rt::fn_from_address(fti.callback(IsolateForSandbox::from_isolate(i_isolate)));
    match mode {
        CallApiCallbackMode::Generic => {
            if i_isolate.should_check_side_effects() {
                if !i_isolate.debug().perform_side_effect_check_for_callback(handle(fti, i_isolate)) {
                    // Failed side effect check.
                    return;
                }
            }
        }
        CallApiCallbackMode::Optimized => {
            // call_function builtin should deoptimize an optimized function when
            // side effects checking is enabled, so we don't have to handle side
            // effects checking in the optimized version of the builtin.
            rt::dcheck!(!i_isolate.should_check_side_effects());
        }
        CallApiCallbackMode::OptimizedNoProfiling => {
            // This mode doesn't call invoke_function_callback.
            unreachable!();
        }
    }
    rt::object!(
        call_scope = ExternalCallbackScope::construct(
            i_isolate,
            rt::fn_address(callback),
            if info.is_construct_call() { ExceptionContext::Constructor } else { ExceptionContext::Operation },
            info.cast()
        )
    );
    rt::known(callback)(info.raw());
}

/// This is a wrapper function called from CallApiCallback builtin when profiling
/// or side-effect checking is enabled. It's supposed to set up the runtime
/// call stats scope and check if the callback has side-effects in case debugger
/// enabled the side-effects checking mode.
/// It gets additional argument, the v8::FunctionCallback address, via
/// IsolateData::api_callback_thunk_argument slot.
pub unsafe fn invoke_function_callback_generic(info: Ptr<FunctionCallbackInfo<Value>>) {
    invoke_function_callback(info, CallApiCallbackMode::Generic);
}

pub unsafe fn invoke_function_callback_optimized(info: Ptr<FunctionCallbackInfo<Value>>) {
    invoke_function_callback(info, CallApiCallbackMode::Optimized);
}

pub unsafe fn invoke_finalization_registry_cleanup_from_task(
    native_context: DirectHandle<NativeContext>,
    finalization_registry: DirectHandle<JSFinalizationRegistry>,
) {
    let i_isolate = Isolate::Current();
    // Do not use ENTER_V8 because this is always called from a running
    // FinalizationRegistryCleanupTask within V8 and we should not log it as an
    // API call. This method is implemented here to avoid duplication of the
    // exception handling and microtask running logic in CallDepthScope.
    if i_isolate.is_execution_terminating() {
        return;
    }
    let api_context = Utils::to_local_native_context(native_context);
    rt::object!(call_depth_scope = CallDepthScope::<true>::construct_with_context(i_isolate, api_context));
    let _state = rt::scoped(VMState::<{ StateTag::OTHER as u16 }>::new(i_isolate));
    JSFinalizationRegistry::cleanup_with_isolate(i_isolate, finalization_registry);
}

pub unsafe fn convert_double(d: f64) -> i32 { double_to_int32(d) }

rt::forward!(f64 as ConvertDouble<i32>: convert_double(d: Self) -> i32 = convert_double);

pub unsafe fn convert_double_u32(d: f64) -> u32 { double_to_uint32(d) }

rt::forward!(f64 as ConvertDouble<u32>: convert_double(d: Self) -> u32 = convert_double_u32);

pub unsafe fn convert_double_f32(d: f64) -> f32 { double_to_float32(d) }

rt::forward!(f64 as ConvertDouble<f32>: convert_double(d: Self) -> f32 = convert_double_f32);

pub unsafe fn convert_double_f64(d: f64) -> f64 { d }

rt::forward!(f64 as ConvertDouble<f64>: convert_double(d: Self) -> Self = convert_double_f64);

pub unsafe fn convert_double_isize(d: f64) -> isize { double_to_web_idl_int64(d) }

pub unsafe fn convert_double_usize(d: f64) -> usize { double_to_web_idl_uint64(d) }

pub unsafe fn convert_double_bool(d: f64) -> bool {
    // Implements https://tc39.es/ecma262/#sec-toboolean.
    !isnan_f64(d) && d != 0.0
}

pub trait Index: Sized {
    unsafe fn index(&self, i: i32) -> Local<Value>;
}

pub trait This: Sized {
    unsafe fn this__(&self) -> Local<v8_object::Object>;
}

pub trait DataV2: Sized {
    unsafe fn data_v2(&self) -> Local<Data>;
}

pub trait GetIsolate: Sized {
    unsafe fn get_isolate(&self) -> Ptr<v8_isolate::Isolate>;
}

pub trait GetReturnValue_2<T>: Sized {
    unsafe fn get_return_value(&self) -> ReturnValue<T>;
}

pub trait Length: Sized {
    unsafe fn length(&self) -> i32;
}

// Undefine macros for jumbo build.

pub unsafe fn validate_function_callback_info<T: Copy>(info: Ptr<FunctionCallbackInfo<T>>) -> bool
where
    FunctionCallbackInfo<T>: Length + Index + GetIsolate + This + DataV2 + GetReturnValue_2<T>,
{
    check_ge!(<FunctionCallbackInfo<T> as Length>::length(&info), 0, c"info.Length() >= 0");
    // Theortically args-length is unlimited, practically we run out of stack
    // space. This should guard against accidentally used raw pointers.
    check_le!(<FunctionCallbackInfo<T> as Length>::length(&info), 0xFFFFF, c"info.Length() <= 0xFFFFF");
    if <FunctionCallbackInfo<T> as Length>::length(&info) > 0 {
        check!(<FunctionCallbackInfo<T> as Index>::index(&info, 0).is_value(), c"info[0]->IsValue()");
        check!(
            <FunctionCallbackInfo<T> as Index>::index(
                &info,
                <FunctionCallbackInfo<T> as Length>::length(&info).wrapping_sub(1)
            )
            .is_value(),
            c"info[info.Length() - 1]->IsValue()"
        );
    }
    let i_isolate = <FunctionCallbackInfo<T> as GetIsolate>::get_isolate(&info).cast::<Isolate>();
    check_eq!(i_isolate, Isolate::Current(), c"i_isolate == Isolate::Current()");
    check!(!i_isolate.get_incumbent_context().is_null(), c"!i_isolate->GetIncumbentContext().is_null()");
    check!(<FunctionCallbackInfo<T> as This>::this__(&info).is_object(), c"info.This()->IsObject()");
    check!(!<FunctionCallbackInfo<T> as DataV2>::data_v2(&info).base.is_empty(), c"!info.DataV2().IsEmpty()");
    check!(
        <FunctionCallbackInfo<T> as GetReturnValue_2<T>>::get_return_value(&info).get().is_value(),
        c"info.GetReturnValue().Get()->IsValue()"
    );
    true
}

pub trait Holder: Sized {
    unsafe fn holder(&self) -> Local<v8_object::Object>;
}

pub trait GetReturnValue<T>: Sized {
    unsafe fn get_return_value(&self) -> ReturnValue<T>;
}

pub unsafe fn validate_property_callback_info<T: Copy, const N: u32, const M: u32>(
    info: Ptr<PropertyCallbackInfo<T>>,
) -> bool
where
    PropertyCallbackInfo<T>: v8_function_callback::GetIsolate + Holder + GetReturnValue<T>,
{
    let i_isolate = <PropertyCallbackInfo<T> as v8_function_callback::GetIsolate>::get_isolate(&info).cast::<Isolate>();
    check_eq!(i_isolate, Isolate::Current(), c"i_isolate == Isolate::Current()");
    check!(<PropertyCallbackInfo<T> as Holder>::holder(&info).is_object(), c"info.Holder()->IsObject()");
    check!(
        !is_js_global_object_heap_object(
            Utils::open_direct_handle_object(<PropertyCallbackInfo<T> as Holder>::holder(&info).deref()).deref().base
        ),
        c"!i::IsJSGlobalObject(*Utils::OpenDirectHandle(*info.Holder()))"
    );
    if PropertyCallbackArguments::is_named_with_info::<_, N>(info) {
        let name = TaggedObject::from_tagged_impl(PropertyCallbackArguments::get_property_name(info).deref().base.base);
        check!(is_name(name), c"i::IsName(name)");
    }
    check!(info.data_v2::<M>().is_value(), c"info.DataV2()->IsValue()");
    use_2!(Use::new(Ptr::to(&mut info.should_throw_on_error_2())));
    check!(
        <PropertyCallbackInfo<T> as GetReturnValue<T>>::get_return_value(&info).get().is_value(),
        c"info.GetReturnValue().Get()->IsValue()"
    );
    true
}

pub unsafe fn validate_property_callback_info_boolean(info: Ptr<PropertyCallbackInfo<Boolean>>) -> bool {
    let i_isolate = info.get_isolate().cast::<Isolate>();
    check_eq!(i_isolate, Isolate::Current(), c"i_isolate == Isolate::Current()");
    check!(info.holder().is_object(), c"info.Holder()->IsObject()");
    check!(
        !is_js_global_object_heap_object(Utils::open_direct_handle_object(info.holder().deref()).deref().base),
        c"!i::IsJSGlobalObject(*Utils::OpenDirectHandle(*info.Holder()))"
    );
    if PropertyCallbackArguments::is_named_with_info::<_, { PropertyCallbackInfo::<Boolean>::FRAME_TYPE_INDEX }>(info) {
        let name = TaggedObject::from_tagged_impl(PropertyCallbackArguments::get_property_name(info).deref().base.base);
        check!(is_name(name), c"i::IsName(name)");
    }
    check!(
        info.data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>().is_value(),
        c"info.DataV2()->IsValue()"
    );
    use_2!(Use::new(Ptr::to(
        &mut info.should_throw_on_error::<{ PropertyCallbackInfo::<Boolean>::SHOULD_THROW_ON_ERROR_INDEX }>()
    )));
    check!(info.get_return_value().get().is_value(), c"info.GetReturnValue().Get()->IsValue()");
    true
}

pub unsafe fn validate_property_callback_info_void(info: Ptr<PropertyCallbackInfo<()>>) -> bool {
    let i_isolate = info.get_isolate().cast::<Isolate>();
    check_eq!(i_isolate, Isolate::Current(), c"i_isolate == Isolate::Current()");
    check!(info.holder().is_object(), c"info.Holder()->IsObject()");
    check!(
        !is_js_global_object_heap_object(Utils::open_direct_handle_object(info.holder().deref()).deref().base),
        c"!i::IsJSGlobalObject(*Utils::OpenDirectHandle(*info.Holder()))"
    );
    if PropertyCallbackArguments::is_named_with_info::<_, { PropertyCallbackInfo::<()>::FRAME_TYPE_INDEX }>(info) {
        let name = TaggedObject::from_tagged_impl(PropertyCallbackArguments::get_property_name(info).deref().base.base);
        check!(is_name(name), c"i::IsName(name)");
    }
    check!(
        info.data_v2::<{ PropertyCallbackInfo::<()>::CALLBACK_INFO_INDEX }>().is_value(),
        c"info.DataV2()->IsValue()"
    );
    use_2!(Use::new(Ptr::to(
        &mut info.should_throw_on_error::<{ PropertyCallbackInfo::<()>::SHOULD_THROW_ON_ERROR_INDEX }>()
    )));
    true
}

pub unsafe fn validate_callback_info(info: Ptr<FunctionCallbackInfo<()>>) -> bool {
    validate_function_callback_info(info)
}

pub unsafe fn validate_callback_info_value(info: Ptr<FunctionCallbackInfo<Value>>) -> bool {
    validate_function_callback_info(info)
}

pub unsafe fn validate_callback_info_value_property_callback_info(info: Ptr<PropertyCallbackInfo<Value>>) -> bool {
    validate_property_callback_info::<
        _,
        { PropertyCallbackInfo::<Value>::FRAME_TYPE_INDEX },
        { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX },
    >(info)
}

pub unsafe fn validate_callback_info_array(info: Ptr<PropertyCallbackInfo<Array>>) -> bool {
    validate_property_callback_info::<
        _,
        { PropertyCallbackInfo::<Array>::FRAME_TYPE_INDEX },
        { PropertyCallbackInfo::<Array>::CALLBACK_INFO_INDEX },
    >(info)
}

pub unsafe fn validate_callback_info_boolean(info: Ptr<PropertyCallbackInfo<Boolean>>) -> bool {
    validate_property_callback_info_boolean(info)
}

pub unsafe fn validate_callback_info_integer(info: Ptr<PropertyCallbackInfo<Integer>>) -> bool {
    validate_property_callback_info::<
        _,
        { PropertyCallbackInfo::<Integer>::FRAME_TYPE_INDEX },
        { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX },
    >(info)
}

pub unsafe fn validate_callback_info_property_callback_info(info: Ptr<PropertyCallbackInfo<()>>) -> bool {
    validate_property_callback_info_void(info)
}

impl ExternalMemoryAccounter {
    pub unsafe fn destroy(&self) {}

    pub unsafe fn construct_move(&self, other: Ptr<Self>) {}

    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> { self.p() }

    /// Reports an increase of `size` bytes of external memory.
    pub unsafe fn increase(&self, isolate: Ptr<v8_isolate::Isolate>, size: usize) {
        isolate.adjust_amount_of_external_allocated_memory_impl(size as isize);
    }

    /// Reports an update of `delta` bytes of external memory.
    pub unsafe fn update(&self, isolate: Ptr<v8_isolate::Isolate>, delta: isize) {
        isolate.adjust_amount_of_external_allocated_memory_impl(delta);
    }

    /// Reports an decrease of `size` bytes of external memory.
    pub unsafe fn decrease(&self, isolate: Ptr<v8_isolate::Isolate>, size: usize) {
        if size == 0 {
            return;
        }
        if isolate.is_null() {
            return;
        }
        let i_isolate = isolate.cast::<Isolate>();
        i_isolate.heap_mut().update_external_memory((size as isize).wrapping_neg());
    }

    /// Returns the amount of external memory registered for `isolate`.
    pub unsafe fn get_total_amount_of_external_allocated_memory_for_testing(
        isolate: Ptr<v8_isolate::Isolate>,
    ) -> isize {
        let i_isolate = isolate.cast::<Isolate>();
        i_isolate.heap().external_memory() as isize
    }
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer(src: Local<Array>, dst: Ptr<i32>, max_length: u32) -> bool {
    copy_and_convert_array_to_cpp_buffer(src, dst, max_length)
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_u32(
    src: Local<Array>,
    dst: Ptr<u32>,
    max_length: u32,
) -> bool {
    copy_and_convert_array_to_cpp_buffer(src, dst, max_length)
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_f32(
    src: Local<Array>,
    dst: Ptr<f32>,
    max_length: u32,
) -> bool {
    copy_and_convert_array_to_cpp_buffer(src, dst, max_length)
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_f64(
    src: Local<Array>,
    dst: Ptr<f64>,
    max_length: u32,
) -> bool {
    copy_and_convert_array_to_cpp_buffer(src, dst, max_length)
}

impl SourceLocation {
    /// Returns a human-readable string representing this object.
    ///
    /// \returns a human-readable string representing source location information.
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        if !self.to_bool() {
            *ret.m() = string::new();
            return;
        }
        rt::object!(t = ostringstream::construct());
        shl_2(
            shl_4(shl_4(shl_4(shl_4(t, self.loc.function_name()), b'@' as i8), self.loc.file_name()), b':' as i8),
            self.loc.line(),
        )
        .str_move(ret);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/api/api.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
